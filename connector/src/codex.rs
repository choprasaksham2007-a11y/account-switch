//! File-backed ChatGPT sign-ins managed by the local Codex CLI.
//!
//! Callers serialize mutating commands and validate profile keys against their
//! registry. No request from Chrome supplies a path, a token, or an RPC method.

mod auth;
pub(crate) mod billing;
mod direct;
mod rpc;
mod usage;
mod warm;
pub(crate) use warm::{CAPACITY, LEASE, Reader, Warm};

use crate::platform;
use anyhow::{Context, Result, ensure};
use auth::{Credential, auth_lock, check_binding};
use serde_json::Value;
use std::{path::Path, sync::atomic::AtomicBool};

pub(crate) use direct::{manual_usage, standard_usage_route};
pub use usage::usage;

pub fn identity(home: &Path) -> Result<Value> {
    Ok(Credential::read(home)?.public())
}

/// Explicitly register the current login. An existing saved login for another
/// user (including a team member in the same workspace) cannot be overwritten.
pub fn register(active: &Path, dest: &Path) -> Result<Value> {
    ensure!(active != dest, "A profile requires its own folder.");
    let _active_lock = auth_lock(active)?;
    let live = Credential::read(active)?;
    platform::private_dir(dest)?;
    let _dest_lock = auth_lock(dest)?;
    if let Some(saved) = Credential::optional(dest)? {
        live.check_snapshot(&saved)?;
    }
    live.install(dest)?;
    live.verify(dest)?;
    Ok(live.public())
}

pub fn login(dest: &Path, cancel: &AtomicBool) -> Result<Value> {
    platform::private_dir(dest)?;
    ensure!(
        Credential::optional(dest)?.is_none(),
        "Sign in using a new profile folder."
    );
    rpc::login(dest, cancel)?;
    identity(dest)
}

/// Any work that can fail due to an invalid saved profile is performed before
/// asking Desktop to close. Reopen only if we actually closed a running client.
pub fn switch_with_commit(
    active: &Path,
    previous: Option<&Path>,
    target: &Path,
    force: bool,
    commit: impl FnOnce() -> Result<()>,
) -> Result<Value> {
    switch_inner(
        active,
        previous,
        target,
        || platform::close_desktop(force),
        platform::reopen_desktop,
        commit,
    )
}

fn switch_inner(
    active: &Path,
    previous: Option<&Path>,
    target: &Path,
    close: impl FnOnce() -> Result<bool>,
    reopen: impl FnOnce() -> Result<()>,
    commit: impl FnOnce() -> Result<()>,
) -> Result<Value> {
    ensure!(
        active != target && previous != Some(target) && previous != Some(active),
        "Each login must have a distinct profile folder."
    );
    let next = Credential::read(target)?;
    let (original, _) = check_binding(active, previous)?;
    ensure!(
        original.as_ref().is_none_or(|login| login.key != next.key),
        "This account is already active."
    );
    next.allowed_for(active)?;
    // A first activation may precede the user's first launch of Desktop.
    // Never tighten the ACL of an existing Codex home.
    if !active.try_exists()? {
        platform::private_dir(active)?;
    }
    let was_running = close()?;
    let installed = (|| -> Result<Value> {
        // Use the CLI's own lock only for the local commit. Never hold it over
        // a browser login, a network request, Desktop shutdown, or a relaunch.
        let _active_lock = auth_lock(active)?;
        let _target_lock = auth_lock(target)?;
        let _previous_lock = previous.map(auth_lock).transpose()?;
        let (current, changed) = check_binding(active, previous)?;
        ensure!(
            current.as_ref().map(|login| &login.key) == original.as_ref().map(|login| &login.key),
            "The current account changed during shutdown. Check your profiles again."
        );
        next.verify(target)?;
        next.allowed_for(active)?;
        if changed && let (Some(home), Some(live)) = (previous, current.as_ref()) {
            live.install(home)?;
            live.verify(home)?;
        }
        // An atomic writer can return an error after a successful rename
        // (for example, while checking permissions). Inspect the file before
        // deciding whether recovery is needed.
        let attempt = next
            .install(active)
            .and_then(|_| next.verify(active))
            .and_then(|_| commit());
        if let Err(failure) = attempt {
            auth::restore(active, current.as_ref(), &next).context(
                "Could not verify recovery. Check the current Codex sign-in before trying again.",
            )?;
            return Err(failure.context("Switch failed. The original sign-in was preserved."));
        }
        Ok(next.public())
    })();
    let reopen_failed = was_running && reopen().is_err();
    match installed {
        Ok(mut info) => {
            if reopen_failed {
                info["warning"] =
                    "The selected account is active. Open Codex Desktop manually.".into();
            }
            Ok(info)
        }
        Err(e) if reopen_failed => {
            Err(e.context("Switch failed and Desktop could not reopen. Check your sign-in."))
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::{fixture, tempdir};
