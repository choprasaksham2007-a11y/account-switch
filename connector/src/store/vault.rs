//! Only the provider's own active login remains where the provider put it.
//! When protection is enabled, saved credentials use per-user DPAPI. The CLI
//! requires a real file, so inactive operations use a private temporary home.
use super::*;
use tempfile::TempDir;
use zeroize::Zeroizing;
#[cfg(target_os = "macos")]
pub(super) const SEALED: &str = "login.sealed";
#[cfg(not(target_os = "macos"))]
pub(super) const SEALED: &str = "login.dpapi";
pub(super) fn slot(provider: Provider) -> &'static str {
    match provider {
        Provider::Codex => "auth.json",
        Provider::Antigravity => "antigravity-oauth-token",
    }
}
pub(super) fn read_bytes(file: &Path, max: u64) -> Result<Zeroizing<Vec<u8>>> {
    platform::reject_links(file)?;
    ensure!(
        file.is_file() && file.metadata()?.len() <= max,
        "Invalid saved data file."
    );
    Ok(Zeroizing::new(fs::read(file)?))
}
pub(super) fn identity(p: &Path, provider: Provider) -> Result<Value> {
    match provider {
        Provider::Codex => codex::identity(p),
        Provider::Antigravity => ag::identity(p),
    }
}
pub(super) fn seal_to(dir: &Path, bytes: &[u8]) -> Result<()> {
    let protected = platform::protect(bytes)?;
    ensure!(
        platform::unprotect(&protected)?.as_slice() == bytes,
        "Could not verify System protection."
    );
    let output = dir.join(SEALED);
    platform::atomic_write(&output, &protected)?;
    ensure!(
        read_bytes(&output, 4 * 1024 * 1024)?.as_slice() == protected.as_slice(),
        "Check protected file integrity."
    );
    Ok(())
}
pub(super) fn seal_login(dir: &Path, provider: Provider) -> Result<()> {
    let plain = dir.join(slot(provider));
    let bytes = read_bytes(&plain, 2 * 1024 * 1024)?;
    seal_to(dir, &bytes)?;
    ensure!(
        read_bytes(&plain, 2 * 1024 * 1024)?.as_slice() == bytes.as_slice(),
        "Login changed during encryption. Please retry."
    );
    fs::remove_file(plain)?;
    Ok(())
}
pub(super) struct Working {
    dir: PathBuf,
    temp: Option<TempDir>,
    original: Option<Zeroizing<Vec<u8>>>,
    provider: Provider,
    key: String,
}
impl Working {
    pub(super) fn path(&self) -> &Path {
        self.temp.as_ref().map_or(self.dir.as_path(), |t| t.path())
    }
    /// After a successful read, the worker may keep its working directory
    /// for a minute. Never leave a decrypted login in an idle directory.
    pub(super) fn suspend(&mut self) -> Result<Option<(File, TempDir)>> {
        let Some(tmp) = self.temp.as_ref() else {
            return Ok(None);
        };
        ensure!(
            self.provider == Provider::Codex,
            "Only Codex readers may be reused."
        );
        let guard_path = tmp.path().join(codex::LEASE);
        platform::reject_links(&guard_path)?;
        let guard = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&guard_path)?;
        guard
            .try_lock()
            .map_err(|_| anyhow::anyhow!("Reader is busy."))?;
        let auth = tmp.path().join("auth.json");
        let data = read_bytes(&auth, 2 * 1024 * 1024)?;
        ensure!(
            self.original
                .as_ref()
                .is_some_and(|o| o.as_slice() == data.as_slice()),
            "A renewed login needs a new reader."
        );
        fs::remove_file(&auth)?;
        ensure!(!auth.try_exists()?, "Cannot retire the temporary login.");
        Ok(self.temp.take().map(|directory| (guard, directory)))
    }
    pub(super) fn sync(&self) -> Result<()> {
        if let Some(original) = &self.original {
            let data = read_bytes(&self.path().join(slot(self.provider)), 2 * 1024 * 1024)?;
            if original.as_slice() != data.as_slice() {
                ensure!(
                    identity(self.path(), self.provider)?["key"] == self.key,
                    "Login changed during a protected operation."
                );
                seal_to(&self.dir, &data)?;
            }
        }
        Ok(())
    }
}
impl Store {
    pub(super) fn working(&self, row: &Account, protected: bool) -> Result<Working> {
        self.working_for_read(row, protected, None)
    }
    pub(super) fn working_for_read(
        &self,
        row: &Account,
        protected: bool,
        reader: Option<&mut codex::Reader>,
    ) -> Result<Working> {
        let dir = self.home(row.id);
        platform::reject_links(&dir)?;
        let mut result = Working {
            dir,
            temp: None,
            original: None,
            provider: row.provider,
            key: row.key.clone(),
        };
        let path = result.dir.join(SEALED);
        platform::reject_links(&path)?;
        if protected || path.try_exists()? && !result.dir.join(slot(row.provider)).try_exists()? {
            let bytes = platform::unprotect(&read_bytes(&path, 4 * 1024 * 1024)?)?;
            let staged = reader.and_then(|r| r.scratch(&self.root, &bytes));
            let tmp = if let Some(dir) = staged {
                ensure!(
                    dir.path().parent() == Some(self.root.as_path())
                        && !dir.path().join(slot(row.provider)).try_exists()?,
                    "Unexpected file in temporary profile."
                );
                dir
            } else {
                tempfile::Builder::new()
                    .prefix(".session-")
                    .tempdir_in(&self.root)?
            };
            platform::private_dir(tmp.path())?;
            platform::atomic_write(&tmp.path().join(slot(row.provider)), &bytes)?;
            ensure!(
                identity(tmp.path(), row.provider)?["key"] == row.key,
                "This saved login no longer matches its profile."
            );
            result.temp = Some(tmp);
            result.original = Some(bytes);
        }
        Ok(result)
    }
    pub(super) fn protect_accounts(&self, db: &mut Index) -> Result<()> {
        ensure!(
            cfg!(any(windows, target_os = "macos")),
            "Account encryption requires Windows or macOS."
        );
        if !db.security.encrypted {
            // Stage and verify every entry first. A partial attempt leaves the
            // original authoritative files readable until the index commits.
            for a in &db.accounts {
                let dir = self.home(a.id);
                let current = self.working(a, false)?;
                ensure!(
                    identity(current.path(), a.provider)?["key"] == a.key,
                    "Verify your saved profiles before encryption."
                );
                let bytes = read_bytes(&current.path().join(slot(a.provider)), 2 * 1024 * 1024)?;
                seal_to(&dir, &bytes)?;
            }
            db.security.encrypted = true;
            db.event("System protection enabled for saved logins");
            self.save(db)?;
        }
        for a in &db.accounts {
            let dir = self.home(a.id);
            let plain = dir.join(slot(a.provider));
            platform::reject_links(&plain)?;
            if plain.try_exists()? {
                let check = self.working(a, true)?;
                ensure!(
                    read_bytes(&plain, 2 * 1024 * 1024)?.as_slice()
                        == read_bytes(&check.path().join(slot(a.provider)), 2 * 1024 * 1024)?
                            .as_slice(),
                    "An original changed. Review the saved profile before removing it."
                );
                fs::remove_file(plain).context("System protection is active. Close other programs and retry encryption to remove the old copy.")?;
            }
        }
        Ok(())
    }
    pub(super) fn cleanup_sessions(&self, readers: Option<&codex::Warm>) -> Result<()> {
        // A forced host shutdown may leave a private CLI scratch directory.
        // A transaction lock is required before cleanup to avoid racing a login.
        for (parent, prefixes) in [
            (self.root.clone(), &[".session-", ".restore-"][..]),
            (self.root.join("profiles"), &[".adding-"][..]),
        ] {
            platform::reject_links(&parent)?;
            if !parent.try_exists()? {
                continue;
            }
            for entry in fs::read_dir(&parent)? {
                let entry = entry?;
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if let Some(tail) = prefixes.iter().find_map(|prefix| name.strip_prefix(prefix))
                    && tail.len() == 6
                    && tail.bytes().all(|b| b.is_ascii_alphanumeric())
                    && entry.file_type()?.is_dir()
                {
                    let scratch = entry.path();
                    // A live worker in this process already holds an exclusive
                    // lease. Other managers must still check it on disk.
                    if readers.is_some_and(|r| r.owns(&scratch)) {
                        continue;
                    }
                    platform::reject_links(&scratch)?;
                    ensure!(
                        scratch.parent() == Some(&parent) && !self.active.starts_with(&scratch),
                        "Check the temporary login path."
                    );
                    if name.starts_with(".session-") {
                        let marker = scratch.join(codex::LEASE);
                        platform::reject_links(&marker)?;
                        if marker.try_exists()? {
                            let lease = fs::OpenOptions::new()
                                .read(true)
                                .write(true)
                                .open(&marker)?;
                            match lease.try_lock() {
                                Ok(()) => {}
                                Err(fs::TryLockError::WouldBlock) => {
                                    ensure!(
                                        !scratch.join("auth.json").try_exists()?,
                                        "An idle reader has an unexpected credential. Close the other manager."
                                    );
                                    continue;
                                }
                                Err(fs::TryLockError::Error(e)) => return Err(e.into()),
                            }
                        }
                    }
                    fs::remove_dir_all(&scratch)?;
                }
            }
        }
        Ok(())
    }
}
