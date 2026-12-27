//! Antigravity CLI adapter. Only its documented single local sign-in is ever
//! accessed. No keyring enumeration, shell commands or user-controlled paths.
use crate::platform::{atomic_write, private_dir, reject_links};
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const SLOT: &str = "antigravity-oauth-token";
const BAD: &str = "No valid Antigravity login found. Sign in through the Antigravity CLI.";
const MAX: usize = 65536;
type Bytes = Zeroizing<Vec<u8>>;
fn info(bytes: &[u8]) -> Result<Value> {
    ensure!(!bytes.is_empty() && bytes.len() <= MAX, BAD);
    let data: Value = serde_json::from_slice(bytes).map_err(|_| anyhow!(BAD))?;
    ensure!(
        ["access_token", "refresh_token"]
            .iter()
            .any(|k| data["token"][k].as_str().is_some_and(|s| !s.is_empty())),
        BAD
    );
    let email = data["id_token_email"]
        .as_str()
        .map(str::trim)
        .filter(|s| s.contains('@') && s.len() <= 320 && !s.chars().any(char::is_control))
        .context(BAD)?;
    let key = format!(
        "{:x}",
        Sha256::digest(format!("ag:{}", email.to_lowercase()))
    );
    Ok(json!({"key":key,"email":email,"name":email.split('@').next().unwrap_or("Antigravity")}))
}
fn file(path: &Path) -> Result<Option<Bytes>> {
    reject_links(path)?;
    if !path.try_exists()? {
        return Ok(None);
    }
    ensure!(path.is_file() && path.metadata()?.len() <= MAX as u64, BAD);
    let b = Zeroizing::new(fs::read(path)?);
    info(&b)?;
    Ok(Some(b))
}
fn saved(home: &Path) -> Result<Bytes> {
    file(&home.join(SLOT))?.context(BAD)
}
pub fn identity(home: &Path) -> Result<Value> {
    info(&saved(home)?)
}

