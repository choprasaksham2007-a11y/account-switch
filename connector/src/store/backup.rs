//! One private local archive per Windows user. Never send login bytes across
//! the extension boundary. Restore into an empty store, never the active home.
use super::*;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{AeadInPlace, OsRng, rand_core::RngCore},
};
use zeroize::{Zeroize, Zeroizing};
const MAGIC: &[u8; 8] = b"ASBK002\n";
const MAX: usize = 80 * 1024 * 1024;
const HEADER: usize = 8 + 16 + 24;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    accounts: Vec<Account>,
    settings: Settings,
    items: Vec<Record>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: Uuid,
    login: String,
    photos: Option<String>,
    resets: Option<String>,
}
impl Drop for Record {
    fn drop(&mut self) {
        self.login.zeroize();
    }
}
fn cipher(password: &str, salt: &[u8]) -> Result<XChaCha20Poly1305> {
    ensure!(
        password.chars().count() >= 12 && password.len() <= 256,
        "Use a backup passphrase with at least 12 characters and at most 256 bytes."
    );
    let mut key = Zeroizing::new([0u8; 32]);
    let params = Params::new(65536, 3, 1, Some(32))
        .map_err(|_| anyhow::anyhow!("Invalid archive settings."))?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut *key)
        .map_err(|_| anyhow::anyhow!("Could not protect the local backup."))?;
    Ok(XChaCha20Poly1305::new((&*key).into()))
}
fn encode(password: &str, bytes: &mut Vec<u8>) -> Result<Vec<u8>> {
    ensure!(
        bytes.len() <= MAX - HEADER - 16,
        "Backup exceeds the allowed size."
    );
    let mut header = [0u8; HEADER];
    header[..8].copy_from_slice(MAGIC);
    OsRng.fill_bytes(&mut header[8..]);
    let c = cipher(password, &header[8..24])?;
    c.encrypt_in_place(XNonce::from_slice(&header[24..]), &header, bytes)
        .map_err(|_| anyhow::anyhow!("Could not encrypt your backup."))?;
    Ok([header.as_slice(), bytes.as_slice()].concat())
}
fn decode(password: &str, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(
        (HEADER + 16..=MAX).contains(&bytes.len()) && bytes.starts_with(MAGIC),
        "Invalid Account Switcher backup."
    );
    let (header, payload) = bytes.split_at(HEADER);
    let mut plain = Zeroizing::new(payload.to_vec());
    cipher(password, &header[8..24])?
        .decrypt_in_place(XNonce::from_slice(&header[24..]), header, &mut *plain)
        .map_err(|_| anyhow::anyhow!("Incorrect passphrase or damaged backup. No changes made."))?;
    Ok(plain)
}
fn optional(dir: &Path, name: &str, max: u64) -> Result<Option<String>> {
    let file = dir.join(name);
    platform::reject_links(&file)?;
    if !file.try_exists()? {
        return Ok(None);
    }
    Ok(Some(
        STANDARD.encode(vault::read_bytes(&file, max)?.as_slice()),
    ))
}
impl Store {
    pub(super) fn backup_file(&self) -> PathBuf {
        self.root.join("backups/Account-Switch.asbackup")
    }
    fn export_backup(&self, db: &Index, password: &str) -> Result<()> {
        ensure!(!db.accounts.is_empty(), "There are no profiles to back up.");
        let mut items = vec![];
        let mut total = 0usize;
        for a in &db.accounts {
            let dir = self.home(a.id);
            let saved = self.working(a, db.security.encrypted)?;
            let source = if a.active && a.provider == Provider::Codex {
                self.active.as_path()
            } else {
                saved.path()
            };
            ensure!(
                vault::identity(source, a.provider)?["key"] == a.key,
                "Re-register the changed login before exporting."
            );
            let bytes = vault::read_bytes(&source.join(vault::slot(a.provider)), 2 * 1024 * 1024)?;
            let row = Record {
                id: a.id,
                login: STANDARD.encode(bytes.as_slice()),
                photos: optional(&dir, "photos.json", 643000)?,
                resets: optional(&dir, "reset-history.json", 256 * 1024)?,
            };
            total += row.login.len()
                + row.photos.as_ref().map_or(0, String::len)
                + row.resets.as_ref().map_or(0, String::len);
            ensure!(
                total < MAX,
                "Saved account data is too large for one backup."
            );
            items.push(row);
        }
        let mut payload = Zeroizing::new(serde_json::to_vec(&Archive {
            accounts: db.accounts.clone(),
            settings: db.settings.clone(),
            items,
        })?);
        let encoded = encode(password, &mut payload)?;
        let restored = decode(password, &encoded)?;
        let _: Archive = serde_json::from_slice(&restored)?;
        let file = self.backup_file();
        platform::private_dir(file.parent().unwrap())?;
        platform::atomic_write(&file, &encoded)?;
        ensure!(
            vault::read_bytes(&file, MAX as u64)?.as_slice() == encoded,
            "Could not verify the encrypted backup."
        );
        Ok(())
    }
    fn restore_backup(&self, db: &mut Index, password: &str) -> Result<()> {
        ensure!(
            db.accounts.is_empty(),
            "Restore is only available in an empty profile store."
        );
        let payload = decode(
            password,
            &vault::read_bytes(&self.backup_file(), MAX as u64)?,
        )?;
        let Archive {
            mut accounts,
            mut settings,
            items,
        } = serde_json::from_slice(&payload).context("Invalid backup contents.")?;
        ensure!(
            !accounts.is_empty() && accounts.len() == items.len() && accounts.len() <= 64,
            "Unexpected number of profiles."
        );
        // No automatic actions, stale login claims, external paths or hardware
        // authentication preferences are trusted from an imported backup.
        settings.auto_reset = false;
        settings.auto_switch = false;
        settings.monitor = false;
        settings.quick = false;
        settings.tray = false;
        settings.widget = false;
        settings.restore_project = false;
        settings.auto_update = false;
        settings.live_billing = false;
        settings.check_releases = false;
        settings.hide_on_close = false;
        for a in &mut accounts {
            a.active = false;
            a.previous = false;
            a.project = None;
            a.clear_billing();
            a.style.overlay = false;
            a.style.match_theme = false;
            a.updated_at = None;
            a.usage = None;
            a.error = None;
        }
        let mut next = Index {
            accounts,
            settings,
            ..Default::default()
        };
        next.security.encrypted = cfg!(any(windows, target_os = "macos"));
        next.validate()?;
        let root = self.root.join("profiles");
        platform::private_dir(&root)?;
        let stage = tempfile::Builder::new()
            .prefix(".restore-")
            .tempdir_in(&self.root)?;
        platform::private_dir(stage.path())?;
        for (a, item) in next.accounts.iter().zip(items.iter()) {
            ensure!(
                a.id == item.id && !self.home(a.id).try_exists()?,
                "A saved profile already exists. Check your local files."
            );
            let path = stage.path().join(a.id.to_string());
            platform::private_dir(&path)?;
            let bytes = Zeroizing::new(STANDARD.decode(&item.login)?);
            ensure!(bytes.len() <= 2 * 1024 * 1024, "Invalid login size.");
            platform::atomic_write(&path.join(vault::slot(a.provider)), &bytes)?;
            let identity = vault::identity(&path, a.provider)?;
            ensure!(
                identity["key"] == a.key && identity["email"] == a.email,
                "The account identity in this backup is inconsistent."
            );
            if next.security.encrypted {
                vault::seal_login(&path, a.provider)?;
            }
            for (name, encoded, limit) in [
                ("photos.json", &item.photos, 643000),
                ("reset-history.json", &item.resets, 256 * 1024),
            ] {
                if let Some(v) = encoded {
                    let data = STANDARD.decode(v)?;
                    ensure!(data.len() <= limit, "Invalid profile attachment.");
                    let _: Value = serde_json::from_slice(&data)?;
                    platform::atomic_write(&path.join(name), &data)?;
                }
            }
        }
        next.security = std::mem::take(&mut db.security);
        next.security.encrypted = cfg!(any(windows, target_os = "macos"));
        next.event("Backup restored. Register your active login before switching");
        let mut installed = vec![];
        let result = (|| -> Result<()> {
            for a in &next.accounts {
                let target = self.home(a.id);
                fs::rename(stage.path().join(a.id.to_string()), &target)?;
                installed.push(target);
            }
            self.save(&next)
        })();
        if let Err(e) = result {
            for dir in installed {
                let _ = self.clear_profile(&dir);
            }
            return Err(e);
        }
        *db = next;
        Ok(())
    }
    pub(super) fn backup(&self, db: &mut Index, action: &str, password: String) -> Result<Value> {
        let password = Zeroizing::new(password);
        match action {
            "export" => {
                self.export_backup(db, &password)?;
                db.event("Verified encrypted backup saved locally");
                self.save(db)?;
            }
            "restore" => self.restore_backup(db, &password)?,
            _ => bail!("Unsupported backup action."),
        }
        Ok(db.view())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_authentication() -> Result<()> {
        let mut plain = b"synthetic placeholder".to_vec();
        let original = plain.clone();
        let key = "example test only";
        let mut blob = encode(key, &mut plain)?;
        assert_ne!(&blob[HEADER..HEADER + original.len()], original);
        assert_eq!(*decode(key, &blob)?, original);
        blob[HEADER] ^= 1;
        assert!(decode(key, &blob).is_err());
        Ok(())
    }
}
