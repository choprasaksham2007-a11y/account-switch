//! Compiled separately during tests only. Does not import or modify any
//! real login. Uses no network and refuses operation outside its fixture.
use std::{
    env, fs,
    io::{self, BufRead, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

fn main() {
    let home = env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(home.file_name().unwrap(), "dummy-home");
    assert_eq!(
        Path::new(&env::var_os("CODEX_HOME").unwrap())
            .canonicalize()
            .unwrap(),
        home
    );
    assert!(home.join("fixture-login.json").is_file());
    for key in [
        "OPENAI_API_KEY",
        "OPENAI_BASE_URL",
        "CODEX_SQLITE_HOME",
        "CODEX_CLI_PATH",
    ] {
        assert!(env::var_os(key).is_none());
    }
    assert!(env::args().any(|v| v == r#"cli_auth_credentials_store="file""#));
    if env::args().last().as_deref() == Some("login") {
        assert!(!Path::new("auth.json").exists());
        fs::copy("fixture-login.json", "auth.json").unwrap();
        return;
    }
    assert_eq!(env::args().last().as_deref(), Some("app-server"));
    let mut seq = 0;
    let mut redeemed = false;
    let modern = home.join("modern").exists();
    let mut pending = None;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if line.contains(r#""method":"initialized""#) {
            assert_eq!(seq, 1);
            continue;
        }
        seq += 1;
        assert!(line.contains(&format!("\"id\":{seq}")));
        let output = if line.contains(r#""method":"initialize""#) {
            assert_eq!(seq, 1);
            assert!(line.contains("account_switch"));
            if modern {
                let path = home
                    .to_str()
                    .unwrap()
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"");
                format!(
                    r#"{{"userAgent":"account_switch/0.180.0-alpha.5.1 (Test)","codexHome":"{path}"}}"#
                )
            } else {
                r#"{"userAgent":"test-cli"}"#.to_owned()
            }
        } else if line.contains("account/read") {
            assert!(line.contains(r#""refreshToken":false"#));
            let mut identity=r#"{"account":{"type":"chatgpt","email":"sam@example.test","planType":"team"},"workspaceRouting":{"chatgptAccountId":"team"}}"#.to_owned();
            if home.join("wrong-member").exists() {
                identity = identity.replace("sam@example.test", "other@example.test");
            }
            if home.join("paired").exists() && seq == 2 {
                // A concurrent server may return quota before identity.
                pending = Some(identity);
                continue;
            }
            identity
        } else if line.contains("account/rateLimits/read") {
            let summary = line.contains(r#""excludeResetCreditDetails":true"#);
            assert_eq!(summary, modern && home.join("paired").is_file());
            if summary {
                let mut log = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("summary-reads")
                    .unwrap();
                log.write_all(b".").unwrap();
            }
            let expires = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs()
                + 550;
            let left = if redeemed { "0" } else { "1" };
            let consumed = if redeemed { "0" } else { "87" };
            let status = if redeemed { "redeemed" } else { "available" };
            let mut output = r#"{"accountId":"team","rateLimits":{"primary":{"usedPercent":USED,"windowDurationMins":300,"resetsAt":1999999999},"secondary":{"usedPercent":22,"windowDurationMins":10080,"resetsAt":2000000000}},"rateLimitResetCredits":{"availableCount":LEFT,"credits":[{"id":"fixture-id","status":"STATE","resetType":"codexRateLimits","expiresAt":EXPIRY}]}}"#
                .replace("USED",consumed).replace("LEFT",left).replace("STATE",status).replace("EXPIRY",&expires.to_string());
            if summary {
                output.truncate(output.find(r#""credits":["#).unwrap());
                output.push_str(r#""credits":null}}"#);
            }
            if home.join("wrong-workspace").exists() {
                output = output.replace("team", "wrong");
            }
            output
        } else if line.contains("account/rateLimitResetCredit/consume") {
            assert!(!redeemed);
            assert!(line.contains("fixture-id") && line.contains("idempotencyKey"));
            fs::write("reset-happened", "yes").unwrap();
            redeemed = true;
            r#"{"outcome":"reset"}"#.into()
        } else {
            panic!("Unexpected RPC");
        };
        println!(r#"{{"method":"account/updated","params":{{}}}}"#);
        println!(r#"{{"id":{seq},"result":{output}}}"#);
        if let Some(identity) = pending.take() {
            println!(r#"{{"id":2,"result":{identity}}}"#);
        }
        io::stdout().flush().unwrap();
    }
}
