//! Only this module handles opaque credential bytes. Claims are local labels,
//! never proof of a subscription or authorization. Codex validates the login.
use crate::platform::{atomic_write, reject_links};
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read},
    path::Path,
};
use zeroize::{Zeroize, Zeroizing};

const MAX_SIZE: u64 = 1_048_576;
const BAD: &str = "Cannot verify the saved ChatGPT login. Sign in again.";

fn read(path: &Path, limit: u64) -> Result<Option<Zeroizing<Vec<u8>>>> {
    reject_links(path)?;
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => bail!("Cannot read local Codex state. Check file permissions."),
    };
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= limit,
        "Invalid Codex file size or type."
    );
    let mut data = Zeroizing::new(Vec::with_capacity(meta.len() as usize + 1));
    file.take(limit + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= limit, "Codex file is too large.");
    Ok(Some(data))
}

pub(super) fn auth_lock(home: &Path) -> Result<File> {
    let path = home.join("auth.lock");
    reject_links(&path)?;
    let f = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)
        .context("Cannot open the Codex login lock.")?;
    f.try_lock()
        .map_err(|_| anyhow!("Codex is saving a login. Wait a moment and retry."))?;
    Ok(f)
}

fn settings(home: &Path) -> Result<toml::Table> {
    let Some(data) = read(&home.join("config.toml"), MAX_SIZE * 4)? else {
        return Ok(toml::Table::new());
    };
    let fail = || anyhow!("Check your Codex configuration syntax before switching.");
    let raw = std::str::from_utf8(&data)
        .map_err(|_| fail())?
        .trim_start_matches('\u{feff}');
    let cfg: toml::Table = toml::from_str(raw).map_err(|_| fail())?;
    if let Some(store) = cfg.get("cli_auth_credentials_store") {
        ensure!(
            store.as_str() == Some("file"),
            "Account Switcher supports file-based Codex logins only. Your credential store was left untouched."
        );
    }
    if let Some(method) = cfg.get("forced_login_method") {
        ensure!(
            method.as_str() == Some("chatgpt"),
            "This Codex configuration does not allow ChatGPT sign-in."
        );
    }
    Ok(cfg)
}

#[derive(Deserialize)]
struct LoginFile {
    auth_mode: Option<String>,
    #[serde(rename = "OPENAI_API_KEY")]
    api_key: Option<serde::de::IgnoredAny>,
    tokens: Tokens,
    last_refresh: Option<DateTime<Utc>>,
    #[serde(default)]
    other_sessions: Vec<serde::de::IgnoredAny>,
    agent_identity: Option<serde::de::IgnoredAny>,
    personal_access_token: Option<serde::de::IgnoredAny>,
    bedrock_api_key: Option<serde::de::IgnoredAny>,
    bedrock_access_keys: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct Tokens {
    id_token: String,
    access_token: String,
    refresh_token: String,
    account_id: Option<String>,
    login_owner_id: Option<String>,
}

impl Drop for Tokens {
    fn drop(&mut self) {
        self.access_token.zeroize();
        self.refresh_token.zeroize();
        self.id_token.zeroize();
    }
}

fn claims(jwt: &str) -> Option<Value> {
    let mut parts = jwt.split('.');
    let first = parts.next()?;
    let second = parts.next()?;
    if first.is_empty() || parts.next()?.is_empty() || parts.next().is_some() {
        return None;
    }
    let payload = Zeroizing::new(URL_SAFE_NO_PAD.decode(second.trim_end_matches('=')).ok()?);
    serde_json::from_slice(&payload).ok()
}

fn label(value: &Value) -> Option<&str> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 320 && !s.chars().any(char::is_control))
}

fn owner(auth: &Value) -> Option<&str> {
    label(&auth["chatgpt_user_id"]).or_else(|| label(&auth["user_id"]))
}

fn date(v: &Value) -> Option<String> {
    Some(
        DateTime::parse_from_rfc3339(v.as_str()?)
            .ok()?
            .with_timezone(&Utc)
            .to_rfc3339_opts(SecondsFormat::Secs, true),
    )
}

// No Debug or Serialize: a credential must never cross the native messaging boundary.
pub(super) struct Credential {
    bytes: Zeroizing<Vec<u8>>,
    pub(super) key: String,
    pub(super) workspace: String,
    pub(super) user: Option<String>,
    pub(super) email: String,
    pub(super) plan: Option<String>,
    pub(super) valid_until: Option<String>,
    pub(super) checked: Option<String>,
    owner_id: Option<String>,
    refreshed: Option<DateTime<Utc>>,
    refresh: [u8; 32],
}

