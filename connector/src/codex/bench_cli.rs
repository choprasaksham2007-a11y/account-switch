//! Standalone test executable, compiled only by the benchmark. Never contact
//! a provider. Refuse to open any working file outside the disposable test.
use std::{
    env, fs,
    io::{self, BufRead, Write},
    time::Duration,
};
fn main() {
    let cwd = env::current_dir().unwrap().canonicalize().unwrap();
    let base = std::path::PathBuf::from(env::var_os("AS_USAGE_FIXTURE_ROOT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(cwd.starts_with(&base) && base.join("fictional-only").is_file());
    assert_eq!(env::args().last().as_deref(), Some("app-server"));
    let sample = fs::read_to_string(cwd.join("auth.json")).unwrap();
    let who = (1..=5)
        .find(|i| sample.contains(&format!("dummy-demo{i}-")))
        .unwrap();
    let record = |kind: &str| {
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(base.join(format!("{kind}-{who}")))
            .unwrap();
        log.write_all(b".").unwrap();
    };
    record("started");
    let mut seq = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if line.contains(r#""method":"initialized""#) {
            continue;
        }
        seq += 1;
        let output = if line.contains(r#""method":"initialize""#) {
            r#"{"userAgent":"offline-cli"}"#.into()
        } else if line.contains("account/read") {
            format!(
                r#"{{"account":{{"type":"chatgpt","email":"demo{who}@example.test","planType":"team"}},"workspaceRouting":{{"chatgptAccountId":"team"}}}}"#
            )
        } else if line.contains("account/rateLimits/read") {
            record("read");
            std::thread::sleep(Duration::from_millis(if who == 2 { 520 } else { 180 }));
            if who == 3 && base.join("offline").is_file() {
                println!(r#"{{"id":{seq},"error":{{"code":503}}}}"#);
                io::stdout().flush().unwrap();
                continue;
            }
            format!(
                r#"{{"accountId":"team","rateLimits":{{"primary":{{"usedPercent":{who},"windowDurationMins":300,"resetsAt":1999999999}},"secondary":{{"usedPercent":22,"windowDurationMins":10080,"resetsAt":2000000000}}}}}}"#
            )
        } else {
            panic!("unexpected call")
        };
        println!(r#"{{"id":{seq},"result":{output}}}"#);
        io::stdout().flush().unwrap();
    }
}
