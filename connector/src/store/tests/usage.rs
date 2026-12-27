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
        warm: Default::default(),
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
    // Only the active account may reuse its CLI. A second click still makes
    // a new provider request. No private temporary profile is kept around.
    let tally = |key: &str| fs::metadata(root.join(key)).unwrap().len();
    assert!(host.warm.running());
    assert_eq!(tally("started-5"), 2);
    let active = Some(ids[4]);
    let run = |host: &mut crate::Host| -> Result<()> {
        let result = host.request(Request::Startrefresh {
            id: active,
            automatic: false,
        })?;
        assert_eq!(result["refreshing"]["total"], 1);
        let start = Instant::now();
        while !host.refresh.as_ref().unwrap().finished() {
            ensure!(
                start.elapsed() < Duration::from_secs(20),
                "Refresh never finished."
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    };
    run(&mut host)?;
    assert_eq!(tally("started-5"), 2);
    assert_eq!(tally("read-5"), 3);
    // New Startrefresh without a final Status must start a new job. Even a
    // same-identity local file rotation must drop the previously bound CLI.
    let active_path = store.active.join("auth.json");
    let mut rotated = original.clone();
    rotated.push(b' ');
    fs::write(&active_path, &rotated)?;
    run(&mut host)?;
    assert_eq!(tally("started-5"), 3);
    assert_eq!(tally("read-5"), 4);
    assert_eq!(
        host.request(Request::Status {})?["refreshStats"]["finished"],
        1
    );
    fs::write(&active_path, &original)?;
    host.warm.clear();
    assert!(!host.warm.running());
    // Keep the active-only behavior by default. The opt-in should reuse
    // five independent app-servers while still issuing five fresh reads.
    let mut config = store.read()?;
    assert!(!config.settings.keep_readers);
    config.settings.keep_readers = true;
    store.save(&config)?;
    let batch = |host: &mut crate::Host, automatic: bool| -> Result<()> {
        let r = host.request(Request::Startrefresh {
            id: None,
            automatic,
        })?;
        assert_eq!(r["refreshing"]["total"], 5);
        let begin = Instant::now();
        let mut seen = 0;
        let snapshot = loop {
            ensure!(
                begin.elapsed() < Duration::from_secs(12),
                "Refresh did not complete."
            );
            let view = host.request(Request::Waitrefresh { seen })?;
            if view["refreshing"].is_null() {
                break view;
            }
            let new = view["refreshing"]["done"].as_u64().unwrap() as usize;
            assert!((seen..=5).contains(&new));
            seen = new;
        };
        assert_eq!(snapshot["refreshStats"]["finished"], 5);
        assert!(
            snapshot["accounts"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["error"].is_null())
        );
        Ok(())
    };
    batch(&mut host, false)?;
    assert_eq!(host.warm.count(), 5);
    let count = |prefix: &str| {
        (1..=5)
            .map(|n| tally(&format!("{prefix}-{n}")))
            .collect::<Vec<_>>()
    };
    let launched = count("started");
    let requests = count("read");
    let inspect = || -> Result<usize> {
        let mut total = 0;
        for entry in fs::read_dir(&store.root)? {
            let path = entry?.path();
            if path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".session-")
            {
                total += 1;
                assert!(path.join(codex::LEASE).is_file());
                assert!(!path.join("auth.json").exists());
            }
        }
        Ok(total)
    };
    assert_eq!(inspect()?, if cfg!(windows) { 4 } else { 0 });
    // A second holder of the writer lock must preserve protected homes
    // while their CLI owns the on-disk reader lease.
    drop(store.lock()?);
    assert_eq!(inspect()?, if cfg!(windows) { 4 } else { 0 });
    let warm_start = Instant::now();
    batch(&mut host, false)?;
    println!("reused_five_ms={}", warm_start.elapsed().as_millis());
    assert_eq!(launched, count("started"));
    assert_eq!(
        requests.iter().map(|v| v + 1).collect::<Vec<_>>(),
        count("read")
    );
    assert_eq!(inspect()?, if cfg!(windows) { 4 } else { 0 });
    // Replacing an inactive credential retires just that CLI. The manager
    // reads the latest protected copy on every batch, even for a warm worker.
    {
        let a = &config.accounts[0];
        let work = store.working(a, config.security.encrypted)?;
        let path = work.path().join("auth.json");
        let mut payload = fs::read(&path)?;
        payload.push(b' ');
        fs::write(&path, payload)?;
        work.sync()?;
    }
    batch(&mut host, false)?;
    let mut expected = launched.clone();
    expected[0] += 1;
    assert_eq!(expected, count("started"));
    let mut config = store.read()?;
    config.settings.monitor = true;
    store.save(&config)?;
    batch(&mut host, true)?;
    assert!(!host.warm.running());
    assert_eq!(inspect()?, 0);
    assert_eq!(original, fs::read(&active_path)?);
    // Readers never outlive a settings change. A disabled preference
    // restored through the normal request must retire an entire warm pool.
    batch(&mut host, false)?;
    assert_eq!(host.warm.count(), 5);
    host.warm.shorten_for_test(Duration::from_millis(40));
    let since = Instant::now();
    while host.warm.running() {
        ensure!(
            since.elapsed() < Duration::from_secs(5),
            "Idle workers did not expire."
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(inspect()?, 0);
    assert_eq!(original, fs::read(&active_path)?);
    batch(&mut host, false)?;
    assert_eq!(host.warm.count(), 5);
    config.settings.keep_readers = false;
    host.request(Request::Settings {
        settings: config.settings,
    })?;
    assert_eq!(host.warm.count(), 0);
    assert_eq!(inspect()?, 0);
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