impl Credential {
    fn decode(bytes: Zeroizing<Vec<u8>>) -> Result<Self> {
        let login: LoginFile = serde_json::from_slice(&bytes).map_err(|_| anyhow!(BAD))?;
        ensure!(
            login
                .auth_mode
                .as_deref()
                .is_none_or(|mode| mode == "chatgpt")
                && login.api_key.is_none()
                && login.agent_identity.is_none()
                && login.personal_access_token.is_none()
                && login.bedrock_api_key.is_none()
                && login.bedrock_access_keys.is_none(),
            "Only ChatGPT browser sign-ins are supported."
        );
        ensure!(
            login.other_sessions.is_empty(),
            "Codex has multiple native logins in one file. This format cannot be switched safely."
        );
        let mut tokens = login.tokens;
        ensure!(
            !tokens.access_token.trim().is_empty() && !tokens.refresh_token.trim().is_empty(),
            BAD
        );
        let id = claims(&tokens.id_token).context(BAD)?;
        let auth = &id["https://api.openai.com/auth"];
        let email = label(&id["email"])
            .or_else(|| label(&id["https://api.openai.com/profile"]["email"]))
            .filter(|s| {
                !s.chars().any(char::is_whitespace)
                    && s.split_once('@').is_some_and(|(name, domain)| {
                        !name.is_empty() && !domain.is_empty() && !domain.contains('@')
                    })
            })
            .context(BAD)?
            .to_owned();
        let ws = label(&auth["chatgpt_account_id"]).context(BAD)?;
        // A rewritten workspace can share a rotating grant with the original
        // login. Never copy a relabelled grant into an independent profile.
        ensure!(
            tokens.account_id.as_deref().is_none_or(|id| id == ws),
            "This login was switched to another workspace. Sign in to the intended workspace independently."
        );
        if let Some(access) = claims(&tokens.access_token) {
            let route = &access["https://api.openai.com/auth"];
            ensure!(
                label(&route["chatgpt_account_id"]).is_none_or(|id| id == ws),
                "Codex login has reverted to another workspace. Sign in again."
            );
            if let (Some(a), Some(b)) = (owner(auth), owner(route)) {
                ensure!(a == b, BAD);
            }
        }
        let normalized = email.to_lowercase();
        let stable_user = owner(auth).unwrap_or(normalized.as_str());
        let digest = Sha256::digest(
            format!("Account Switch v1\0{ws}\0{stable_user}\0{normalized}").as_bytes(),
        );
        let plan = label(&auth["chatgpt_plan_type"])
            .filter(|p| {
                p.len() <= 64
                    && p.chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            })
            .map(str::to_owned);
        let paid = plan.as_deref() != Some("free");
        let valid_until = if paid {
            date(&auth["chatgpt_subscription_active_until"])
        } else {
            None
        };
        Ok(Self {
            key: format!("{digest:x}"),
            workspace: ws.into(),
            user: owner(auth).map(str::to_owned),
            email,
            plan,
            valid_until,
            checked: date(&auth["chatgpt_subscription_last_checked"]),
            refreshed: login.last_refresh,
            owner_id: tokens.login_owner_id.take(),
            refresh: Sha256::digest(tokens.refresh_token.as_bytes()).into(),
            bytes,
        })
    }

    pub(super) fn provider_access(&self) -> Result<Zeroizing<String>> {
        let mut login: LoginFile = serde_json::from_slice(&self.bytes).map_err(|_| anyhow!(BAD))?;
        Ok(Zeroizing::new(std::mem::take(
            &mut login.tokens.access_token,
        )))
    }

    // Claims are only an eligibility filter. The usage service must validate
    // the access token and return a matching workspace, member and email.
    pub(super) fn usage_access(&self, home: &Path) -> Result<Option<Zeroizing<String>>> {
        let token = self.provider_access()?;
        let Some(access) = claims(&token) else {
            return Ok(None);
        };
        let account = &access["https://api.openai.com/auth"];
        if access["iss"] != "https://auth.openai.com"
            || access["exp"]
                .as_i64()
                .is_none_or(|exp| exp <= Utc::now().timestamp() + 300)
            || account["chatgpt_account_id"].as_str() != Some(self.workspace.as_str())
            || self.user.is_none()
            || owner(account) != self.user.as_deref()
        {
            return Ok(None);
        }
        // Keep custom, proxied or managed provider routes on the official CLI.
        let cfg = settings(home)?;
        if [
            "chatgpt_base_url",
            "model_provider",
            "openai_base_url",
            "forced_chatgpt_workspace_id",
            "network",
            "proxy",
            "profile",
        ]
        .iter()
        .any(|key| cfg.contains_key(*key))
        {
            return Ok(None);
        }
        Ok(Some(token))
    }

