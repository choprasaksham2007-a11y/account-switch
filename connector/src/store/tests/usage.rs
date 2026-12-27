use super::*;
use std::{
    process::Command,
    time::{Duration, Instant},
};

#[test]
fn five_profile_refresh() -> Result<()> {
    const MARKER: &str = "AS_USAGE_FIXTURE_ROOT";
    let Some(root) = std::env::var_os(MARKER) else {
        let root = codex::tempdir()?;
        let path = root.path();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/codex/bench_cli.rs");
        let exe = path.join(format!("codex{}", std::env::consts::EXE_SUFFIX));
        ensure!(
            Command::new("rustc")
                .arg("--edition=2024")
                .arg(fixture)
                .arg("-o")
                .arg(&exe)
                .status()?
                .success(),
            "Could not build fixture."
        );
        fs::write(path.join("fictional-only"), b"simulation")?;
        let out = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "store::tests::usage::five_profile_refresh",
                "--nocapture",
            ])
            .env("CODEX_CLI_PATH", &exe)
            .env(MARKER, path)
            .output()?;
        ensure!(
            out.status.success(),
            "Fixture failed: {} {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let evidence = String::from_utf8(out.stdout)?;
        ensure!(evidence.contains("parallel_ms="), "Missing refresh timing.");
        println!("{evidence}");
        return Ok(());
    };
    let root = PathBuf::from(root).canonicalize()?;
    ensure!(
        root.join("fictional-only").is_file()
            && platform::codex_cli()?.canonicalize()?
                == root.join(format!("codex{}", std::env::consts::EXE_SUFFIX)),
        "Expected an isolated CLI."
    );
    let store = Store {
        root: root.join("test-store"),
        active: root.join("test-codex"),
    };
    platform::private_dir(&store.root)?;
    // No real Keychain entries during Mac CI. Windows exercises DPAPI staging.
    store.save(&Index::fresh(cfg!(windows)))?;
    let mut ids = Vec::new();
    for n in 1..=5 {
        ids.push(register(&store, &format!("demo{n}"), n)?);
    }
    let original = fs::read(store.active.join("auth.json"))?;
    let _lease = store.lock()?;
    let mut db = store.read()?;
    let start = Instant::now();
    for id in &ids {
        store.refresh(&mut db, Some(*id), false)?;
    }
    let serial = start.elapsed().as_millis();
    assert!(db.accounts.iter().all(|a| a.error.is_none()));
    drop(_lease);
    let mut host = crate::Host {
        db: store.clone(),
        login: None,
        refresh: None,
    };
    let start = Instant::now();
    let first = host.request(Request::Startrefresh {
        id: None,
        automatic: false,
    })?;
    assert_eq!(first["refreshing"]["total"], 5);
    let mut partial = None;
    loop {
        let result = host.request(Request::Status {})?;
        if result["refreshing"].is_null() {
            assert_eq!(result["refreshStats"]["finished"], 5);
            assert_eq!(result["refreshStats"]["cancelled"], false);
            break;
        }
        if result["refreshing"]["done"]
            .as_u64()
            .is_some_and(|n| n > 0 && n < 5)
        {
            partial.get_or_insert(start.elapsed().as_millis());
            assert!(
                result["accounts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|a| a["usage"]["five"].is_number())
            );
        }
        ensure!(
            start.elapsed() < Duration::from_secs(30),
            "Refresh did not complete."
        );
        std::thread::sleep(Duration::from_millis(15));
    }
    let total = start.elapsed().as_millis();
    println!(
        "serial_ms={serial} first_result_ms={} parallel_ms={total}",
        partial.context("No incremental update observed.")?
    );
    for (idx, a) in store.read()?.accounts.iter().enumerate() {
        assert_eq!(
            a.usage.as_ref().unwrap()["five"].as_f64(),
            Some(99.0 - idx as f64)
        );
    }
    fs::write(root.join("offline"), b"offline")?;
    let updated = store.run(Request::Refresh {
        id: None,
        automatic: false,
    })?;
    assert!(updated["accounts"][2]["error"].is_string());
    assert_eq!(updated["accounts"][2]["usage"]["five"].as_f64(), Some(97.));
    assert!(updated["accounts"][4]["error"].is_null());
    assert!(updated["accounts"][4]["active"] == true);
    assert_eq!(original, fs::read(store.active.join("auth.json"))?);
    assert!(
        fs::read_dir(&store.root)?
            .flatten()
            .all(|e| !e.file_name().to_string_lossy().starts_with(".session-"))
    );
    Ok(())
}
