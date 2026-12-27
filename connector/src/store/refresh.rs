//! Bounded independent usage readers with one registry writer. Every job owns
//! one profile, working directory and CLI. The writer serializes state changes,
//! while the UI can draw completed quota readings before the last reply arrives.
use super::*;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Instant,
};

const MAX_WORKERS: usize = 5;
#[derive(Default)]
pub(crate) struct Progress {
    pub cancelled: AtomicBool,
    latest: Mutex<Option<Value>>,
    warm: Option<codex::Warm>,
}
impl Progress {
    pub(crate) fn state(&self, store: &Store) -> Result<Value> {
        let current = store.read()?;
        if current.security.locked() {
            self.cancelled.store(true, Ordering::Release);
            return Ok(current.view());
        }
        let cached = self
            .latest
            .lock()
            .map_err(|_| anyhow::anyhow!("Refresh stopped."))?;
        Ok(cached.clone().unwrap_or_else(|| current.view()))
    }
    fn show(&self, db: &Index, done: usize, total: usize, start: Instant) {
        let mut view = db.view();
        view["refreshing"] =
            json!({"done":done,"total":total,"elapsedMs":start.elapsed().as_millis()});
        if let Ok(mut slot) = self.latest.lock() {
            *slot = Some(view);
        }
    }
}

pub(crate) struct Running {
    progress: Arc<Progress>,
    join: Option<thread::JoinHandle<Result<Value>>>,
}
impl Running {
    pub(crate) fn start(
        store: &Store,
        id: Option<Uuid>,
        automatic: bool,
        pool: &codex::Warm,
    ) -> Result<Self> {
        // Claim the writer before publishing the initial count. If another
        // manager is changing profiles, report busy without drawing stale data.
        let begin = Instant::now();
        let lease = store.lock()?;
        let mut db = store.read()?;
        ensure!(!db.security.locked(), "Unlock Account Switch first.");
        ensure!(
            !automatic || db.settings.monitor,
            "Background checks are disabled."
        );
        if let Some(key) = id {
            db.pos(key)?;
        }
        if !automatic {
            db.security.touch();
        }
        let warm = !automatic && !db.security.has_pin() && !db.settings.auto_reset;
        if !warm {
            pool.clear();
        }
        let progress = Arc::new(Progress {
            warm: warm.then(|| pool.clone()),
            ..Progress::default()
        });
        progress.show(
            &db,
            0,
            if id.is_some() { 1 } else { db.accounts.len() },
            Instant::now(),
        );
        let watch = progress.clone();
        let writer = store.clone();
        let join = thread::Builder::new()
            .name("usage-batch".into())
            .spawn(move || {
                let _guard = lease;
                let done = writer.refresh_batch(&mut db, id, true, Some(&watch))?;
                writer.save(&db)?;
                if writer.record(&db, None, None).is_err() {
                    db.event("Local history could not be updated");
                    let _ = writer.save(&db);
                }
                Ok(json!({
                    "finished":done,
                    "elapsedMs":begin.elapsed().as_millis(),
                    "cancelled":watch.cancelled.load(Ordering::Acquire)
                }))
            })?;
        Ok(Self {
            progress,
            join: Some(join),
        })
    }
    pub(crate) fn state(&self, store: &Store) -> Result<Value> {
        self.progress.state(store)
    }
    pub(crate) fn finished(&self) -> bool {
        self.join.as_ref().is_none_or(|j| j.is_finished())
    }
    pub(crate) fn finish(mut self, cancel: bool) -> Result<Value> {
        if cancel {
            self.progress.cancelled.store(true, Ordering::Release);
        }
        self.join
            .take()
            .unwrap()
            .join()
            .map_err(|_| anyhow::anyhow!("Usage worker stopped."))?
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if let Some(j) = self.join.take() {
            self.progress.cancelled.store(true, Ordering::Release);
            let _ = j.join();
        }
    }
}

