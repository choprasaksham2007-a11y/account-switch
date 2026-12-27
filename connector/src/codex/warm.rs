//! Keep at most one official CLI ready for repeat *manual* reads of the
//! active login. There is no data cache here. Every click fetches new limits.
//! Saved-account scratch files and PIN-protected stores are never retained.
use super::{auth::Credential, rpc::Server};
use crate::platform;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime},
};

const IDLE: Duration = Duration::from_secs(60);

#[derive(PartialEq, Eq)]
struct Binding {
    home: PathBuf,
    login: [u8; 32],
    settings: Option<(SystemTime, u64)>,
    cli: PathBuf,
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
        Some(Self {
            home: home.to_owned(),
            login: login.fingerprint(),
            settings,
            cli: platform::codex_cli().ok()?,
        })
    }
}

struct Idle {
    binding: Binding,
    since: Instant,
    wake: mpsc::Sender<bool>,
    join: Option<JoinHandle<Option<Server>>>,
}

impl Idle {
    fn finish(&mut self, reuse: bool) -> Option<Server> {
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
pub(crate) struct Warm(Arc<Mutex<Option<Idle>>>);

impl Warm {
    fn pop(&self) -> Option<Idle> {
        self.0.lock().ok()?.take()
    }

    pub(crate) fn clear(&self) {
        drop(self.pop());
    }

    pub(super) fn take(&self, home: &Path, login: &Credential) -> Option<Server> {
        let mut idle = self.pop()?;
        if idle.since.elapsed() >= IDLE || idle.binding != Binding::new(home, login)? {
            return None;
        }
        idle.finish(true)
            .and_then(|mut server| server.running().then_some(server))
    }

    pub(super) fn keep(&self, home: &Path, login: &Credential, server: Server) {
        self.hold(home, login, server, IDLE);
    }

    fn hold(&self, home: &Path, login: &Credential, server: Server, delay: Duration) {
        let Some(binding) = Binding::new(home, login) else {
            return;
        };
        let (wake, inbox) = mpsc::channel();
        // Closing the last handle joins this thread and shuts down the CLI
        // even when no further UI events or timer ticks arrive.
        let Ok(job) = thread::Builder::new()
            .name("active-quota-idle".into())
            .spawn(move || matches!(inbox.recv_timeout(delay), Ok(true)).then_some(server))
        else {
            return;
        };
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(Idle {
                binding,
                wake,
                since: Instant::now(),
                join: Some(job),
            });
        }
    }

    #[cfg(test)]
    pub(crate) fn running(&self) -> bool {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|s| s.join.as_ref().is_some_and(|j| !j.is_finished()))
    }
}