    pub(super) fn public(&self) -> Value {
        json!({"key":self.key, "email":self.email,"name":self.email.split('@').next().unwrap_or("Codex"),
            "plan":self.plan.as_deref().unwrap_or("unknown"),"validUntil":self.valid_until,
            "subscriptionCheckedAt":self.checked})
    }

    pub(super) fn optional(home: &Path) -> Result<Option<Self>> {
        let Some(data) = read(&home.join("auth.json"), MAX_SIZE)? else {
            settings(home)?;
            return Ok(None);
        };
        let credential = Self::decode(data)?;
        credential.allowed_for(home)?;
        Ok(Some(credential))
    }

    pub(super) fn read(home: &Path) -> Result<Self> {
        Self::optional(home)?
            .context("No file-based ChatGPT login was found. Sign in to Codex first.")
    }

    pub(super) fn allowed_for(&self, home: &Path) -> Result<()> {
        let cfg = settings(home)?;
        if let Some(workspace) = cfg.get("forced_chatgpt_workspace_id") {
            let matches = |v: &toml::Value| v.as_str() == Some(self.workspace.as_str());
            ensure!(
                matches(workspace)
                    || workspace
                        .as_array()
                        .is_some_and(|ids| ids.iter().any(matches)),
                "This workspace is restricted by the Codex configuration."
            );
        }
        Ok(())
    }

    pub(super) fn install(&self, home: &Path) -> Result<()> {
        atomic_write(&home.join("auth.json"), &self.bytes)
    }

    pub(super) fn fingerprint(&self) -> [u8; 32] {
        Sha256::digest(&*self.bytes).into()
    }

    pub(super) fn verify(&self, home: &Path) -> Result<()> {
        let read_back = Self::read(home)?;
        ensure!(
            self.key == read_back.key && self.bytes == read_back.bytes,
            "The saved Codex login changed during the operation. Refresh and try again."
        );
        Ok(())
    }

    // Apply to the active (authoritative) credential before updating its
    // snapshot. Never replace a newer rotation with an old or ambiguous one.
    pub(super) fn check_snapshot(&self, saved: &Self) -> Result<()> {
        ensure!(
            self.key == saved.key,
            "Current Codex login does not match this saved account. Register it first."
        );
        if let (Some(a), Some(b)) = (&self.owner_id, &saved.owner_id) {
            ensure!(
                a == b,
                "Codex has a different sign-in for this user. Re-register it as a new login."
            );
        }
        if self.refresh != saved.refresh {
            ensure!(
                self.refreshed
                    .zip(saved.refreshed)
                    .is_some_and(|(new, old)| new > old),
                "The saved login may be newer. Sign in again before switching."
            );
        }
        Ok(())
    }
}

/// The second result indicates whether a newer copy is needed. A normal
/// switch with unchanged login bytes avoids a second durable file write.
pub(super) fn check_binding(
    active: &Path,
    previous: Option<&Path>,
) -> Result<(Option<Credential>, bool)> {
    let current = Credential::optional(active)?;
    let dirty = match (current.as_ref(), previous) {
        (None, None) => false,
        (Some(live), Some(prev)) => {
            let saved = Credential::read(prev)?;
            live.check_snapshot(&saved)?;
            live.bytes != saved.bytes
        }
        _ => bail!("Current account changed. Register your active Codex login before switching."),
    };
    Ok((current, dirty))
}

pub(super) fn restore(
    home: &Path,
    previous: Option<&Credential>,
    attempted: &Credential,
) -> Result<()> {
    let path = home.join("auth.json");
    let now = read(&path, MAX_SIZE)?;
    if now.as_ref() == previous.map(|p| &p.bytes) {
        return Ok(());
    }
    // Never overwrite a third login if a process did not honor auth.lock.
    ensure!(
        now.as_ref() == Some(&attempted.bytes),
        "A different sign-in replaced the selected account."
    );
    match previous {
        Some(old) => {
            old.install(home)?;
            old.verify(home)
        }
        None => {
            fs::remove_file(path)?;
            Ok(())
        }
    }
}
