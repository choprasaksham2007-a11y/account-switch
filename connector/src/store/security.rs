use super::*;
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use zeroize::Zeroizing;

#[derive(Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Security {
    pub(super) encrypted: bool,
    pin_hash: Option<String>,
    hello: bool,
    last_access: i64,
    idle_minutes: u16,
    attempts: u8,
    retry_at: i64,
}
impl Default for Security {
    fn default() -> Self {
        Self {
            encrypted: false,
            pin_hash: None,
            hello: false,
            last_access: 0,
            idle_minutes: 10,
            attempts: 0,
            retry_at: 0,
        }
    }
}
impl Security {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(
            (1..=120).contains(&self.idle_minutes)
                && (!self.hello || self.pin_hash.is_some())
                && (self.pin_hash.is_none() || self.encrypted),
            "Check your security settings."
        );
        Ok(())
    }
    pub(super) fn has_pin(&self) -> bool {
        self.pin_hash.is_some()
    }
    pub(super) fn locked(&self) -> bool {
        let now = Utc::now().timestamp();
        self.pin_hash.is_some()
            && (self.last_access > now
                || now.saturating_sub(self.last_access) >= i64::from(self.idle_minutes) * 60)
    }
    pub(super) fn touch(&mut self) {
        if self.pin_hash.is_some() {
            self.last_access = Utc::now().timestamp();
        }
    }
    pub(super) fn view(&self) -> Value {
        json!({"encrypted":self.encrypted,"locked":self.locked(),"pin":self.pin_hash.is_some(),"hello":self.hello,"idleMinutes":self.idle_minutes,"lockAt":(self.pin_hash.is_some() && !self.locked()).then(|| self.last_access.saturating_add(i64::from(self.idle_minutes) * 60).saturating_mul(1000))})
    }
    fn set(&mut self, pin: &str) -> Result<()> {
        ensure!(self.encrypted, "Protect saved logins before setting a PIN.");
        ensure!(
            (6..=12).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit()),
            "Use 6 to 12 digits for the PIN."
        );
        let salt = SaltString::generate(&mut OsRng);
        let hash = Zeroizing::new(
            Argon2::default()
                .hash_password(pin.as_bytes(), &salt)
                .map_err(|_| anyhow::anyhow!("PIN setup failed."))?
                .to_string(),
        );
        self.pin_hash = Some(STANDARD.encode(platform::protect(hash.as_bytes())?.as_slice()));
        self.touch();
        Ok(())
    }
    fn verify(&mut self, pin: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        ensure!(
            now >= self.retry_at,
            "Too many attempts. Wait before trying again."
        );
        let encoded = self.pin_hash.as_ref().context("Set up a PIN first.")?;
        let hash = platform::unprotect(&STANDARD.decode(encoded)?)?;
        let expected = PasswordHash::new(std::str::from_utf8(&hash)?)
            .map_err(|_| anyhow::anyhow!("Check your saved security settings."))?;
        let ok = (6..=12).contains(&pin.len())
            && Argon2::default()
                .verify_password(pin.as_bytes(), &expected)
                .is_ok();
        if !ok {
            self.attempts = self.attempts.saturating_add(1);
            if self.attempts >= 4 {
                self.retry_at = now + (5i64 << self.attempts.saturating_sub(4).min(6));
            }
            bail!("Incorrect PIN.");
        }
        self.attempts = 0;
        self.retry_at = 0;
        self.touch();
        Ok(())
    }
}
impl Store {
    pub(super) fn check_pin(&self, db: &mut Index, pin: &str) -> Result<()> {
        if let Err(e) = db.security.verify(pin) {
            self.save(db)?;
            return Err(e);
        }
        Ok(())
    }
    pub(super) fn secure(
        &self,
        db: &mut Index,
        action: &str,
        pin: Option<String>,
        old_pin: Option<String>,
        enabled: Option<bool>,
        minutes: Option<u16>,
    ) -> Result<Value> {
        let pin = Zeroizing::new(pin.unwrap_or_default());
        let old = Zeroizing::new(old_pin.unwrap_or_default());
        ensure!(
            !db.security.locked() || matches!(action, "unlock" | "hello-unlock" | "lock"),
            "Unlock Account Switcher first."
        );
        match action {
            "encrypt" if enabled == Some(true) => self.protect_accounts(db)?,
            "enablepin" if db.security.pin_hash.is_none() => {
                db.security.set(&pin)?;
                db.event("Profile PIN enabled");
            }
            "changepin" => {
                self.check_pin(db, &old)?;
                db.security.set(&pin)?;
                db.event("Profile PIN changed");
            }
            "disablepin" => {
                self.check_pin(db, &pin)?;
                db.security.pin_hash = None;
                db.security.hello = false;
                db.event("Profile PIN disabled");
            }
            "idle" => {
                db.security.idle_minutes = minutes.context("Select the idle timeout.")?;
                db.security.check()?;
            }
            "lock" if db.security.pin_hash.is_some() => {
                db.security.last_access = 0;
            }
            "unlock" => self.check_pin(db, &pin)?,
            "hello" if db.security.pin_hash.is_some() => {
                let v = enabled.context("Choose whether to enable Windows Hello.")?;
                if v {
                    platform::hello()?;
                }
                db.security.hello = v;
            }
            "hello-unlock" if db.security.hello && db.security.pin_hash.is_some() => {
                platform::hello()?;
                db.security.attempts = 0;
                db.security.retry_at = 0;
            }
            _ => bail!("Unsupported security action."),
        }
        if action != "lock" {
            db.security.touch();
        }
        self.save(db)?;
        Ok(db.view())
    }

    pub(super) fn wipe(&self, db: &mut Index, pin: Option<String>) -> Result<Value> {
        ensure!(!db.security.locked(), "Unlock Account Switcher first.");
        if db.security.pin_hash.is_some() {
            self.check_pin(db, &Zeroizing::new(pin.unwrap_or_default()))?;
        }
        ensure!(
            self.root.is_absolute() && !self.active.starts_with(&self.root),
            "Check the profile storage path."
        );
        let dir = self.root.join("profiles");
        platform::reject_links(&dir)?;
        let mut targets = vec![];
        if dir.try_exists()? {
            for item in fs::read_dir(&dir)? {
                let item = item?;
                ensure!(
                    item.file_type()?.is_dir()
                        && Uuid::parse_str(&item.file_name().to_string_lossy()).is_ok(),
                    "Check the saved profile folder before removing data."
                );
                platform::reject_links(&item.path())?;
                targets.push(item.path());
            }
        }
        if self.root.join("theme-journal.json").try_exists()? {
            self.apply_theme(None)?;
        }
        for p in targets {
            self.clear_profile(&p)?;
        }
        for name in ["history.json", "index.json"] {
            let file = self.root.join(name);
            platform::reject_links(&file)?;
            if file.try_exists()? {
                fs::remove_file(file)?;
            }
        }
        self.state()
    }
}
