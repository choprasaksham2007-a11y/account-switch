#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! The Chrome host speaks framed stdio. The desktop build renders bundled files
//! in WebView2 and dispatches typed requests in process, with no HTTP server.
mod antigravity;
mod codex;
mod companion;
#[cfg(all(windows, feature = "desktop"))]
mod desktop;
#[cfg(all(target_os = "macos", feature = "desktop"))]
mod macos;
mod online;
mod platform;
mod store;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    io::{self, Read, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Instant,
};
use store::{Request, Store};
const HOST: &str = "com.accountswitch.connector";
const PRIVATE_ID: &str = "jkdfnpbkfdcmohlndmmjalfaoablnfbn";
const EXTENSION: &str = match option_env!("ACCOUNT_SWITCH_EXTENSION_ID") {
    Some(id) => id,
    None => PRIVATE_ID,
};

fn public_error(error: &anyhow::Error) -> String {
    // Deliberately omit the underlying source, paths or any provider stderr.
    let first = error.to_string();
    if first.contains(['\\', '/', '@', '{', '}'])
        || first.chars().any(char::is_control)
        || first.len() > 240
    {
        return "Account Switcher could not complete that operation. Check your local installation."
            .into();
    }
    first
}
fn read_frame(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut header = [0u8; 4];
    if input.read(&mut header[..1])? == 0 {
        return Ok(None);
    }
    input.read_exact(&mut header[1..])?;
    let len = u32::from_ne_bytes(header) as usize;
    if !(2..=680_000).contains(&len) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid request size",
        ));
    }
    let mut bytes = vec![0; len];
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}
fn write_frame(output: &mut impl Write, msg: &Value) -> io::Result<()> {
    let mut b = serde_json::to_vec(msg)?;
    if b.len() > 1_000_000 {
        b = br#"{"ok":false,"error":"Too many results."}"#.to_vec();
    }
    output.write_all(&(b.len() as u32).to_ne_bytes())?;
    output.write_all(&b)?;
    output.flush()
}
struct Login {
    cancel: Arc<AtomicBool>,
    join: JoinHandle<Result<Value>>,
}
struct Host {
    db: Store,
    login: Option<Login>,
    refresh: Option<store::refresh::Running>,
    warm: codex::Warm,
}
impl Host {
    fn request(&mut self, req: Request) -> Result<Value> {
        let req = if let Request::Waitrefresh { seen } = req {
            if let Some(task) = self.refresh.as_ref() {
                task.wait_for_change(seen)?;
            }
            Request::Status {}
        } else {
            req
        };
        if let Some(task) = self.refresh.take() {
            if task.finished() {
                let stats = task.finish(false)?;
                if matches!(req, Request::Status {}) {
                    // A second manager could have switched or locked the store
                    // since completion. Never replay an old unlocked snapshot.
                    let mut fresh = self.db.state()?;
                    if fresh["locked"] == true || fresh["security"]["pin"] == true {
                        self.warm.clear();
                    }
                    if fresh["locked"] != true {
                        fresh["refreshStats"] = stats;
                    }
                    return Ok(fresh);
                }
                // A newly requested refresh must not return the last batch's result.
            } else if matches!(req, Request::Status {} | Request::Startrefresh { .. }) {
                let state = task.state(&self.db);
                self.refresh = Some(task);
                return state;
            } else if matches!(req, Request::Asset { .. } | Request::History {}) {
                self.refresh = Some(task);
                return self.db.run(req);
            } else {
                task.finish(true)?;
            }
        }
        if !matches!(
            req,
            Request::Status {}
                | Request::Asset { .. }
                | Request::History {}
                | Request::Startrefresh { .. }
        ) {
            self.warm.clear();
        }
        let mut info = None;
        if self.login.as_ref().is_some_and(|x| x.join.is_finished()) {
            let task = self.login.take().unwrap();
            let r = task
                .join
                .join()
                .map_err(|_| anyhow::anyhow!("Sign-in process stopped."))?;
            info = Some(r);
        }
        if let Some(ref task) = self.login {
            match req {
                Request::Cancel {} => task.cancel.store(true, Ordering::Release),
                Request::Status {} => {}
                _ => anyhow::bail!("Finish or cancel sign-in first."),
            }
        } else if let Request::Startrefresh { id, automatic } = req {
            let task = store::refresh::Running::start(&self.db, id, automatic, &self.warm)?;
            let state = task.state(&self.db)?;
            self.refresh = Some(task);
            return Ok(state);
        } else if let Request::Login { provider } = req {
            let db = self.db.clone();
            let cancel = Arc::new(AtomicBool::new(false));
            let flag = cancel.clone();
            self.login = Some(Login {
                cancel,
                join: thread::spawn(move || db.enroll(provider, false, &flag)),
            });
        } else if !matches!(req, Request::Status {} | Request::Cancel {}) {
            return self.db.run(req);
        }
        let mut state = self.db.state()?;
        if state["locked"] == true || state["security"]["pin"] == true {
            self.warm.clear();
        }
        if self.login.is_some() {
            state["busy"] = "login".into();
        } else if let Some(result) = info {
            match result {
                Ok(_) => state["message"] = "Sign-in complete. Refresh to check usage.".into(),
                Err(e) => state["error"] = public_error(&e).into(),
            }
        }
        Ok(state)
    }
    fn serve(&mut self, mut input: impl Read, mut output: impl Write) -> Result<()> {
        while let Some(bytes) = read_frame(&mut input)? {
            let bytes = zeroize::Zeroizing::new(bytes);
            let result = serde_json::from_slice::<Request>(&bytes)
                .map_err(|_| {
                    anyhow::anyhow!(
                        "Invalid request. Update Account Switcher and the connector together."
                    )
                })
                .and_then(|r| self.request(r));
            let reply = match result {
                Ok(state) => json!({"ok":true,"state":state}),
                Err(e) => json!({"ok":false,"error":public_error(&e)}),
            };
            write_frame(&mut output, &reply)?;
        }
        Ok(())
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        crate::companion::stop();
        if let Some(task) = self.login.take() {
            task.cancel.store(true, Ordering::Release);
            let _ = task.join.join();
        }
    }
}
fn allowed(args: &[String]) -> bool {
    args.first() == Some(&format!("chrome-extension://{EXTENSION}/"))
        && (args.len() == 1
            || (args.len() == 2
                && args[1]
                    .strip_prefix("--parent-window=")
                    .is_some_and(|v| v.parse::<u64>().is_ok())))
}
fn execute(args: &[String]) -> Result<()> {
    #[cfg(all(target_os = "macos", feature = "desktop"))]
    if args != ["--check"] {
        ensure!(
            args == ["--desktop-worker"] || args == ["--empty-worker"],
            "Launch the Mac application."
        );
        return macos::run(args == ["--empty-worker"]);
    }
    #[cfg(all(windows, feature = "desktop"))]
    if args.is_empty() || args.len() == 1 && args[0] != "--check" {
        return desktop::run(args);
    }
    if allowed(args) && !cfg!(feature = "desktop") {
        let mut host = Host {
            db: Store::local()?,
            login: None,
            refresh: None,
            warm: Default::default(),
        };
        return host.serve(io::stdin().lock(), io::stdout());
    }
    match args.first().map(String::as_str) {
        #[cfg(windows)]
        Some("--preview-wallpaper") if args.len() == 1 => companion::preview(false)?,
        #[cfg(windows)]
        Some("--check-wallpaper") if args.len() == 1 => companion::preview(true)?,
        Some("--check") if args.len() == 1 => {
            let mut times = Vec::new();
            let mut found = false;
            for _ in 0..7 {
                let start = Instant::now();
                found = platform::benchmark_discovery()?;
                times.push(start.elapsed().as_micros());
            }
            let cold = times[0];
            times.sort_unstable();
            println!(
                "{}",
                json!({"edition":if cfg!(feature="desktop"){"desktop"}else{"connector"},"version":store::VERSION,"host":HOST,"extension":EXTENSION,"desktop":found,"cli":platform::codex_cli().is_ok(),"discoveryColdUs":cold,"discoveryMedianUs":times[3]})
            );
        }
        Some("--uninstall") if args.len() == 1 => {
            if platform::confirm(
                "Remove Account Switcher connector?",
                "Remove the Chrome connection. Saved profiles and Codex itself will be kept.",
            ) {
                platform::uninstall()?;
                platform::show_message(
                    "Codex and Antigravity Account Switcher",
                    "Connector unregistered. Saved profiles are still in the same local data folder.",
                );
            }
        }
        None => {
            ensure!(
                EXTENSION.len() == 32 && EXTENSION.bytes().all(|b| (b'a'..=b'p').contains(&b)),
                "Invalid browser configuration."
            );
            if platform::confirm(
                "Connect Account Switcher?",
                &format!(
                    "Install the local connector for this user? Only the Codex and Antigravity Account Switcher extension ({EXTENSION}) will be allowed to connect.\n\nThis lets you register local profiles and restart Codex when you confirm a switch. Installing does not read your logins or change your active account."
                ),
            ) {
                platform::install(EXTENSION)?;
                platform::show_message(
                    "Codex and Antigravity Account Switcher",
                    "Connector installed. Open the extension in Chrome to register your current account.",
                );
            }
        }
        _ => anyhow::bail!("Unknown caller."),
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = execute(&args) {
        if args.is_empty()
            || args
                .first()
                .is_some_and(|s| matches!(s.as_str(), "--uninstall" | "--preview-wallpaper"))
        {
            platform::show_message(
                if cfg!(feature = "desktop") {
                    "Account Switcher Desktop"
                } else {
                    "Account Switcher setup"
                },
                &public_error(&e),
            );
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_limits_and_invalid_inputs() {
        let mut b = vec![];
        write_frame(&mut b, &json!({"op":"status"})).unwrap();
        assert_eq!(
            read_frame(&mut b.as_slice()).unwrap().unwrap(),
            br#"{"op":"status"}"#
        );
        assert!(read_frame(&mut [2, 0, 0, 0, 8].as_slice()).is_err());
        assert!(read_frame(&mut (680001u32.to_ne_bytes()).as_slice()).is_err());
        assert!(read_frame(&mut [].as_slice()).unwrap().is_none());
    }
    #[test]
    fn reject_unknown_clients() {
        assert!(allowed(&[
            format!("chrome-extension://{EXTENSION}/"),
            "--parent-window=0".into()
        ]));
        for s in [
            "chrome-extension://unknown/",
            "https://example.test/",
            "chrome-extension://*/",
        ] {
            assert!(!allowed(&[s.into()]));
        }
        assert!(!allowed(&[
            format!("chrome-extension://{EXTENSION}/"),
            "--install".into()
        ]));
    }
    #[test]
    fn host_is_bounded_and_does_not_leak() {
        let temp = codex::tempdir().unwrap();
        let mut h = Host {
            db: Store {
                root: temp.path().join("data"),
                active: temp.path().join("dummy"),
            },
            login: None,
            refresh: None,
            warm: Default::default(),
        };
        let mut b = vec![];
        let mut out = vec![];
        for request in [
            json!({"op":"status"}),
            json!({"op":"read","path":"do-not-echo"}),
            json!({"op":"login","provider":"other"}),
        ] {
            write_frame(&mut b, &request).unwrap();
        }
        h.serve(&b[..], &mut out).unwrap();
        let mut input = out.as_slice();
        for ok in [true, false, false] {
            let data = read_frame(&mut input).unwrap().unwrap();
            let v: Value = serde_json::from_slice(&data).unwrap();
            assert_eq!(v["ok"], ok);
            assert!(!v.to_string().contains("do-not-echo"));
        }
    }
}