// Keep the queue size independent of account count. The receiver applies
// replies in completion order, never by assuming provider or request order.
fn parallel<T: Send + Sync, R: Send>(
    jobs: &[T],
    limit: usize,
    cancel: &AtomicBool,
    run: impl Fn(&T) -> R + Sync,
    mut receive: impl FnMut(R),
) {
    let slots = limit.clamp(1, MAX_WORKERS).min(jobs.len());
    if slots <= 1 {
        for job in jobs {
            if cancel.load(Ordering::Acquire) {
                break;
            }
            receive(run(job));
        }
        return;
    }
    let cursor = AtomicUsize::new(0);
    thread::scope(|scope| {
        let (tx, rx) = mpsc::sync_channel(slots);
        let run = &run;
        let cursor = &cursor;
        for _ in 0..slots {
            let replies = tx.clone();
            scope.spawn(move || {
                while !cancel.load(Ordering::Acquire) {
                    let Some(job) = jobs.get(cursor.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    if replies.send(run(job)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        for response in rx {
            receive(response)
        }
    });
}

impl Store {
    fn read_usage(
        &self,
        a: &Account,
        encrypted: bool,
        reset: Option<&AtomicBool>,
        reuse: Option<&codex::Warm>,
    ) -> Result<Value> {
        let home = self.home(a.id);
        let saved = if a.active && a.provider == Provider::Codex {
            None
        } else {
            Some(self.working(a, encrypted)?)
        };
        let dir = saved
            .as_ref()
            .map_or(self.active.as_path(), vault::Working::path);
        let result = (|| match a.provider {
            Provider::Codex => {
                ensure!(
                    codex::identity(dir)?["key"] == a.key,
                    "Different login detected. Register the current account."
                );
                if !a.active && self.active.join("auth.json").try_exists()? {
                    let live = codex::identity(&self.active)?;
                    ensure!(
                        live["key"] != a.key,
                        "Login changed outside Account Switch. Register current."
                    );
                }
                let usage = codex::usage(dir, reset, &home, reuse.filter(|_| a.active))?;
                ensure!(
                    codex::identity(dir)?["key"] == a.key,
                    "Profile changed during refresh."
                );
                Ok(usage)
            }
            Provider::Antigravity => ag::usage(dir, a.active, &a.key),
        })();
        if let Some(profile) = saved {
            profile.sync()?;
        }
        result
    }
    pub(super) fn refresh(
        &self,
        db: &mut Index,
        only: Option<Uuid>,
        allow_reset: bool,
    ) -> Result<()> {
        self.refresh_batch(db, only, allow_reset, None).map(|_| ())
    }
    fn refresh_batch(
        &self,
        db: &mut Index,
        only: Option<Uuid>,
        allow_reset: bool,
        progress: Option<&Progress>,
    ) -> Result<usize> {
        if let Some(id) = only {
            db.pos(id)?;
        }
        let begin = Instant::now();
        let stopped = AtomicBool::new(false);
        let cancel = progress.map_or(&stopped, |p| &p.cancelled);
        let mut jobs: Vec<_> = db
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, a)| only.is_none_or(|id| id == a.id))
            .map(|(index, a)| (index, a.clone()))
            .collect();
        jobs.sort_by_key(|(_, a)| (!a.active, a.provider != Provider::Codex, !a.pinned));
        let auto = allow_reset && db.settings.auto_reset;
        let encrypted = db.security.encrypted;
        let warm = progress
            .and_then(|p| p.warm.as_ref())
            .filter(|_| !db.security.has_pin() && !auto);
        let mut consumed = 0u64;
        let mut done = 0;
        // Only the opt-in redemption step is serialized. Verification never
        // receives a reset permit and all providers can fetch concurrently.
        parallel(
            &jobs,
            MAX_WORKERS,
            cancel,
            |(index, a)| {
                (
                    *index,
                    self.read_usage(a, encrypted, auto.then_some(cancel), warm),
                )
            },
            |(index, result)| {
                let a = &mut db.accounts[index];
                match result {
                    Ok(usage) => {
                        consumed =
                            consumed.saturating_add(usage["consumed"].as_u64().unwrap_or_default());
                        a.usage = Some(usage);
                        a.error = None;
                        a.updated_at = Some(Utc::now().to_rfc3339());
                    }
                    Err(e) => a.error = Some(crate::public_error(&e)),
                }
                done += 1;
                if db.security.locked() {
                    cancel.store(true, Ordering::Release);
                }
                if let Some(p) = progress {
                    p.show(db, done, jobs.len(), begin);
                }
            },
        );
        if consumed > 0 {
            db.event(&format!("Used {consumed} expiring reset(s)"));
        }
        // Billing is independent, opt-in and less frequent. Render all quota
        // readings first. Do not renew a grant while a CLI is using it.
        if allow_reset && db.settings.live_billing && !cancel.load(Ordering::Acquire) {
            let bill: Vec<_> = jobs
                .iter()
                .filter(|(_, a)| a.provider == Provider::Codex)
                .collect();
            parallel(
                &bill,
                3,
                cancel,
                |(index, a)| {
                    let mut account = a.clone();
                    if self
                        .read_subscription(&mut account, encrypted, false)
                        .is_err()
                    {
                        account.subscription_error = Some("unavailable".into());
                    }
                    (*index, account)
                },
                |(index, result)| {
                    let a = &mut db.accounts[index];
                    a.subscription = result.subscription;
                    a.subscription_error = result.subscription_error;
                    a.billing_attempt = result.billing_attempt;
                    if db.security.locked() {
                        cancel.store(true, Ordering::Release);
                    }
                    if let Some(p) = progress {
                        p.show(db, done, jobs.len(), begin);
                    }
                },
            );
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, time::Duration};
    #[test]
    fn active_first_results_stream_while_one_reply_is_slow() {
        let started = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let stop = AtomicBool::new(false);
        let gate = Barrier::new(5);
        let mut result = vec![];
        parallel(
            &(0..8).collect::<Vec<_>>(),
            20,
            &stop,
            |&id| {
                let n = started.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(n, Ordering::SeqCst);
                if id < 5 {
                    gate.wait();
                }
                if id == 4 {
                    thread::sleep(Duration::from_millis(100));
                }
                started.fetch_sub(1, Ordering::SeqCst);
                id
            },
            |r| result.push(r),
        );
        assert_eq!(peak.load(Ordering::SeqCst), 5);
        assert_ne!(result[0], 4);
        result.sort();
        assert_eq!(result, (0..8).collect::<Vec<_>>());
    }
    #[test]
    fn cancel_stops_queued_accounts() {
        let stop = AtomicBool::new(false);
        let mut done = Vec::new();
        parallel(
            &[1, 2, 3, 4, 5],
            1,
            &stop,
            |&n| n,
            |n| {
                done.push(n);
                stop.store(true, Ordering::Release)
            },
        );
        assert_eq!(done, [1]);
    }
}
