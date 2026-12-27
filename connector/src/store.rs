//! Only metadata and user preferences live in the index. Profile paths are
//! always derived from UUIDs generated here, never from a caller-supplied path.
use crate::{antigravity as ag, codex, platform};
use anyhow::{Context, Result, bail, ensure};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
use uuid::Uuid;

mod backup;
mod history;
pub(crate) mod refresh;
mod security;
mod subscriptions;
mod theme;
mod vault;
pub(crate) mod visual;
use security::Security;
pub use visual::Style;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Codex,
    Antigravity,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "comfortable")]
    layout: String,
    #[serde(default)]
    privacy: bool,
    #[serde(default = "default_blur")]
    blur: u8,
    #[serde(default)]
    glass: u8,
    #[serde(default)]
    quick: bool,
    #[serde(default)]
    auto_switch: bool,
    #[serde(default)]
    auto_update: bool,
    #[serde(default)]
    tray: bool,
    #[serde(default)]
    widget: bool,
    #[serde(default)]
    restore_project: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    live_billing: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    keep_readers: bool,
    // Older versions asked only about keeping local CLI processes in memory.
    // Missing consent must never enable a direct provider request on upgrade.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    direct_usage: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hide_on_close: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    highlight_pointer: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    check_releases: bool,
    language: String,
    theme: String,
    rows: u8,
    show_five: bool,
    badge: bool,
    window: String,
    low: u8,
    auto_reset: bool,
    monitor: bool,
    updates: bool,
}
fn comfortable() -> String {
    "comfortable".into()
}
fn default_blur() -> u8 {
    12
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            layout: comfortable(),
            privacy: false,
            blur: default_blur(),
            glass: 0,
            quick: false,
            auto_switch: false,
            auto_update: false,
            tray: false,
            widget: false,
            restore_project: false,
            live_billing: false,
            keep_readers: false,
            direct_usage: false,
            hide_on_close: false,
            highlight_pointer: false,
            check_releases: false,
            language: "system".into(),
            theme: "system".into(),
            rows: 5,
            show_five: true,
            badge: true,
            window: "five".into(),
            low: 0,
            auto_reset: false,
            monitor: true,
            updates: true,
        }
    }
}
impl Settings {
    fn check(&self) -> Result<()> {
        ensure!(
            matches!(
                self.language.as_str(),
                "system" | "en" | "it" | "zh-CN" | "es" | "hi"
            ) && matches!(
                self.layout.as_str(),
                "compact" | "comfortable" | "dashboard"
            ) && self.blur <= 24
                && self.glass <= 60
                && (!self.auto_switch || self.monitor)
                && matches!(self.theme.as_str(), "system" | "dark" | "light")
                && matches!(self.rows, 3 | 5 | 8)
                && matches!(self.window.as_str(), "five" | "weekly")
                && self.low <= 99,
            "Invalid preferences."
        );
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Status {},
    Waitrefresh {
        seen: usize,
    },
    Startrefresh {
        id: Option<Uuid>,
        #[serde(default)]
        automatic: bool,
    },
    Style {
        id: Uuid,
        style: Style,
        #[serde(default)]
        avatar: Option<String>,
        #[serde(default)]
        wallpaper: Option<String>,
    },
    Asset {
        id: Uuid,
        kind: String,
    },
    History {},
    Diagnostics {},
    Subscription {
        id: Uuid,
        confirmed: bool,
    },
    Startup {
        enabled: bool,
        confirmed: bool,
    },
    Checkrelease {
        confirmed: bool,
        #[serde(default)]
        automatic: bool,
    },
    Openrelease {
        confirmed: bool,
    },
    Repair {
        confirmed: bool,
    },
    Launch {
        id: Uuid,
    },
    Companion {
        action: String,
    },
    Project {
        id: Uuid,
        action: String,
    },
    Security {
        action: String,
        #[serde(default)]
        pin: Option<String>,
        #[serde(default, rename = "oldPin")]
        old_pin: Option<String>,
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        minutes: Option<u16>,
        confirmed: bool,
    },
    Backup {
        action: String,
        password: String,
        confirmed: bool,
    },
    Wipe {
        confirmed: bool,
        #[serde(default)]
        pin: Option<String>,
    },
    Login {
        provider: Provider,
    },
    Cancel {},
    Register {
        provider: Provider,
        confirmed: bool,
    },
    Switch {
        id: Uuid,
        confirmed: bool,
        #[serde(default)]
        force: bool,
        #[serde(default)]
        verify: bool,
        #[serde(default)]
        launch: bool,
        #[serde(default)]
        automatic: bool,
    },
    Refresh {
        id: Option<Uuid>,
        #[serde(default)]
        automatic: bool,
    },
    Settings {
        settings: Settings,
    },
    Pin {
        id: Uuid,
        pinned: bool,
    },
    Note {
        id: Uuid,
        note: String,
    },
    Move {
        id: Uuid,
        to: Uuid,
    },
    Remove {
        id: Uuid,
        confirmed: bool,
    },
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Account {
    id: Uuid,
    provider: Provider,
    key: String,
    name: String,
    email: String,
    plan: Option<String>,
    valid_until: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot_checked_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subscription: Option<codex::billing::Subscription>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subscription_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    billing_attempt: Option<chrono::DateTime<Utc>>,
    active: bool,
    previous: bool,
    pinned: bool,
    note: String,
    usage: Option<Value>,
    error: Option<String>,
    updated_at: Option<String>,
    #[serde(default)]
    style: Style,
    #[serde(default)]
    project: Option<PathBuf>,
}
impl Account {
    fn new(id: Uuid, provider: Provider, identity: &Value) -> Result<Self> {
        let field = |k: &str| {
            identity[k]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() <= 400 && !s.chars().any(char::is_control))
                .map(str::to_owned)
        };
        Ok(Self {
            id,
            provider,
            key: field("key").context("Profile identity missing.")?,
            name: field("name").unwrap_or_default(),
            email: field("email").context("No account email.")?,
            plan: field("plan"),
            valid_until: field("validUntil"),
            snapshot_checked_at: field("subscriptionCheckedAt"),
            subscription: None,
            subscription_error: None,
            billing_attempt: None,
            active: false,
            previous: false,
            pinned: false,
            note: String::new(),
            usage: None,
            error: None,
            updated_at: None,
            style: Style::default(),
            project: None,
        })
    }
    fn view(&self) -> Value {
        json!({"style":self.style,"projectSet":self.project.is_some(),"id":self.id,"provider":self.provider,"name":self.name,"email":self.email,"note":self.note,
        "pinned":self.pinned,"active":self.active,"previous":self.previous,"plan":self.plan,"validUntil":self.valid_until,
        "subscription":self.subscription,"subscriptionError":self.subscription_error,"snapshotCheckedAt":self.snapshot_checked_at,
        "usage":self.usage,"error":self.error,"updatedAt":self.updated_at})
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    #[serde(default)]
    security: Security,
    accounts: Vec<Account>,
    settings: Settings,
    log: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    release: Option<Value>,
}
impl Index {
    // Apply conservative defaults only on first use. Existing files always
    // retain their recorded encryption format and monitoring choice.
    fn fresh(published_windows: bool) -> Self {
        let mut db = Self::default();
        if published_windows {
            db.security.encrypted = true;
            db.settings.monitor = false;
        }
        db
    }
    fn view(&self) -> Value {
        let locked = self.security.locked();
        let accounts = if locked {
            Vec::new()
        } else {
            self.accounts.iter().map(Account::view).collect::<Vec<_>>()
        };
        let mut settings = self.settings.clone();
        if locked {
            settings.monitor = false;
            settings.badge = false;
            settings.auto_switch = false;
            settings.auto_reset = false;
        }
        let desktop = cfg!(feature = "desktop") && !locked;
        let mut options = serde_json::to_value(&settings).unwrap_or_default();
        options["liveBilling"] = settings.live_billing.into();
        options["keepReaders"] = settings.keep_readers.into();
        options["directUsage"] = settings.direct_usage.into();
        options["checkReleases"] = settings.check_releases.into();
        options["hideOnClose"] = settings.hide_on_close.into();
        options["highlightPointer"] = settings.highlight_pointer.into();
        json!({"version":VERSION,"platform":std::env::consts::OS,"accounts":accounts,
            "capabilities":{"fastRefresh":true,"readerPool":true,"waitRefresh":true,"macProtection":cfg!(target_os="macos"),"zeroOpacity":true,"billing":true,"nativeDesktop":desktop,"startup":desktop,"updates":desktop},
            "startup":desktop && platform::startup_enabled(),
            "release":if desktop{self.release.as_ref()}else{None},
               "settings":options,"log":if locked {&[][..]} else {self.log.as_slice()}, "locked":locked,"security":self.security.view()})
    }
    fn event(&mut self, msg: &str) {
        self.log.insert(
            0,
            format!("{}  {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M")),
        );
        self.log.truncate(100)
    }
    fn pos(&self, id: Uuid) -> Result<usize> {
        self.accounts
            .iter()
            .position(|a| a.id == id)
            .context("Unknown account. Reopen Account Switcher.")
    }
    fn select(&mut self, id: Uuid, provider: Provider) {
        for a in self.accounts.iter_mut().filter(|a| a.provider == provider) {
            a.previous = a.active && a.id != id;
            a.active = a.id == id;
        }
    }
    fn validate(&self) -> Result<()> {
        self.settings.check()?;
        self.security.check()?;
        ensure!(
            self.accounts.len() <= 64,
            "This version supports up to 64 saved profiles."
        );
        for (i, a) in self.accounts.iter().enumerate() {
            a.style.check(a.provider)?;
            for b in &self.accounts[..i] {
                ensure!(
                    (a.style.slot == 0 || a.style.slot != b.style.slot)
                        && a.id != b.id
                        && (a.provider != b.provider
                            || (a.key != b.key && !(a.active && b.active))),
                    "Conflicting profile data. No changes made."
                );
            }
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct Store {
    pub root: PathBuf,
    pub active: PathBuf,
}
impl Store {
    pub fn local() -> Result<Self> {
        let root = dirs::data_local_dir()
            .context("User data folder unavailable.")?
            .join("Account Switch")
            .join("data");
        let active = match std::env::var_os("CODEX_HOME").filter(|s| !s.is_empty()) {
            Some(v) => PathBuf::from(v),
            None => dirs::home_dir()
                .context("Home folder unavailable.")?
                .join(".codex"),
        };
        ensure!(
            active.is_absolute() && !active.starts_with(&root),
            "Invalid Codex home directory."
        );
        Ok(Self { root, active })
    }
    fn home(&self, id: Uuid) -> PathBuf {
        self.root.join("profiles").join(id.to_string())
    }
    fn lock(&self) -> Result<File> {
        self.lock_with_readers(None)
    }
    fn lock_with_readers(&self, readers: Option<&codex::Warm>) -> Result<File> {
        platform::private_dir(&self.root)?;
        let path = self.root.join("transaction.lock");
        platform::reject_links(&path)?;
        let f = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        f.try_lock()
            .map_err(|_| anyhow::anyhow!("Account Switcher is busy. Try again shortly."))?;
        self.cleanup_sessions(readers)?;
        Ok(f)
    }
    fn read(&self) -> Result<Index> {
        let path = self.root.join("index.json");
        platform::reject_links(&path)?;
        if !path.try_exists()? {
            return Ok(Index::fresh(cfg!(any(windows, target_os = "macos"))));
        }
        ensure!(
            path.is_file() && path.metadata()?.len() < 2_000_000,
            "Invalid Account Switcher index."
        );
        let db: Index = serde_json::from_slice(&fs::read(path)?)
            .context("Account Switcher index is damaged. No changes made.")?;
        db.validate()?;
        Ok(db)
    }
    fn save(&self, db: &Index) -> Result<()> {
        db.validate()?;
        let encoded = serde_json::to_vec(db)?;
        ensure!(
            encoded.len() < 900_000,
            "Account Switcher data limit exceeded."
        );
        platform::atomic_write(&self.root.join("index.json"), &encoded)
    }
    pub fn state(&self) -> Result<Value> {
        Ok(self.read()?.view())
    }
    pub fn enroll(&self, provider: Provider, register: bool, cancel: &AtomicBool) -> Result<Value> {
        let _guard = self.lock()?;
        let mut db = self.read()?;
        ensure!(!db.security.locked(), "Unlock Account Switcher first.");
        db.security.touch();
        let id = Uuid::new_v4();
        let home = self.home(id);
        platform::private_dir(home.parent().unwrap())?;
        let staging = tempfile::Builder::new()
            .prefix(".adding-")
            .tempdir_in(home.parent().unwrap())?;
        platform::private_dir(staging.path())?;
        let info = match (provider, register) {
            (Provider::Codex, true) => codex::register(&self.active, staging.path())?,
            (Provider::Codex, false) => codex::login(staging.path(), cancel)?,
            (Provider::Antigravity, true) => ag::register(staging.path())?,
            (Provider::Antigravity, false) => ag::login(staging.path(), cancel)?,
        };
        ensure!(
            !cancel.load(std::sync::atomic::Ordering::Acquire),
            "Sign-in cancelled."
        );
        let mut account = Account::new(id, provider, &info)?;
        if db.security.encrypted {
            vault::seal_login(staging.path(), provider)?;
        }
        let matched = db
            .accounts
            .iter()
            .position(|a| a.provider == provider && a.key == account.key);
        let mut retired = None;
        let mut remap = None;
        if let Some(i) = matched {
            let old = &db.accounts[i];
            ensure!(
                register || !old.active,
                "This profile is already active. Register the current login to update it."
            );
            account.note = old.note.clone();
            account.pinned = old.pinned;
            account.previous = old.previous;
            account.usage = old.usage.clone();
            account.updated_at = old.updated_at.clone();
            if db.settings.live_billing {
                account.subscription = old.subscription.clone();
                account.subscription_error = old.subscription_error.clone();
                account.billing_attempt = old.billing_attempt;
            }
            account.style = old.style.clone();
            account.project = old.project.clone();
            self.copy_photos(old, staging.path())?;
            // The login snapshot can rotate. A pending redemption still
            // belongs to this identity and must survive re-registration.
            if provider == Provider::Codex {
                let history = self.home(old.id).join("reset-history.json");
                platform::reject_links(&history)?;
                if history.try_exists()? {
                    ensure!(
                        history.is_file() && history.metadata()?.len() < 256 * 1024,
                        "Reset history requires review."
                    );
                    platform::atomic_write(
                        &staging.path().join("reset-history.json"),
                        &fs::read(history)?,
                    )?;
                }
            }
            retired = Some(self.home(old.id));
            remap = Some((old.id, id));
            db.accounts[i] = account;
        } else {
            db.accounts.push(account);
        }
        if register {
            db.select(id, provider);
        }
        db.event(if register {
            "Current profile registered"
        } else {
            "Profile added via browser sign-in"
        });
        db.validate()?;
        ensure!(!home.try_exists()?, "Profile storage conflict.");
        fs::rename(staging.path(), &home).context("Unable to finish saving profile.")?;
        if let Err(e) = self.save(&db) {
            let _ = fs::rename(&home, staging.path());
            return Err(e);
        }
        if remap.is_some() {
            let _ = self.record(&db, None, remap);
        }
        if let Some(path) = retired {
            self.clear_profile(&path)?;
        }
        Ok(db.view())
    }
    fn clear_profile(&self, dir: &Path) -> Result<()> {
        ensure!(
            dir.parent() == Some(self.root.join("profiles").as_path())
                && dir
                    .file_name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .is_some(),
            "Unexpected profile path."
        );
        platform::reject_links(dir)?;
        if dir.try_exists()? {
            fs::remove_dir_all(dir)
                .context("Profile was unlisted, but local files could not be removed.")?;
        }
        Ok(())
    }
    fn switch(
        &self,
        db: &mut Index,
        idx: usize,
        force: bool,
        automatic: bool,
    ) -> Result<Option<String>> {
        let row = db.accounts[idx].clone();
        ensure!(!row.active, "This profile is already active.");
        ensure!(
            row.subscription_error.as_deref() != Some("mismatch"),
            "This saved account no longer matches its workspace. Check the login first."
        );
        let next = self.working(&row, db.security.encrypted)?;
        let target = next.path();
        let old = db
            .accounts
            .iter()
            .find(|a| a.provider == row.provider && a.active)
            .cloned();
        let prior = old
            .as_ref()
            .map(|p| self.working(p, db.security.encrypted))
            .transpose()?;
        let prev = prior.as_ref().map(vault::Working::path);
        let inspect = |p: &Path| match row.provider {
            Provider::Codex => codex::identity(p),
            Provider::Antigravity => ag::identity(p),
        };
        ensure!(
            inspect(target)?["key"] == row.key,
            "The saved account has changed. Sign in again."
        );
        if let (Some(p), Some(old)) = (prev, old.as_ref()) {
            ensure!(
                inspect(p)?["key"] == old.key,
                "Active snapshot no longer matches its saved label."
            );
        }
        db.select(row.id, row.provider);
        db.event(if automatic {
            "Automatic switch after a zero allowance"
        } else {
            "Confirmed account switch"
        });
        let theme_warning = std::cell::Cell::new(false);
        let commit = || {
            if let Some(p) = &prior {
                p.sync()?;
            }
            self.save(db)?;
            if row.provider == Provider::Codex
                && self
                    .apply_theme(row.style.match_theme.then_some(row.style.accent.as_str()))
                    .is_err()
            {
                theme_warning.set(true);
                db.event("Codex theme unchanged. Check appearance settings");
                let _ = self.save(db);
            }
            Ok(())
        };
        let result = match row.provider {
            Provider::Codex => {
                codex::switch_with_commit(&self.active, prev, target, force, commit)?
            }
            Provider::Antigravity => ag::switch(prev, target, commit)?,
        };
        Ok(result["warning"].as_str().map(str::to_string).or_else(|| {
            theme_warning.get().then(|| {
                "Account switched. Your Codex theme was left alone. Check appearance settings."
                    .to_owned()
            })
        }))
    }
    pub fn run(&self, req: Request) -> Result<Value> {
        if matches!(req, Request::Status {}) {
            return self.state();
        }
        if matches!(req, Request::Asset { .. } | Request::History {}) {
            let db = self.read()?;
            ensure!(!db.security.locked(), "Unlock Account Switcher first.");
            return match req {
                Request::Asset { id, kind } => self.asset(&db, id, &kind),
                Request::History {} => self.history_view(&db),
                _ => unreachable!(),
            };
        }
        if let Request::Register {
            provider,
            confirmed: true,
        } = req
        {
            return self.enroll(provider, true, &AtomicBool::new(false));
        }
        // The companion decodes images on another thread and only reads
        // atomically published state. It must never hold the profile writer
        // lock while a separate Chrome port is setting up the overlay.
        if let Request::Companion { action } = &req {
            let db = self.read()?;
            ensure!(
                action == "stop" || !db.security.locked(),
                "Unlock Account Switcher first."
            );
            crate::companion::request(self, action)?;
            return self.state();
        }
        let _guard = self.lock()?;
        let mut db = self.read()?;
        if let Request::Security {
            action,
            pin,
            old_pin,
            enabled,
            minutes,
            confirmed: true,
        } = req
        {
            return self.secure(&mut db, &action, pin, old_pin, enabled, minutes);
        }
        ensure!(!db.security.locked(), "Unlock Account Switcher first.");
        if !matches!(
            req,
            Request::History {}
                | Request::Asset { .. }
                | Request::Diagnostics {}
                | Request::Companion { .. }
                | Request::Checkrelease {
                    automatic: true,
                    ..
                }
                | Request::Refresh {
                    automatic: true,
                    ..
                }
                | Request::Switch {
                    automatic: true,
                    ..
                }
        ) {
            db.security.touch();
        }
        let refresh = matches!(req, Request::Refresh { .. });
        match req {
            Request::Style {
                id,
                style,
                avatar,
                wallpaper,
            } => return self.style(&mut db, id, style, avatar, wallpaper),
            Request::History {} => return self.history_view(&db),
            Request::Asset { id, kind } => return self.asset(&db, id, &kind),
            Request::Project { id, action } => self.project(&mut db, id, &action)?,
            Request::Backup {
                action,
                password,
                confirmed: true,
            } => return self.backup(&mut db, &action, password),
            Request::Wipe {
                confirmed: true,
                pin,
            } => return self.wipe(&mut db, pin),
            Request::Diagnostics {} => {
                let mut view = db.view();
                let (registered, origin) = platform::registration_health().unwrap_or_default();
                view["diagnostics"] = json!({"desktop":platform::benchmark_discovery().unwrap_or(false),"cli":platform::codex_cli().is_ok(),
                    "registered":registered,"origin":origin,"data":true,"backup":self.backup_file().is_file(),"protected":db.security.encrypted,
                    "version":VERSION,"companion":cfg!(windows),"mac":cfg!(target_os="macos"),"hosted":false});
                return Ok(view);
            }
            Request::Subscription {
                id,
                confirmed: true,
            } => self.subscription(&mut db, id, true)?,
            Request::Startup {
                enabled,
                confirmed: true,
            } => {
                ensure!(
                    cfg!(feature = "desktop"),
                    "Launch at login is a desktop preference."
                );
                platform::set_startup(enabled)?;
                db.event(if enabled {
                    "Launch at login enabled"
                } else {
                    "Launch at login disabled"
                });
            }
            Request::Checkrelease {
                confirmed: true,
                automatic,
            } => {
                ensure!(
                    cfg!(feature = "desktop") && (!automatic || db.settings.check_releases),
                    "Release checks are off."
                );
                db.release = Some(crate::online::latest()?);
            }
            Request::Openrelease { confirmed: true } => {
                ensure!(
                    cfg!(feature = "desktop"),
                    "Open the release page from the desktop edition."
                );
                platform::open_release()?;
            }
            Request::Repair { confirmed: true } => {
                platform::repair()?;
                db.event("Chrome registration repaired");
            }
            Request::Launch { id } => {
                let a = &db.accounts[db.pos(id)?];
                ensure!(
                    a.provider == Provider::Codex
                        && a.active
                        && codex::identity(&self.active)?["key"] == a.key,
                    "Launch requires the verified active Codex profile."
                );
                if !platform::desktop_running()? {
                    self.apply_theme(a.style.match_theme.then_some(a.style.accent.as_str()))?;
                }
                platform::reopen_desktop()?;
                if db.settings.restore_project
                    && let Some(dir) = &a.project
                {
                    platform::open_project(dir)?;
                }
                db.event("Opened Codex Desktop");
            }
            Request::Note { id, note } => {
                let n = note.trim();
                ensure!(
                    n.chars().count() <= 80 && !n.chars().any(char::is_control),
                    "Notes must be at most 80 characters on one line."
                );
                let i = db.pos(id)?;
                db.accounts[i].note = n.into();
            }
            Request::Pin { id, pinned } => {
                let i = db.pos(id)?;
                db.accounts[i].pinned = pinned;
            }
            Request::Move { id, to } => {
                let i = db.pos(id)?;
                let j = db.pos(to)?;
                ensure!(
                    db.accounts[i].provider == db.accounts[j].provider,
                    "Reorder within a provider."
                );
                let a = db.accounts.remove(i);
                db.accounts.insert(j, a);
            }
            Request::Settings { mut settings } => {
                settings.check()?;
                if !settings.keep_readers {
                    settings.direct_usage = false;
                }
                if settings.auto_reset != db.settings.auto_reset {
                    db.event(if settings.auto_reset {
                        "Automatic resets enabled"
                    } else {
                        "Automatic resets disabled"
                    });
                }
                if !settings.live_billing {
                    for a in &mut db.accounts {
                        a.clear_billing();
                    }
                }
                db.settings = settings;
            }
            Request::Refresh { id, automatic } => {
                ensure!(
                    !automatic || db.settings.monitor,
                    "Background checks are disabled."
                );
                self.refresh(&mut db, id, true)?;
            }
            Request::Switch {
                id,
                confirmed: true,
                force,
                verify,
                launch,
                automatic,
            } => {
                if automatic {
                    ensure!(
                        !force && !launch,
                        "Automatic switching never forces exit or launches a closed app."
                    );
                    self.automatic_allowed(&db, id)?;
                }
                let i = db.pos(id)?;
                ensure!(
                    !verify || db.accounts[i].provider == Provider::Codex,
                    "Live verification is available for Codex only."
                );
                let started = std::time::Instant::now();
                let mut warning = self.switch(&mut db, i, force, automatic)?;
                if db.accounts[i].provider == Provider::Codex {
                    if launch
                        && !platform::desktop_running().unwrap_or(true)
                        && platform::reopen_desktop().is_err()
                    {
                        warning = Some("Account switched. Open Codex Desktop manually.".to_owned());
                    }
                    if db.settings.restore_project
                        && let Some(path) = &db.accounts[i].project
                        && platform::desktop_running().unwrap_or(false)
                        && platform::open_project(path).is_err()
                        && warning.is_none()
                    {
                        warning = Some(
                            "Account switched. Could not open the configured project.".to_owned(),
                        );
                    }
                }
                let switch_ms = started.elapsed().as_millis();
                #[cfg(windows)]
                if !automatic
                    && db.accounts[i].provider == Provider::Codex
                    && db.settings.highlight_pointer
                {
                    crate::companion::locate();
                }
                let mut history_ok = self.record(&db, Some((id, switch_ms)), None).is_ok();
                if verify {
                    // Account activation has already been committed. A slow or
                    // unsuccessful provider check must never trigger rollback or
                    // turn a completed switch into a reported failed switch.
                    let refreshed = self.refresh(&mut db, Some(id), false).is_ok();
                    let a = &db.accounts[i];
                    let verified = refreshed
                        && a.active
                        && a.id == id
                        && a.error.is_none()
                        && a.usage.is_some();
                    let result = if verified {
                        "Live Codex identity and usage verified"
                    } else {
                        "Live Codex verification incomplete"
                    };
                    db.event(&format!("{result} after switching in {switch_ms} ms"));
                    if warning.is_some() {
                        db.event("Check the Desktop and appearance settings");
                    }
                    history_ok &= self.record(&db, None, None).is_ok();
                    if !history_ok {
                        db.event("Local usage history could not be updated");
                    }
                    let saved = self.save(&db).is_ok();
                    let mut view = db.view();
                    view["verification"] =
                        json!({"verified":verified,"switchMs":switch_ms,"saved":saved});
                    if let Some(w) = warning {
                        view["message"] = w.into();
                    }
                    return Ok(view);
                }
                let mut view = db.view();
                view["switchMs"] = json!(switch_ms);
                if !history_ok {
                    view["message"] =
                        "Account switched. The local timeline could not be saved.".into();
                }
                if let Some(w) = warning {
                    view["message"] = w.into();
                }
                return Ok(view);
            }
            Request::Remove {
                id,
                confirmed: true,
            } => {
                let i = db.pos(id)?;
                let row = &db.accounts[i];
                ensure!(
                    !row.active,
                    "Switch away from this profile before removing it."
                );
                let dir = self.home(id);
                platform::reject_links(&dir)?;
                db.accounts.remove(i);
                db.event("Removed an inactive profile");
                self.save(&db)?;
                self.clear_profile(&dir)?;
                let _ = self.record(&db, None, None);
                return Ok(db.view());
            }
            _ => bail!("Explicit confirmation is required."),
        }
        self.save(&db)?;
        if refresh && self.record(&db, None, None).is_err() {
            db.event("Local history could not be updated");
            let _ = self.save(&db);
        }
        Ok(db.view())
    }
}
#[cfg(test)]
mod tests;
