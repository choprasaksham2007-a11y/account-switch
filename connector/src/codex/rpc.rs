//! Bounded private pipes to a dedicated official Codex process. These pipes
//! speak JSON Lines, distinct from Chrome's length-prefixed message protocol.
use crate::platform;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::{
    env,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

const RPC_DEADLINE: Duration = Duration::from_secs(24);
const MAX_LINE: u64 = 2 * 1024 * 1024;
const LOGIN_DEADLINE: Duration = Duration::from_secs(600);

fn child_command(home: &Path) -> Result<Command> {
    let mut cmd = Command::new(platform::codex_cli()?);
    // No access keys, session overrides, client endpoints or NODE_OPTIONS
    // inherited from a shell that launched the browser.
    for (name, _) in env::vars_os() {
        let k = name.to_string_lossy().to_ascii_uppercase();
        if k.starts_with("CODEX_")
            || k.starts_with("OPENAI_")
            || k.starts_with("CHATGPT_")
            || k.starts_with("AZURE_OPENAI")
            || k.starts_with("SSH_")
            || matches!(
                k.as_str(),
                "NODE_OPTIONS" | "BROWSER" | "RUST_LOG" | "RUST_BACKTRACE"
            )
        {
            cmd.env_remove(name);
        }
    }
    cmd.env("CODEX_HOME", home)
        .current_dir(home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for override_ in [
        r#"cli_auth_credentials_store="file""#,
        "features.plugins=false",
        "features.remote_plugin=false",
        "features.apps=false",
        "features.shell_snapshot=false",
        "analytics.enabled=false",
        "check_for_update_on_startup=false",
    ] {
        cmd.arg("-c").arg(override_);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    Ok(cmd)
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

pub(super) fn login(home: &Path, cancel: &AtomicBool) -> Result<()> {
    ensure!(!cancel.load(Ordering::Acquire), "Sign-in cancelled.");
    let mut child = Process(
        child_command(home)?
            .arg("login")
            .spawn()
            .context("Could not start Codex browser sign-in.")?,
    );
    let deadline = Instant::now() + LOGIN_DEADLINE;
    loop {
        ensure!(!cancel.load(Ordering::Acquire), "Sign-in cancelled.");
        ensure!(
            Instant::now() < deadline,
            "Sign-in timed out. Add the account again."
        );
        if let Some(status) = child.0.try_wait()? {
            ensure!(
                status.success(),
                "Sign-in did not complete. Finish sign-in in the browser, then retry."
            );
            return Ok(());
        }
        thread::sleep(Duration::from_millis(120));
    }
}

fn pump(input: impl Read, send: SyncSender<Value>) {
    let mut stream = BufReader::new(input);
    let mut line = Vec::new();
    loop {
        line.clear();
        let Ok(n) = stream
            .by_ref()
            .take(MAX_LINE + 1)
            .read_until(b'\n', &mut line)
        else {
            return;
        };
        if n == 0 || n as u64 > MAX_LINE {
            return;
        }
        let Ok(frame) = serde_json::from_slice::<Value>(&line) else {
            return;
        };
        // Ignore notifications. No server-initiated actions are approved.
        if frame.get("method").is_none() && frame["id"].is_u64() && send.send(frame).is_err() {
            return;
        }
    }
}

fn receive(input: &Receiver<Value>, deadline: Instant) -> Result<Value> {
    input
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|err| match err {
            mpsc::RecvTimeoutError::Timeout => {
                anyhow!("Codex timed out. Check your connection and retry.")
            }
            mpsc::RecvTimeoutError::Disconnected => {
                anyhow!("Codex ended the request. Check your CLI version and sign-in.")
            }
        })
}

fn decode(mut reply: Value, id: u64) -> Result<Value> {
    ensure!(
        reply["id"].as_u64() == Some(id),
        "Unexpected reply from Codex."
    );
    // Error payloads can echo URLs, profile paths, credentials or requests.
    // Never pass raw CLI text through native messaging.
    if !reply["error"].is_null() {
        match reply["error"]["code"].as_i64() {
            Some(-32601) => bail!("Update Codex to use this feature."),
            Some(401 | 403) => bail!("This Codex account needs a new sign-in."),
            _ => bail!("Codex could not complete the request. Try again or sign in again."),
        }
    }
    ensure!(reply["result"].is_object(), "Unrecognized Codex reply.");
    Ok(reply["result"].take())
}

fn response(input: &Receiver<Value>, id: u64, deadline: Instant) -> Result<Value> {
    decode(receive(input, deadline)?, id)
}

// Only two read-only requests can be outstanding. Accept either completion
// order, require both distinct IDs and share a single timeout across the pair.
fn poll_replies(
    input: &Receiver<Value>,
    account: u64,
    limits: u64,
    deadline: Instant,
) -> Result<(Value, Value)> {
    let first = receive(input, deadline)?;
    if first["id"].as_u64() == Some(limits) {
        let data = decode(first, limits)?;
        Ok((response(input, account, deadline)?, data))
    } else {
        Ok((decode(first, account)?, response(input, limits, deadline)?))
    }
}

// Use the first CLI series verified with both concurrent reads and the
// summary flag. Unrecognized and earlier builds keep the old wire format.
fn supports_polling(agent: &str) -> bool {
    agent
        .strip_prefix("account_switch/0.")
        .and_then(|v| v.split_once('.'))
        .is_some_and(|(minor, rest)| {
            minor.parse::<u32>().is_ok_and(|v| v >= 180)
                && rest.starts_with(|c: char| c.is_ascii_digit())
        })
}

fn summary_params() -> Value {
    json!({"excludeResetCreditDetails":true})
}

pub(super) struct Server {
    process: Process,
    input: Option<ChildStdin>,
    output: Receiver<Value>,
    next_id: u64,
    pub(super) summary_reads: bool,
}

impl Server {
    pub(super) fn new(home: &Path) -> Result<Self> {
        let mut child = Process(
            child_command(home)?
                .arg("app-server")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .context("Cannot launch the Codex CLI.")?,
        );
        let input = child.0.stdin.take().context("Missing Codex input pipe.")?;
        let output = child
            .0
            .stdout
            .take()
            .context("Missing Codex output pipe.")?;
        let (tx, rx) = mpsc::sync_channel(4);
        thread::Builder::new()
            .name("codex-quota".into())
            .spawn(move || pump(output, tx))?;
        let mut server = Self {
            process: child,
            input: Some(input),
            output: rx,
            next_id: 1,
            summary_reads: false,
        };
        let info=server.request("initialize",json!({
            "clientInfo":{"name":"account_switch","title":"Codex and Antigravity Account Switcher","version":env!("CARGO_PKG_VERSION")},
            "capabilities":{"experimentalApi":false}
        }))?;
        if let Some(actual) = info["codexHome"].as_str() {
            ensure!(
                Path::new(actual).canonicalize()? == home.canonicalize()?,
                "Codex selected an unexpected profile folder."
            );
            server.summary_reads = info["userAgent"].as_str().is_some_and(supports_polling);
        }
        server.write(json!({"method":"initialized","params":{}}))?;
        Ok(server)
    }

    fn write(&mut self, frame: Value) -> Result<()> {
        let stream = self
            .input
            .as_mut()
            .context("Codex is no longer connected.")?;
        let mut bytes = serde_json::to_vec(&frame)?;
        bytes.push(b'\n');
        stream
            .write_all(&bytes)
            .and_then(|_| stream.flush())
            .context("Codex disconnected.")?;
        Ok(())
    }

    fn send(&mut self, method: &'static str, params: Value) -> Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        self.write(json!({"id":id,"method":method,"params":params}))?;
        Ok(id)
    }

    fn request(&mut self, method: &'static str, params: Value) -> Result<Value> {
        let id = self.send(method, params)?;
        response(&self.output, id, Instant::now() + RPC_DEADLINE)
    }

    pub(super) fn poll(&mut self) -> Result<(Value, Value)> {
        ensure!(
            self.summary_reads,
            "Codex requires separate usage requests."
        );
        let deadline = Instant::now() + RPC_DEADLINE;
        let account = self.send("account/read", json!({"refreshToken":false}))?;
        let limits = self.send("account/rateLimits/read", summary_params())?;
        poll_replies(&self.output, account, limits, deadline)
    }

    pub(super) fn running(&mut self) -> bool {
        matches!(self.process.0.try_wait(), Ok(None))
    }

    pub(super) fn account(&mut self) -> Result<Value> {
        self.request("account/read", json!({"refreshToken":false}))
    }

    pub(super) fn renew_inactive(&mut self) -> Result<Value> {
        self.request("account/read", json!({"refreshToken":true}))
    }

    pub(super) fn limits(&mut self, details: bool) -> Result<Value> {
        let params = if !details && self.summary_reads {
            summary_params()
        } else {
            json!({})
        };
        self.request("account/rateLimits/read", params)
    }

    pub(super) fn consume(&mut self, credit: &str, key: &str) -> Result<String> {
        let result = self.request(
            "account/rateLimitResetCredit/consume",
            json!({
                "creditId":credit,"idempotencyKey":key
            }),
        )?;
        match result["outcome"].as_str() {
            Some(outcome @ ("reset" | "nothingToReset" | "noCredit" | "alreadyRedeemed")) => {
                Ok(outcome.into())
            }
            _ => bail!("Unknown reset result. Refresh usage to verify."),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.input.take());
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            // The owned child handle stays alive until this call returns.
            unsafe {
                windows_sys::Win32::System::Threading::WaitForSingleObject(
                    self.process.0.as_raw_handle(),
                    750,
                );
            }
        }
        #[cfg(not(windows))]
        {
            let deadline = Instant::now() + Duration::from_millis(750);
            let mut backoff = 1;
            while Instant::now() < deadline && matches!(self.process.0.try_wait(), Ok(None)) {
                thread::sleep(Duration::from_millis(backoff));
                backoff = (backoff * 2).min(15);
            }
        }
        // Process::drop handles a hung server. This is only the short-lived
        // process started here; it has no link to a Desktop task.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summary_read_support_is_conservative() {
        for agent in [
            "account_switch/0.180.0-alpha.5.1 (Windows 10.0.0; x86_64)",
            "account_switch/0.181.1",
        ] {
            assert!(supports_polling(agent));
        }
        for agent in [
            "",
            "other/0.180.0",
            "account_switch/0.179.9",
            "account_switch/0.180.",
            "account_switch/0.invalid.0",
            "account_switch/0.180.beta",
            "account_switch/1.0.0",
        ] {
            assert!(!supports_polling(agent));
        }
    }

    #[test]
    fn paired_reads_accept_both_orders_and_ignore_notifications() {
        for (a, b) in [(4, 5), (5, 4)] {
            let (tx, rx) = mpsc::sync_channel(2);
            let bytes = format!(
                "{{\"id\":{a},\"result\":{{\"from\":{a}}}}}\n{{\"method\":\"status\"}}\n{{\"id\":{b},\"result\":{{\"from\":{b}}}}}\n"
            );
            pump(bytes.as_bytes(), tx);
            let (account, limits) = poll_replies(&rx, 4, 5, Instant::now() + RPC_DEADLINE).unwrap();
            assert_eq!(account["from"], 4);
            assert_eq!(limits["from"], 5);
        }
    }

    #[test]
    fn paired_reads_reject_duplicate_foreign_and_incomplete_replies() {
        for ids in [
            vec![4, 4],
            vec![5, 5],
            vec![7, 4],
            vec![5, 6],
            vec![4],
            vec![5],
        ] {
            let (tx, rx) = mpsc::sync_channel(2);
            for id in ids {
                tx.send(json!({"id":id, "result":{}})).unwrap();
            }
            assert!(poll_replies(&rx, 4, 5, Instant::now()).is_err());
        }
    }

    #[test]
    fn neither_response_can_expose_error_payloads_or_partial_results() {
        for id in [4, 5] {
            for first in [true, false] {
                let (tx, rx) = mpsc::sync_channel(2);
                let error = json!({"id":id,"error":{"code":401,"message":"PRIVATE"}});
                let good = json!({"id":9-id, "result":{"private":"PRIVATE"}});
                for frame in if first { [error, good] } else { [good, error] } {
                    tx.send(frame).unwrap();
                }
                let msg = poll_replies(&rx, 4, 5, Instant::now() + RPC_DEADLINE)
                    .unwrap_err()
                    .to_string();
                assert!(msg.contains("sign-in"));
                assert!(!msg.contains("PRIVATE"));
            }
        }
    }

    #[test]
    #[ignore = "requires a local Codex installation and an empty temporary home"]
    fn installed_cli_empty_home() -> Result<()> {
        let home = crate::codex::tempdir()?;
        let dir = home.path();
        assert!(!dir.join("auth.json").exists());
        let start = Instant::now();
        let mut server = Server::new(dir)?;
        let initialized = start.elapsed();
        let reply = server.account()?;
        let first = start.elapsed();
        ensure!(
            reply.get("account").is_some_and(Value::is_null),
            "The isolated test expected an empty account."
        );
        for _ in 0..4 {
            ensure!(
                server.account()?["account"].is_null(),
                "Expected a signed-out result."
            );
        }
        let warm = start.elapsed();
        drop(server);
        println!(
            "Empty home: initialize={initialized:?}, first={:?}, repeated={:?}, shutdown={:?}",
            first - initialized,
            (warm - first) / 4,
            start.elapsed() - warm
        );
        assert!(!dir.join("auth.json").exists());
        Ok(())
    }
    #[test]
    fn rpc_skips_notifications_and_refuses_foreign_responses() {
        let (send, rx) = mpsc::sync_channel(3);
        let bytes=b"{\"method\":\"status\"}\n{\"id\":1,\"result\":{\"ok\":true}}\n{\"id\":3,\"result\":{}}\n";
        pump(&bytes[..], send);
        assert_eq!(
            response(&rx, 1, Instant::now() + RPC_DEADLINE).unwrap()["ok"],
            true
        );
        assert!(response(&rx, 2, Instant::now() + RPC_DEADLINE).is_err());
    }
    #[test]
    fn rpc_never_relays_private_error_data() {
        let (tx, rx) = mpsc::sync_channel(1);
        tx.send(json!({"id":1,"error":{"message":"PRIVATE"}}))
            .unwrap();
        let msg = response(&rx, 1, Instant::now() + RPC_DEADLINE).unwrap_err();
        assert!(!msg.to_string().contains("PRIVATE"));
        assert!(response(&rx, 1, Instant::now()).is_err());
    }
    #[test]
    fn rpc_refuses_unbounded_or_invalid_frames() {
        for bytes in [vec![b'x'; MAX_LINE as usize + 4], b"{".to_vec()] {
            let (tx, rx) = mpsc::sync_channel(1);
            pump(&bytes[..], tx);
            assert!(response(&rx, 1, Instant::now() + RPC_DEADLINE).is_err());
        }
    }
}
