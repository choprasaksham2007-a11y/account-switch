//! Short-lived, profile-bound Codex readers. A warm process is not a usage
//! cache. Every click issues a fresh quota request. An encrypted profile
//! relinquishes its temporary login file before its reader can go idle.
use super::{auth::Credential, rpc::Server};
use crate::platform;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime},
};
use tempfile::TempDir;

const IDLE: Duration = Duration::from_secs(60);
pub(crate) const CAPACITY: usize = 5;
pub(crate) const LEASE: &str = ".reader.lock";

// Both files have to refer to the same installation and the same profile.
#[derive(PartialEq, Eq)]
struct Binding {
    home: PathBuf,
    login: [u8; 32],
    settings: Option<(SystemTime, u64)>,
    cli: PathBuf,
    build: (SystemTime, u64),
}

impl Binding {
    fn new(home: &Path, login: &Credential) -> Option<Self> {
        let config = home.join("config.toml");
        let settings = if config.try_exists().ok()? {
            let info = config.metadata().ok()?;
            Some((info.modified().ok()?, info.len()))
        } else {
            None
        };
        let cli = platform::codex_cli().ok()?;
        let meta = cli.metadata().ok()?;
        Some(Self {
            home: home.to_owned(),
            login: login.fingerprint(),
            settings,
            cli,
            build: (meta.modified().ok()?, meta.len()),
        })
    }
}

// Drop the child before releasing the directory lease. No decrypted login
// bytes are held here. The CLI itself still contains its in-memory session.
struct Loaded {
    server: Server,
    binding: Binding,
    scratch: Option<(File, TempDir)>,
}
struct Idle {
    key: PathBuf,
    leased: Option<PathBuf>,
    since: Instant,
    wake: mpsc::Sender<bool>,
    join: Option<JoinHandle<Option<Loaded>>>,
}

impl Idle {
    fn finish(&mut self, reuse: bool) -> Option<Loaded> {
        let job = self.join.take()?;
        let _ = self.wake.send(reuse);
        job.join().ok().flatten()
    }
}
impl Drop for Idle {
    fn drop(&mut self) {
        let _ = self.finish(false);
    }
}

#[derive(Clone, Default)]
pub(crate) struct Warm(Arc<Mutex<Vec<Idle>>>);

/// An exclusively owned checkout. Failed or cancelled operations drop the
/// child instead of returning it to the pool.
pub(crate) struct Reader {
    key: PathBuf,
    pool: Warm,
    loaded: Option<Loaded>,
}

impl Warm {
    pub(crate) fn owns(&self, path: &Path) -> bool {
        self.0.lock().is_ok_and(|v| {
            v.iter().any(|idle| {
                idle.leased.as_deref() == Some(path)
                    && idle.join.as_ref().is_some_and(|j| !j.is_finished())
            })
        })
    }
    pub(crate) fn clear(&self) {
        let mut retired = self
            .0
            .lock()
            .map(|mut v| std::mem::take(&mut *v))
            .unwrap_or_default();
        // Wake them together before joining any one slow CLI.
        for idle in &retired {
            let _ = idle.wake.send(false);
        }
        retired.clear();
    }
    pub(crate) fn only_active(&self, key: &Path) {
        let retired = if let Ok(mut slots) = self.0.lock() {
            let mut all = std::mem::take(&mut *slots);
            if let Some(i) = all.iter().position(|r| r.key == key) {
                slots.push(all.swap_remove(i));
            }
            all
        } else {
            Vec::new()
        };
        for idle in &retired {
            let _ = idle.wake.send(false);
        }
    }
    pub(crate) fn checkout(&self, key: &Path) -> Reader {
        let slot = self.0.lock().ok().and_then(|mut slots| {
            let pos = slots.iter().position(|i| i.key == key)?;
            Some(slots.remove(pos))
        });
        let loaded = slot
            .and_then(|mut i| i.finish(i.since.elapsed() < IDLE))
            .and_then(|mut l| l.server.running().then_some(l));
        Reader {
            key: key.to_path_buf(),
            pool: self.clone(),
            loaded,
        }
    }
    fn save(&self, key: PathBuf, loaded: Loaded, delay: Duration) {
        let leased = loaded
            .scratch
            .as_ref()
            .map(|(_, dir)| dir.path().to_path_buf());
        let (wake, inbox) = mpsc::channel();
        let Ok(job) = thread::Builder::new()
            .name("quota-idle".into())
            .spawn(move || matches!(inbox.recv_timeout(delay), Ok(true)).then_some(loaded))
        else {
            return;
        };
        let slot = Idle {
            key,
            leased,
            since: Instant::now(),
            wake,
            join: Some(job),
        };
        let mut evicted = None;
        if let Ok(mut slots) = self.0.lock() {
            if let Some(i) = slots.iter().position(|r| r.key == slot.key) {
                evicted = Some(slots.remove(i));
            } else if slots.len() >= CAPACITY {
                evicted = Some(slots.remove(0));
            }
            slots.push(slot);
        }
        drop(evicted);
    }

    #[cfg(test)]
    pub(crate) fn shorten_for_test(&self, delay: Duration) {
        let old = std::mem::take(&mut *self.0.lock().unwrap());
        for mut idle in old {
            if let Some(live) = idle.finish(true) {
                self.save(idle.key.clone(), live, delay);
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|s| s.join.as_ref().is_some_and(|j| !j.is_finished()))
            .count()
    }
    #[cfg(test)]
    pub(crate) fn running(&self) -> bool {
        self.count() > 0
    }
}

impl Reader {
    /// Called only by the store writer. Reuse the private directory, never its
    /// old credential. Refuse a replaced directory or an unexpected new file.
    pub(crate) fn scratch(&mut self, root: &Path, login: &[u8]) -> Option<TempDir> {
        let loaded = self.loaded.as_mut()?;
        let (_, dir) = loaded.scratch.as_ref()?;
        let p = dir.path();
        // Stop an old reader before writing a rotated login into any home.
        let fingerprint: [u8; 32] = Sha256::digest(login).into();
        if loaded.binding.login != fingerprint
            || p.parent() != Some(root)
            || p != loaded.binding.home
            || platform::reject_links(p).is_err()
            || !p.is_dir()
            || ["auth.json", "config.toml"].iter().any(|file| {
                !matches!(
                fs::symlink_metadata(p.join(file)),Err(e) if e.kind()==std::io::ErrorKind::NotFound)
            })
        {
            self.loaded = None;
            return None;
        }
        let (_, dir) = loaded.scratch.take()?;
        Some(dir)
    }
    pub(super) fn take(&mut self, home: &Path, login: &Credential) -> Option<Server> {
        let loaded = self.loaded.take()?;
        if loaded.scratch.is_some() || loaded.binding != Binding::new(home, login)? {
            return None;
        }
        Some(loaded.server)
    }
    pub(super) fn keep(&mut self, home: &Path, login: &Credential, server: Server) {
        if let Some(binding) = Binding::new(home, login) {
            self.loaded = Some(Loaded {
                server,
                binding,
                scratch: None,
            });
        }
    }
    pub(crate) fn ready(&self) -> bool {
        self.loaded.is_some()
    }
    pub(crate) fn park(mut self, scratch: Option<(File, TempDir)>) {
        if let Some(mut loaded) = self.loaded.take() {
            loaded.scratch = scratch;
            self.pool.save(self.key, loaded, IDLE);
        }
    }
}