#[cfg(any(windows, target_os = "macos"))]
mod vault {
    use super::*;
    const MSG: &str = "Cannot access the local Antigravity keyring entry.";
    fn entry() -> Result<keyring::Entry> {
        #[cfg(windows)]
        let e = keyring::Entry::new_with_target("gemini:antigravity", "gemini", "antigravity");
        #[cfg(target_os = "macos")]
        let e = keyring::Entry::new("gemini", "antigravity");
        e.map_err(|_| anyhow!(MSG))
    }
    pub fn get() -> Result<Option<Bytes>> {
        let raw = match entry()?.get_secret() {
            Ok(b) => Zeroizing::new(b),
            Err(keyring::Error::NoEntry) => return Ok(None),
            Err(_) => bail!(MSG),
        };
        let bytes = if let Some(encoded) = raw.strip_prefix(b"go-keyring-base64:") {
            Zeroizing::new(STANDARD.decode(encoded).map_err(|_| anyhow!(BAD))?)
        } else {
            raw
        };
        info(&bytes)?;
        Ok(Some(bytes))
    }
    pub fn put(data: Option<&[u8]>) -> Result<()> {
        let e = entry()?;
        match data {
            Some(bytes) => {
                info(bytes)?;
                #[cfg(target_os = "macos")]
                let encoded =
                    Zeroizing::new(format!("go-keyring-base64:{}", STANDARD.encode(bytes)));
                #[cfg(target_os = "macos")]
                let bytes = encoded.as_bytes();
                e.set_secret(bytes).map_err(|_| anyhow!(MSG))
            }
            None => match e.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                _ => bail!(MSG),
            },
        }
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
mod vault {
    use super::*;
    pub fn get() -> Result<Option<Bytes>> {
        bail!("Use ANTIGRAVITY_HOME for file-backed logins on this OS.")
    }
    pub fn put(_: Option<&[u8]>) -> Result<()> {
        bail!("Keyring unavailable.")
    }
}

struct Live {
    path: PathBuf,
    keyring: bool,
    disk: Option<Bytes>,
    system: Option<Bytes>,
}
impl Live {
    fn load() -> Result<Self> {
        let custom = env::var_os("ANTIGRAVITY_HOME").filter(|s| !s.is_empty());
        let keyring = custom.is_none();
        let path = match custom {
            Some(s) => PathBuf::from(s),
            None => dirs::home_dir()
                .context("Missing home folder.")?
                .join(".gemini/antigravity-cli"),
        }
        .join(SLOT);
        Self::load_at(path, keyring)
    }
    fn load_at(path: PathBuf, keyring: bool) -> Result<Self> {
        let disk = file(&path)?;
        let system = if keyring { vault::get()? } else { None };
        if let (Some(d), Some(s)) = (&disk, &system) {
            ensure!(
                info(d)?["key"] == info(s)?["key"],
                "Antigravity file and keyring identities disagree. Sign in again."
            );
        }
        Ok(Self {
            path,
            keyring,
            disk,
            system,
        })
    }
    fn current(&self) -> Option<&Bytes> {
        self.system.as_ref().or(self.disk.as_ref())
    }
    fn commit(&self, next: &[u8], commit: impl FnOnce() -> Result<()>) -> Result<()> {
        info(next)?;
        let now = Self::load_at(self.path.clone(), self.keyring)?;
        ensure!(
            now.system == self.system && now.disk == self.disk,
            "Antigravity sign-in changed. Retry the switch."
        );
        let write_disk = self.disk.is_some() || !self.keyring;
        if self.keyring {
            vault::put(Some(next))?;
        }
        let update = (|| -> Result<()> {
            if write_disk {
                atomic_write(&self.path, next)?;
            }
            let live = Self::load_at(self.path.clone(), self.keyring)?;
            ensure!(
                live.current().is_some_and(|b| b.as_slice() == next),
                "Antigravity switch could not be verified."
            );
            commit()
        })();
        if let Err(e) = update {
            // Avoid clobbering a third login written by another CLI while
            // the connector was committing or rolling back.
            let latest = Self::load_at(self.path.clone(), self.keyring)
                .context("Antigravity changed during recovery. Verify your CLI sign-in.")?;
            let unchanged_or_ours = |latest: &Option<Bytes>, previous: &Option<Bytes>| {
                latest == previous
                    || latest
                        .as_ref()
                        .is_some_and(|value| value.as_slice() == next)
            };
            ensure!(
                unchanged_or_ours(&latest.system, &self.system)
                    && unchanged_or_ours(&latest.disk, &self.disk),
                "Antigravity changed during recovery. Verify your CLI sign-in."
            );
            let os = if self.keyring {
                vault::put(self.system.as_ref().map(|b| b.as_slice()))
            } else {
                Ok(())
            };
            let file = if !write_disk {
                Ok(())
            } else if let Some(old) = &self.disk {
                atomic_write(&self.path, old)
            } else if self.path.try_exists()? {
                fs::remove_file(&self.path).map_err(anyhow::Error::from)
            } else {
                Ok(())
            };
            ensure!(
                file.is_ok() && os.is_ok(),
                "Antigravity recovery failed. Verify your CLI sign-in."
            );
            return Err(e.context("Antigravity switch failed. Previous sign-in restored."));
        }
        Ok(())
    }
}
pub fn register(home: &Path) -> Result<Value> {
    let s = Live::load()?;
    let b = s.current().context(BAD)?;
    atomic_write(&home.join(SLOT), b)?;
    identity(home)
}
pub fn switch(
    previous: Option<&Path>,
    target: &Path,
    commit: impl FnOnce() -> Result<()>,
) -> Result<Value> {
    let next = saved(target)?;
    let live = Live::load()?;
    match (previous, live.current()) {
        (Some(p), Some(b)) => {
            ensure!(
                identity(p)?["key"] == info(b)?["key"],
                "Antigravity account changed. Register it first."
            );
            atomic_write(&p.join(SLOT), b)?;
        }
        (None, None) => {}
        _ => bail!("Register the current Antigravity login before switching."),
    }
    live.commit(&next, commit)?;
    info(&next)
}
fn executable() -> Result<PathBuf> {
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    if let Some(h) = dirs::home_dir() {
        dirs.extend([
            h.join(".local/bin"),
            h.join(".antigravity/bin"),
            h.join("bin"),
        ]);
    }
    let mut paths = vec![];
    if let Some(exe) = env::var_os("ANTIGRAVITY_EXECUTABLE") {
        paths.push(PathBuf::from(exe));
    }
    for dir in dirs {
        for cmd in ["agy", "antigravity"] {
            paths.push(dir.join(format!("{cmd}{}", env::consts::EXE_SUFFIX)));
        }
    }
    paths
        .into_iter()
        .find(|p| {
            p.is_absolute()
                && p.is_file()
                && (!cfg!(windows) || p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")))
        })
        .context("Install Antigravity CLI or configure ANTIGRAVITY_EXECUTABLE.")
}
fn run(home: &Path, login: bool, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let mut cmd = Command::new(executable()?);
    for (key, _) in env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if [
            "SSH_",
            "OPENAI_",
            "CODEX_",
            "CHATGPT_",
            "AGY_",
            "ANTIGRAVITY_",
            "GEMINI_",
            "GOOGLE_",
        ]
        .iter()
        .any(|p| name.starts_with(p))
        {
            cmd.env_remove(key);
        }
    }
    cmd.current_dir(home)
        .env_remove("NODE_OPTIONS")
        .env_remove("BROWSER")
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "1")
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .env("AGY_UNIFIED_LOGIN", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    if login {
        cmd.arg("login");
    } else {
        cmd.args(["usage", "--json"]);
    }
    let mut child = cmd.spawn().context("Cannot start Antigravity CLI.")?;
    let stdout = child.stdout.take().context("Missing CLI output.")?;
    let output = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout
            .take(2_000_001)
            .read_to_end(&mut bytes)
            .map(|_| bytes)
    });
    let limit = Duration::from_secs(if login { 300 } else { 20 });
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(
                status.success(),
                "Antigravity could not complete this request. Check your sign-in."
            );
            break;
        }
        if cancel.load(Ordering::Acquire) || start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            bail!("Antigravity request cancelled or timed out.");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let bytes = output
        .join()
        .map_err(|_| anyhow!("CLI output interrupted."))??;
    ensure!(bytes.len() <= 2_000_000, "CLI response too large.");
    Ok(bytes)
}
fn temporary(home: &Path) -> Result<(tempfile::TempDir, PathBuf)> {
    let temp = tempfile::Builder::new().prefix("agy-").tempdir_in(home)?;
    let path = temp.path().join(".gemini/antigravity-cli");
    private_dir(&path)?;
    Ok((temp, path))
}
pub fn login(home: &Path, cancel: &AtomicBool) -> Result<Value> {
    let (t, dir) = temporary(home)?;
    run(t.path(), true, cancel)?;
    let b = saved(&dir)?;
    atomic_write(&home.join(SLOT), &b)?;
    info(&b)
}
pub fn usage(home: &Path, active: bool, key: &str) -> Result<Value> {
    let live = if active { Some(Live::load()?) } else { None };
    let bytes = match &live {
        Some(s) => s.current().context(BAD)?.clone(),
        None => saved(home)?,
    };
    ensure!(info(&bytes)?["key"] == key, "Antigravity login changed.");
    let (t, dir) = temporary(home)?;
    atomic_write(&dir.join(SLOT), &bytes)?;
    let data = run(t.path(), false, &AtomicBool::new(false))?;
    let updated = saved(&dir)?;
    ensure!(info(&updated)?["key"] == key, "Antigravity login changed.");
    if bytes != updated {
        if let Some(live) = live {
            live.commit(&updated, || Ok(()))?;
        }
        atomic_write(&home.join(SLOT), &updated)?;
    }
    parse(&data)
}
fn parse(bytes: &[u8]) -> Result<Value> {
    let response: Value = serde_json::from_slice(bytes)
        .map_err(|_| anyhow!("Invalid Antigravity usage response."))?;
    let mut groups = Vec::new();
    if let Some(input) = response["command"]["data"]["groups"].as_array() {
        for group in input.iter().take(10) {
            let Some(name) = group["name"]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() <= 64 && !s.chars().any(char::is_control))
            else {
                continue;
            };
            let name = if name.to_lowercase().contains("gemini") {
                "Gemini"
            } else if name.to_lowercase().contains("claude") {
                "Claude"
            } else {
                name
            };
            let mut result = json!({"name":name});
            for b in group["buckets"].as_array().into_iter().flatten() {
                let Some(f) = b["remaining_fraction"].as_f64() else {
                    continue;
                };
                let window = format!("{} {}", b["window"], b["id"]).to_ascii_lowercase();
                let (k, r) = if window.contains("weekly") {
                    ("weekly", "resetWeekly")
                } else if window.contains("5h") {
                    ("five", "resetFive")
                } else {
                    continue;
                };
                result[k] = json!((f.clamp(0., 1.) * 100.).round() as u8);
                if let Some(date) = b["reset_time"]
                    .as_str()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                {
                    result[r] = json!(date.to_rfc3339());
                }
            }
            if result.get("weekly").is_some() || result.get("five").is_some() {
                groups.push(result);
            }
        }
    }
    ensure!(
        !groups.is_empty(),
        "Antigravity did not report any usage windows."
    );
    let i = groups
        .iter()
        .position(|g| g["name"] == "Gemini")
        .unwrap_or(0);
    let mut result = groups[i].clone();
    result["groups"] = json!(groups);
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    const A: &[u8] = br#"{"id_token_email":"a@example.test","token":{"access_token":"sample-a"}}"#;
    const B: &[u8] = br#"{"id_token_email":"b@example.test","token":{"access_token":"sample-b"}}"#;
    #[test]
    fn file_backed_change_and_recovery() -> Result<()> {
        let tmp = crate::codex::tempdir()?;
        let path = tmp.path().join(SLOT);
        let empty = Live::load_at(path.clone(), false)?;
        assert!(empty.commit(A, || bail!("fixture")).is_err());
        assert!(!path.exists());
        empty.commit(A, || Ok(()))?;
        assert_eq!(fs::read(&path)?, A);
        let a = Live::load_at(path.clone(), false)?;
        assert!(a.commit(B, || bail!("failure")).is_err());
        assert_eq!(fs::read(&path)?, A);
        a.commit(B, || Ok(()))?;
        assert_eq!(fs::read(&path)?, B);
        assert!(a.commit(A, || Ok(())).is_err());
        Ok(())
    }
    #[test]
    fn preserves_external_change_during_recovery() -> Result<()> {
        let tmp = crate::codex::tempdir()?;
        let path = tmp.path().join(SLOT);
        atomic_write(&path, A)?;
        let a = Live::load_at(path.clone(), false)?;
        let other = br#"{"id_token_email":"c@example.test","token":{"access_token":"sample-c"}}"#;
        assert!(
            a.commit(B, || {
                atomic_write(&path, other)?;
                bail!("fixture")
            })
            .is_err()
        );
        assert_eq!(fs::read(path)?, other);
        Ok(())
    }
    #[test]
    fn groups_and_windows() {
        let src = json!({"command":{"data":{"groups":[{"name":"Claude models","buckets":[{"id":"claude_5h","remaining_fraction":0.755}]},{"name":"Gemini","buckets":[{"window":"weekly","remaining_fraction":0.4}]}]}}});
        let v = parse(&serde_json::to_vec(&src).unwrap()).unwrap();
        assert_eq!(v["weekly"], 40);
        assert_eq!(v["groups"][0]["five"], 76);
        assert!(parse(b"{}").is_err());
    }
    #[test]
    fn private_data_never_in_view() {
        let v = info(
            br#"{"id_token_email":"test@example.com","token":{"access_token":"secret-value"}}"#,
        )
        .unwrap();
        assert!(!v.to_string().contains("secret-value"));
        assert!(info(b"{}").is_err());
    }
}
