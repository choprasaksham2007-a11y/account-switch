//! Synthetic data only. No running Desktop, normal Codex home, network,
//! provider credentials, browser authentication, or paid resets are used.
use super::*;
use anyhow::{anyhow, bail};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;
use std::{cell::Cell, fs, path::PathBuf};

pub(crate) fn tempdir() -> std::io::Result<tempfile::TempDir> {
    // Resolve the system temporary directory before creating storage fixtures:
    // macOS routes /var through a symlink. On Windows, avoid a verbatim path
    // prefix that the GNU linker cannot handle.
    #[cfg(not(windows))]
    let root = std::env::temp_dir().canonicalize()?;
    #[cfg(windows)]
    let root = std::env::temp_dir();
    tempfile::tempdir_in(root)
}

pub(crate) fn fixture(home: &Path, user: &str, workspace: &str, revision: &str, minute: u8) {
    fs::create_dir_all(home).unwrap();
    let claims = json!({
        "email":format!("{user}@example.test"),
        "https://api.openai.com/auth":{
            "chatgpt_user_id": user, "chatgpt_account_id":workspace,
            "chatgpt_plan_type":"team",
            "chatgpt_subscription_active_until":"2027-01-01T00:00:00Z"
        }
    });
    let encoded = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims).unwrap());
    let data = json!({
        "auth_mode":"chatgpt","OPENAI_API_KEY":null,
        "last_refresh":format!("2026-12-01T00:{minute:02}:00Z"),
        "tokens":{"id_token":format!("dummy.{encoded}.dummy"),
            "access_token":"test-access-opaque",
            "refresh_token":format!("dummy-{revision}"), "account_id":workspace}
    });
    fs::write(home.join("auth.json"), serde_json::to_vec(&data).unwrap()).unwrap();
}

struct Cases {
    _dir: tempfile::TempDir,
    live: PathBuf,
    saved: PathBuf,
    new: PathBuf,
}

impl Cases {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        let live = dir.path().join("active");
        let saved = dir.path().join("a");
        let new = dir.path().join("b");
        fixture(&live, "alex", "team", "a", 1);
        fixture(&new, "sam", "team", "b", 2);
        register(&live, &saved).unwrap();
        Cases {
            _dir: dir,
            live,
            saved,
            new,
        }
    }
}

