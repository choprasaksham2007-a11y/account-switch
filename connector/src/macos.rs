//! Private, framed pipes between the bundled AppKit parent and this Rust worker.
//! No socket or HTTP service, and no provider credentials in the Swift process.
use super::*;
use std::{os::unix::ffi::OsStrExt, path::Path};

fn verify_parent() -> Result<()> {
    unsafe extern "C" {
        fn getppid() -> i32;
        fn proc_pidpath(pid: i32, buffer: *mut std::ffi::c_void, buffersize: u32) -> i32;
    }
    let mut bytes = [0u8; 4096];
    let len = unsafe { proc_pidpath(getppid(), bytes.as_mut_ptr().cast(), bytes.len() as u32) };
    ensure!(
        len > 0 && (len as usize) < bytes.len(),
        "Cannot verify the Mac desktop parent."
    );
    let raw = &bytes[..len as usize];
    let path = Path::new(std::ffi::OsStr::from_bytes(
        raw.strip_suffix(&[0]).unwrap_or(raw),
    ));
    let me = std::env::current_exe()?.canonicalize()?;
    let app = me.with_file_name("Codex and Antigravity Account Switcher");
    ensure!(
        path.canonicalize()? == app
            && app.ends_with("Contents/MacOS/Codex and Antigravity Account Switcher"),
        "Open Codex and Antigravity Account Switcher from its Mac application bundle."
    );
    Ok(())
}

pub(super) fn run(check: bool) -> Result<()> {
    verify_parent()?;
    let temp = if check {
        Some(tempfile::tempdir()?)
    } else {
        None
    };
    let db = if let Some(dir) = &temp {
        let base = dir.path().canonicalize()?;
        Store {
            root: base.join("empty"),
            active: base.join("no-account"),
        }
    } else {
        Store::local()?
    };
    let mut host = Host {
        db,
        login: None,
        refresh: None,
        warm: Default::default(),
    };
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    while let Some(buffer) = read_frame(&mut input)? {
        let buffer = zeroize::Zeroizing::new(buffer);
        let reply = serde_json::from_slice::<Request>(&buffer)
            .map_err(|_| anyhow::anyhow!("Invalid desktop request."))
            .and_then(|req| {
                ensure!(
                    !check || matches!(req, Request::Status {}),
                    "Check mode is read-only."
                );
                ensure!(
                    !matches!(req, Request::Repair { .. } | Request::Companion { .. }),
                    "Unavailable in the Mac app."
                );
                host.request(req)
            });
        let result = match reply {
            Ok(state) => json!({"ok":true,"state":state}),
            Err(e) => json!({"ok":false,"error":public_error(&e)}),
        };
        write_frame(&mut out, &result)?;
    }
    Ok(())
}