#[test]
fn switch_members_of_one_workspace_and_preserve_latest_rotation() {
    let c = Cases::new();
    let a = identity(&c.live).unwrap();
    let b = identity(&c.new).unwrap();
    assert_ne!(a["key"], b["key"]);
    assert_eq!(b["validUntil"], "2027-01-01T00:00:00Z");
    for private in ["dummy", "test-access-opaque", "refresh_token", "id_token"] {
        assert!(!a.to_string().contains(private));
    }
    let phase = Cell::new(0);
    let result = switch_inner(
        &c.live,
        Some(&c.saved),
        &c.new,
        || {
            fixture(&c.live, "alex", "team", "rotated", 3);
            phase.set(1);
            Ok(true)
        },
        || {
            assert_eq!(phase.get(), 2);
            phase.set(3);
            Ok(())
        },
        || {
            assert_eq!(phase.get(), 1);
            assert_eq!(identity(&c.live)?, b);
            phase.set(2);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(result, b);
    assert_eq!(phase.get(), 3);
    assert!(
        fs::read_to_string(c.saved.join("auth.json"))
            .unwrap()
            .contains("dummy-rotated")
    );
    assert_eq!(identity(&c.saved).unwrap(), a);
    let back = switch_inner(
        &c.live,
        Some(&c.new),
        &c.saved,
        || Ok(false),
        || panic!(),
        || Ok(()),
    )
    .unwrap();
    assert_eq!(back, a);
}

#[test]
fn failed_commit_restores_exact_login_before_desktop_is_reopened() {
    let c = Cases::new();
    let original = fs::read(c.live.join("auth.json")).unwrap();
    let reopened = Cell::new(false);
    let e = switch_inner(
        &c.live,
        Some(&c.saved),
        &c.new,
        || Ok(true),
        || {
            assert_eq!(fs::read(c.live.join("auth.json"))?, original);
            reopened.set(true);
            Ok(())
        },
        || bail!("simulated registry failure"),
    )
    .unwrap_err();
    assert!(reopened.get());
    assert!(e.to_string().contains("preserved"));
}

#[test]
#[ignore = "manual release benchmark on temporary synthetic storage"]
fn benchmark_local_switch() -> Result<()> {
    if cfg!(debug_assertions) {
        bail!("Use cargo test --release for this measurement.");
    }
    let c = Cases::new();
    let mut from = &c.saved;
    let mut to = &c.new;
    let mut ms = Vec::with_capacity(31);
    for i in 0..33 {
        let expected = identity(to)?;
        let start = std::time::Instant::now();
        let installed = switch_inner(&c.live, Some(from), to, || Ok(true), || Ok(()), || Ok(()))?;
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(installed, expected);
        assert_eq!(identity(&c.live)?, expected);
        if i >= 2 {
            ms.push(elapsed);
        }
        std::mem::swap(&mut from, &mut to);
    }
    ms.sort_by(f64::total_cmp);
    println!(
        "Synthetic local switch, 31 samples in ms: min {:.3}, median {:.3}, max {:.3}",
        ms[0], ms[15], ms[30]
    );
    Ok(())
}

#[test]
fn unchanged_snapshot_needs_no_second_durable_write() -> Result<()> {
    let c = Cases::new();
    let (_, dirty) = check_binding(&c.live, Some(&c.saved))?;
    assert!(!dirty);
    fixture(&c.live, "alex", "team", "rotated", 3);
    let (_, dirty) = check_binding(&c.live, Some(&c.saved))?;
    assert!(dirty);
    Ok(())
}

#[test]
fn first_activation_can_create_a_missing_home() -> Result<()> {
    let c = Cases::new();
    let empty = c._dir.path().join("first-activation");
    let out = switch_inner(&empty, None, &c.new, || Ok(false), || panic!(), || Ok(()))?;
    assert_eq!(out, identity(&empty)?);
    assert_eq!(out, identity(&c.new)?);
    Ok(())
}

#[test]
fn failed_initial_activation_leaves_no_active_login() {
    let c = Cases::new();
    fs::remove_file(c.live.join("auth.json")).unwrap();
    let result = switch_inner(
        &c.live,
        None,
        &c.new,
        || Ok(false),
        || panic!(),
        || bail!("disk full"),
    );
    assert!(result.is_err());
    assert!(!c.live.join("auth.json").exists());
}

#[test]
fn reopen_failure_is_nonfatal_and_visible() {
    let c = Cases::new();
    let out = switch_inner(
        &c.live,
        Some(&c.saved),
        &c.new,
        || Ok(true),
        || bail!("reopen failed"),
        || Ok(()),
    )
    .unwrap();
    assert!(out["warning"].as_str().unwrap().contains("manually"));
    assert_eq!(out["key"], identity(&c.live).unwrap()["key"]);
}

#[test]
fn rejects_lost_login_or_unregistered_active_account_before_shutdown() {
    let c = Cases::new();
    assert!(switch_inner(&c.live, None, &c.new, || panic!(), || panic!(), || panic!()).is_err());
    fixture(&c.live, "external", "team", "x", 4);
    assert!(
        switch_inner(
            &c.live,
            Some(&c.saved),
            &c.new,
            || panic!(),
            || panic!(),
            || panic!()
        )
        .is_err()
    );
    assert!(register(&c.live, &c.saved).is_err());
}

#[test]
fn stale_live_login_does_not_overwrite_a_newer_rotation() {
    let c = Cases::new();
    fixture(&c.saved, "alex", "team", "newer", 55);
    assert!(
        switch_inner(
            &c.live,
            Some(&c.saved),
            &c.new,
            || panic!(),
            || panic!(),
            || panic!()
        )
        .is_err()
    );
    assert!(
        fs::read_to_string(c.saved.join("auth.json"))
            .unwrap()
            .contains("dummy-newer")
    );
}

#[test]
fn rechecks_current_login_after_shutdown() {
    let c = Cases::new();
    let result = switch_inner(
        &c.live,
        Some(&c.saved),
        &c.new,
        || {
            fixture(&c.live, "external", "team", "y", 20);
            Ok(true)
        },
        || Ok(()),
        || panic!(),
    );
    assert!(result.is_err());
    assert_eq!(identity(&c.live).unwrap()["email"], "external@example.test");
}

#[test]
fn forced_workspace_and_keyring_are_honored_before_shutdown() {
    let c = Cases::new();
    fixture(&c.new, "other", "outside", "x", 9);
    for policy in [
        "forced_chatgpt_workspace_id = 'team'",
        "cli_auth_credentials_store = 'keyring'",
        "cli_auth_credentials_store = 'auto'",
        "cli_auth_credentials_store = 'ephemeral'",
        "bad TOML",
    ] {
        fs::write(c.live.join("config.toml"), policy).unwrap();
        assert!(
            switch_inner(
                &c.live,
                Some(&c.saved),
                &c.new,
                || panic!(),
                || panic!(),
                || panic!()
            )
            .is_err()
        );
    }
}

#[test]
fn blocked_lock_prevents_mutation() {
    let c = Cases::new();
    let _lock = auth_lock(&c.live).unwrap();
    let old = identity(&c.live).unwrap();
    assert!(
        switch_inner(
            &c.live,
            Some(&c.saved),
            &c.new,
            || Ok(false),
            || panic!(),
            || panic!()
        )
        .is_err()
    );
    assert_eq!(old, identity(&c.live).unwrap());
}

#[test]
fn do_not_destroy_an_unrelated_login_on_recovery() {
    let c = Cases::new();
    let result = switch_inner(
        &c.live,
        Some(&c.saved),
        &c.new,
        || Ok(false),
        || panic!(),
        || {
            fixture(&c.live, "third", "team", "z", 15);
            Err(anyhow!("simulated concurrent write"))
        },
    );
    assert!(result.is_err());
    assert_eq!(identity(&c.live).unwrap()["email"], "third@example.test");
}

#[test]
fn malformed_unsupported_and_relabelled_logins_are_rejected() {
    let c = Cases::new();
    let p = c.new.join("auth.json");
    let original: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    for (key, value) in [
        ("other_sessions", json!([{}])),
        ("OPENAI_API_KEY", json!("private")),
        ("auth_mode", json!("apikey")),
    ] {
        let mut saved = original.clone();
        saved[key] = value;
        fs::write(&p, saved.to_string()).unwrap();
        assert!(identity(&c.new).is_err());
    }
    let mut changed = original.clone();
    changed["tokens"]["account_id"] = "other".into();
    fs::write(&p, changed.to_string()).unwrap();
    assert!(identity(&c.new).is_err());
    fs::write(&p, b"{\"private\":").unwrap();
    assert!(
        !identity(&c.new)
            .unwrap_err()
            .to_string()
            .contains("private")
    );
    fs::write(&p, vec![0; 1024 * 1024 + 1]).unwrap();
    assert!(identity(&c.new).is_err());
}

#[test]
fn cancelled_login_never_starts_a_process() {
    let dir = tempdir().unwrap();
    let result = login(&dir.path().join("empty"), &AtomicBool::new(true));
    assert!(result.unwrap_err().to_string().contains("cancelled"));
}

/// Exercise the production process runner, transport and response validation
/// end-to-end. Spawn this one test under a private environment so other Rust
/// tests keep their process-wide environment unchanged.
#[test]
fn mock_cli_process_roundtrip() -> Result<()> {
    use std::process::Command;
    const FIXTURE_ENV: &str = "ACCOUNT_SWITCH_TEST_FIXTURE_PATH";
    let Some(path) = std::env::var_os(FIXTURE_ENV) else {
        let temp = tempdir()?;
        let dir = temp.path().to_owned();
        let bin = dir.join(format!("codex{}", std::env::consts::EXE_SUFFIX));
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/codex/mock_cli.rs");
        let compiled = Command::new("rustc")
            .arg("--edition=2024")
            .arg(src)
            .arg("-o")
            .arg(&bin)
            .status()?;
        ensure!(compiled.success(), "Could not build the local mock.");
        let result = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "codex::tests::mock_cli_process_roundtrip",
                "--nocapture",
            ])
            .env(FIXTURE_ENV, &dir)
            .env("CODEX_CLI_PATH", &bin)
            .env("CODEX_SQLITE_HOME", "should-be-cleared")
            .env("OPENAI_API_KEY", "should-be-cleared")
            .env("OPENAI_BASE_URL", "should-be-cleared")
            .output()?;
        ensure!(
            result.status.success(),
            "Fixture test failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        ensure!(
            dir.join("dummy-home/reset-happened").is_file(),
            "Fixture did not run."
        );
        return Ok(());
    };
    let dir = PathBuf::from(path);
    let home = dir.join("dummy-home");
    let expected = dir.join(format!("codex{}", std::env::consts::EXE_SUFFIX));
    ensure!(
        platform::codex_cli()?.canonicalize()? == expected.canonicalize()?,
        "Unexpected test executable."
    );
    fs::create_dir(&home)?;
    fixture(&home, "sam", "team", "a", 1);
    fs::rename(home.join("auth.json"), home.join("fixture-login.json"))?;
    let user = login(&home, &AtomicBool::new(false))?;
    assert_eq!(user["email"], "sam@example.test");
    let key = user["key"].as_str().unwrap();
    assert!(usage(&home, None, &dir, None, "wrong identity").is_err());
    let ordinary = usage(&home, None, &dir, None, key)?;
    assert_eq!(ordinary["five"], 13);
    assert_eq!(ordinary["weekly"], 78);
    assert_eq!(ordinary["resets"], 1);
    assert_eq!(ordinary["consumed"], 0);
    assert!(!home.join("reset-happened").exists());
    // A verified modern CLI returns usage first and the identity last.
    // Neither an invalid member nor a mismatched workspace can be saved.
    fs::write(home.join("modern"), [])?;
    fs::write(home.join("paired"), [])?;
    for (marker, expected) in [
        ("wrong-member", "login has changed"),
        ("wrong-workspace", "different workspace"),
    ] {
        fs::write(home.join(marker), [])?;
        let error = usage(&home, None, &dir, None, key).unwrap_err();
        assert!(error.to_string().contains(expected));
        fs::remove_file(home.join(marker))?;
    }
    let pool = Warm::default();
    for _ in 0..2 {
        let mut reader = pool.checkout(&home);
        let fast = usage(&home, None, &dir, Some(&mut reader), key)?;
        assert_eq!(fast, ordinary);
        assert!(reader.ready());
        reader.park(None);
        assert_eq!(pool.count(), 1);
    }
    pool.clear();
    assert_eq!(fs::read(home.join("summary-reads"))?, b"....");
    assert!(!home.join("reset-happened").exists());
    fs::remove_file(home.join("paired"))?;
    let cancelled = usage(&home, Some(&AtomicBool::new(true)), &dir, None, key)?;
    assert_eq!(cancelled["consumed"], 0);
    assert!(!home.join("reset-happened").exists());
    let refreshed = usage(&home, Some(&AtomicBool::new(false)), &dir, None, key)?;
    assert_eq!(refreshed["consumed"], 1);
    assert_eq!(refreshed["resets"], 0);
    assert_eq!(refreshed["five"], 100);
    assert!(!refreshed.to_string().contains("fixture-id"));
    Ok(())
}
