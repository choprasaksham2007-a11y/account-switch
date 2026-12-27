//! Integration coverage for the native registry. Construct the Store explicitly,
//! never through Store::local(). Every file lives in our temporary directory.
//! These tests never start a login process, inspect a Desktop or contact a service.
use super::*;
mod usage;

#[test]
fn paired_windows_first_run_protects_copies_and_skips_monitoring() -> Result<()> {
    let paired = Index::fresh(true);
    paired.validate()?;
    assert!(paired.security.encrypted);
    assert!(!paired.settings.monitor);
    assert!(!paired.settings.auto_reset);
    let prior = Index::fresh(false);
    let restored: Index = serde_json::from_slice(&serde_json::to_vec(&prior)?)?;
    assert!(!restored.security.encrypted);
    assert!(restored.settings.monitor);
    Ok(())
}

fn new_store() -> Result<(tempfile::TempDir, Store)> {
    let tmp = codex::tempdir()?;
    let db = Store {
        root: tmp.path().join("test-store"),
        active: tmp.path().join("test-codex"),
    };
    Ok((tmp, db))
}

// Most lifecycle assertions below exercise retained 0.2.x file-based stores,
// including conversion to Windows protection. Seed that format explicitly.
fn isolated() -> Result<(tempfile::TempDir, Store)> {
    let (tmp, store) = new_store()?;
    platform::private_dir(&store.root)?;
    store.save(&Index::fresh(false))?;
    Ok((tmp, store))
}

#[cfg(windows)]
#[test]
fn windows_new_store_encrypts_first_registration() -> Result<()> {
    let (_tmp, store) = new_store()?;
    let id = register(&store, "fictional", 1)?;
    let db = store.read()?;
    assert!(db.security.encrypted && !db.settings.monitor);
    assert!(store.home(id).join("login.dpapi").is_file());
    assert!(!store.home(id).join("auth.json").exists());
    Ok(())
}

fn register(store: &Store, name: &str, minute: u8) -> Result<Uuid> {
    codex::fixture(
        &store.active,
        name,
        "team",
        &format!("{name}-{minute}"),
        minute,
    );
    store.run(Request::Register {
        provider: Provider::Codex,
        confirmed: true,
    })?;
    Ok(store
        .read()?
        .accounts
        .iter()
        .find(|a| a.active)
        .context("No active row")?
        .id)
}

fn bytes(store: &Store) -> Result<Vec<u8>> {
    Ok(fs::read(store.root.join("index.json"))?)
}

#[test]
fn read_only_status_does_not_create_state_or_expose_private_fields() -> Result<()> {
    let (_tmp, store) = new_store()?;
    let empty = store.run(Request::Status {})?;
    assert_eq!(empty["accounts"], json!([]));
    assert_eq!(empty["settings"]["autoReset"], false);
    assert!(!store.root.exists());
    assert!(!store.active.exists());
    #[cfg(target_os = "macos")]
    {
        // This test checks the public view, not the user's login keychain.
        // A second, independently built harness must never request access
        // to a Keychain entry owned by the first one on a headless runner.
        assert_eq!(empty["security"]["encrypted"], true);
        platform::private_dir(&store.root)?;
        store.save(&Index::fresh(false))?;
    }
    let id = register(&store, "alex", 1)?;
    let view = store.state()?;
    let row = &view["accounts"][0];
    assert_eq!(row["id"], id.to_string());
    assert_eq!(row["email"], "alex@example.test");
    assert_eq!(row["active"], true);
    assert!(row.get("key").is_none());
    let index = String::from_utf8(bytes(&store)?)?;
    let public = view.to_string();
    for secret in [
        "dummy-",
        "test-access-opaque",
        "refresh_token",
        "id_token",
        "auth.json",
    ] {
        assert!(!public.contains(secret));
        assert!(!index.contains(secret));
    }
    assert!(!public.contains(&store.read()?.accounts[0].key));
    Ok(())
}

#[test]
fn enrollment_reorder_notes_pin_and_removal_are_persistent() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let first = register(&store, "alex", 1)?;
    let second = register(&store, "sam", 2)?;
    let third = register(&store, "taylor", 3)?;
    let live = fs::read(store.active.join("auth.json"))?;
    let state = store.read()?;
    assert_eq!(state.accounts.len(), 3);
    assert!(state.accounts[2].active && state.accounts[1].previous);
    assert!(!state.accounts[0].active && !state.accounts[0].previous);
    store.run(Request::Note {
        id: first,
        note: "  Personal 💫  ".into(),
    })?;
    store.run(Request::Pin {
        id: first,
        pinned: true,
    })?;
    store.run(Request::Move {
        id: third,
        to: first,
    })?;
    let reordered = store.read()?;
    let ids = reordered.accounts.iter().map(|a| a.id).collect::<Vec<_>>();
    assert_eq!(ids, [third, first, second]);
    assert_eq!(reordered.accounts[1].note, "Personal 💫");
    assert!(reordered.accounts[1].pinned);
    let before = bytes(&store)?;
    assert!(
        store
            .run(Request::Remove {
                id: third,
                confirmed: true
            })
            .is_err()
    );
    assert!(
        store
            .run(Request::Remove {
                id: first,
                confirmed: false
            })
            .is_err()
    );
    assert_eq!(bytes(&store)?, before);
    assert!(store.home(first).join("auth.json").is_file());
    store.run(Request::Remove {
        id: first,
        confirmed: true,
    })?;
    assert!(!store.home(first).exists());
    assert!(store.home(second).join("auth.json").is_file());
    assert!(store.home(third).join("auth.json").is_file());
    assert_eq!(store.read()?.accounts.len(), 2);
    assert_eq!(fs::read(store.active.join("auth.json"))?, live);
    assert!(
        store
            .run(Request::Pin {
                id: first,
                pinned: false
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn re_registration_retires_the_old_login_and_preserves_preferences() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let first = register(&store, "alex", 1)?;
    store.run(Request::Note {
        id: first,
        note: "personal".into(),
    })?;
    store.run(Request::Pin {
        id: first,
        pinned: true,
    })?;
    let reserved =
        br#"[{"event":"fixture","timestamp":200,"checkpoint":10,"outcome":"uncertain"}]"#;
    fs::write(store.home(first).join("reset-history.json"), reserved)?;
    let second = register(&store, "alex", 2)?;
    assert_eq!(
        fs::read(store.home(second).join("reset-history.json"))?,
        reserved
    );
    assert_ne!(first, second);
    assert!(!store.home(first).exists());
    assert_eq!(
        fs::read(store.home(second).join("auth.json"))?,
        fs::read(store.active.join("auth.json"))?
    );
    let state = store.read()?;
    assert_eq!(state.accounts.len(), 1);
    let row = &state.accounts[0];
    assert_eq!(row.note, "personal");
    assert!(row.pinned && row.active && !row.previous);
    Ok(())
}

#[test]
fn missing_consent_cannot_change_accounts() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "alex", 1)?;
    let original = bytes(&store)?;
    let live = fs::read(store.active.join("auth.json"))?;
    for req in [
        Request::Register {
            provider: Provider::Codex,
            confirmed: false,
        },
        Request::Switch {
            id,
            confirmed: false,
            force: true,
            verify: true,
            launch: false,
            automatic: false,
        },
        Request::Remove {
            id,
            confirmed: false,
        },
    ] {
        assert!(store.run(req).is_err());
    }
    assert_eq!(bytes(&store)?, original);
    assert_eq!(fs::read(store.active.join("auth.json"))?, live);
    Ok(())
}

#[test]
fn invalid_requests_cannot_supply_paths_or_command_arguments() {
    let id = Uuid::new_v4();
    for payload in [
        json!({"op":"register","provider":"codex"}),
        json!({"op":"switch","id":id,"force":true}),
        json!({"op":"switch","id":id,"confirmed":"true"}),
        json!({"op":"switch","id":id,"confirmed":true,"args":["login"]}),
        json!({"op":"remove","id":"../outside","confirmed":true}),
        json!({"op":"register","provider":"codex","confirmed":true,"path":"outside"}),
        json!({"op":"login","provider":"codex","command":"external"}),
        json!({"op":"login","provider":"unsupported"}),
        json!({"op":"status","token":"sensitive"}),
        json!({"op":"run","command":"anything"}),
    ] {
        assert!(serde_json::from_value::<Request>(payload).is_err());
    }
}

#[test]
fn cancelled_and_broken_registrations_leave_no_staging_files() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "alex", 1)?;
    let original = bytes(&store)?;
    assert!(
        store
            .enroll(Provider::Codex, true, &AtomicBool::new(true))
            .is_err()
    );
    fs::write(store.active.join("auth.json"), b"broken")?;
    assert!(
        store
            .enroll(Provider::Codex, true, &AtomicBool::new(false))
            .is_err()
    );
    assert_eq!(bytes(&store)?, original);
    assert_eq!(fs::read_dir(store.root.join("profiles"))?.count(), 1);
    assert!(store.home(id).join("auth.json").is_file());
    Ok(())
}

#[test]
fn second_writer_is_blocked_but_status_stays_available() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "alex", 1)?;
    let other = store.clone();
    let lock = store.lock()?;
    let before = bytes(&store)?;
    let update = || other.run(Request::Pin { id, pinned: true });
    assert!(update().is_err());
    assert_eq!(before, bytes(&store)?);
    assert_eq!(other.state()?["accounts"][0]["pinned"], false);
    drop(lock);
    assert_eq!(update()?["accounts"][0]["pinned"], true);
    Ok(())
}

#[test]
fn corrupt_index_cannot_be_overwritten_by_mutating_requests() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "alex", 1)?;
    let path = store.root.join("index.json");
    for invalid in [b"{".to_vec(), b"{}".to_vec(), vec![0; 2_000_000]] {
        fs::write(&path, &invalid)?;
        assert!(store.state().is_err());
        assert!(store.run(Request::Pin { id, pinned: true }).is_err());
        assert_eq!(fs::read(&path)?, invalid);
        assert!(store.home(id).join("auth.json").is_file());
    }
    Ok(())
}

#[test]
fn older_reader_opt_in_is_local_only_until_direct_reads_are_accepted() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let legacy = Settings {
        keep_readers: true,
        ..Default::default()
    };
    let v = serde_json::to_value(&legacy)?;
    assert_eq!(v["keepReaders"], true);
    assert!(v.get("directUsage").is_none());
    store.run(Request::Settings {
        settings: serde_json::from_value(v)?,
    })?;
    assert_eq!(store.state()?["settings"]["directUsage"], false);
    let mut settings = store.read()?.settings;
    settings.direct_usage = true;
    store.run(Request::Settings { settings })?;
    assert!(store.read()?.settings.direct_usage);
    let mut settings = store.read()?.settings;
    settings.keep_readers = false;
    store.run(Request::Settings { settings })?;
    assert!(!store.read()?.settings.direct_usage);
    Ok(())
}

#[test]
fn invalid_settings_and_notes_are_rejected_without_partial_writes() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "sam", 1)?;
    store.run(Request::Note {
        id,
        note: "⭐".repeat(80),
    })?;
    let before = bytes(&store)?;
    for note in ["⭐".repeat(81), "line\nbreak".into(), "tab\there".into()] {
        assert!(store.run(Request::Note { id, note }).is_err());
    }
    for settings in [
        Settings {
            low: 100,
            ..Default::default()
        },
        Settings {
            rows: 0,
            ..Default::default()
        },
        Settings {
            language: "?".into(),
            ..Default::default()
        },
        Settings {
            window: "unknown".into(),
            ..Default::default()
        },
        Settings {
            theme: "unknown".into(),
            ..Default::default()
        },
    ] {
        assert!(store.run(Request::Settings { settings }).is_err());
    }
    assert_eq!(before, bytes(&store)?);
    let valid = Settings {
        auto_reset: true,
        low: 20,
        theme: "dark".into(),
        ..Default::default()
    };
    store.run(Request::Settings { settings: valid })?;
    let updated = store.read()?;
    assert!(updated.settings.auto_reset);
    assert_eq!(updated.settings.theme, "dark");
    assert_eq!(updated.settings.low, 20);
    Ok(())
}

#[test]
fn duplicate_ids_keys_and_active_rows_fail_before_commit() -> Result<()> {
    let (_tmp, store) = isolated()?;
    register(&store, "sam", 1)?;
    register(&store, "alex", 2)?;
    let before = bytes(&store)?;
    let mut db = store.read()?;
    db.accounts[0].active = true;
    assert!(store.save(&db).is_err());
    db.accounts[0].active = false;
    db.accounts[0].key = db.accounts[1].key.clone();
    assert!(store.save(&db).is_err());
    db.accounts[0].provider = Provider::Antigravity;
    db.accounts[0].id = db.accounts[1].id;
    assert!(store.save(&db).is_err());
    assert_eq!(before, bytes(&store)?);
    Ok(())
}

#[test]
fn removing_profiles_cannot_traverse_outside_app_storage() -> Result<()> {
    let (tmp, store) = isolated()?;
    let id = register(&store, "sam", 1)?;
    let outside = tmp.path().join(id.to_string());
    fs::create_dir(&outside)?;
    let marker = outside.join("keep");
    fs::write(&marker, b"keep")?;
    assert!(store.clear_profile(&outside).is_err());
    assert!(store.clear_profile(&store.root.join("profiles")).is_err());
    assert!(
        store
            .clear_profile(&store.root.join("profiles/not-a-uuid"))
            .is_err()
    );
    #[cfg(unix)]
    {
        let fake = store.home(Uuid::new_v4());
        std::os::unix::fs::symlink(&outside, &fake)?;
        assert!(store.clear_profile(&fake).is_err());
    }
    assert_eq!(fs::read(marker)?, b"keep");
    assert!(store.home(id).join("auth.json").is_file());
    Ok(())
}

fn request(db: &Store, v: Value) -> Result<Value> {
    db.run(serde_json::from_value(v)?)
}
#[test]
fn legacy_settings_are_upgraded_without_enabling_automatic_actions() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let id = register(&store, "alex", 1)?;
    let path = store.root.join("index.json");
    let mut old: Value = serde_json::from_slice(&fs::read(&path)?)?;
    old.as_object_mut().unwrap().remove("security");
    old["accounts"][0].as_object_mut().unwrap().remove("style");
    old["accounts"][0]
        .as_object_mut()
        .unwrap()
        .remove("project");
    old["settings"].as_object_mut().unwrap().retain(|k, _| {
        [
            "language",
            "theme",
            "rows",
            "showFive",
            "badge",
            "window",
            "low",
            "autoReset",
            "monitor",
            "updates",
        ]
        .contains(&k.as_str())
    });
    fs::write(&path, serde_json::to_vec(&old)?)?;
    let view = store.state()?;
    for k in [
        "quick",
        "autoSwitch",
        "widget",
        "tray",
        "autoUpdate",
        "restoreProject",
    ] {
        assert_eq!(view["settings"][k], false);
    }
    assert_eq!(view["accounts"][0]["id"], id.to_string());
    assert_eq!(view["accounts"][0]["style"]["overlay"], false);
    assert!(!store.active.join("config.toml").exists());
    Ok(())
}
#[cfg(windows)]
#[test]
fn isolated_wallpapers_are_profile_bound() -> Result<()> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let (_tmp, store) = isolated()?;
    let one = register(&store, "alex", 1)?;
    let two = register(&store, "tom", 2)?;
    let active = fs::read(store.active.join("auth.json"))?;
    for (i, (id, bytes)) in [
        (
            one,
            include_bytes!("../../../extension/assets/summit.jpg").as_slice(),
        ),
        (
            two,
            include_bytes!("../../../extension/assets/tide.jpg").as_slice(),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let url = format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes));
        let change = json!({"op":"style","id":id,"style":{"accent":"#161bfe","slot":i+1,"overlay":true,"matchTheme":true,"intensity":6},"wallpaper":url});
        assert!(serde_json::to_vec(&change)?.len() < 680000);
        let state = request(&store, change)?;
        assert!(!state.to_string().contains("base64,"));
        assert_eq!(state["accounts"][i]["style"]["hasWallpaper"], true);
        assert_eq!(
            request(&store, json!({"op":"asset","kind":"wallpaper","id":id}))?["asset"],
            url
        );
    }
    assert!(store.wallpaper(one)?.is_none());
    let mut private = store.read()?;
    private.settings.privacy = true;
    store.save(&private)?;
    assert!(store.wallpaper(two)?.is_none());
    private.settings.privacy = false;
    store.save(&private)?;
    let (w, h, rgb) = store.wallpaper(two)?.unwrap();
    assert_eq!((w, h, rgb.len()), (1600, 728, 1600 * 728 * 3));
    assert!(request(&store, json!({"op":"style","id":one,"style":{"slot":2}})).is_err());
    assert!(
        request(
            &store,
            json!({"op":"style","id":one,"style":{},"wallpaper":"file:///secret.jpg"})
        )
        .is_err()
    );
    assert!(
        request(
            &store,
            json!({"op":"asset","id":one,"kind":"../../auth.json"})
        )
        .is_err()
    );
    assert_eq!(active, fs::read(store.active.join("auth.json"))?);
    assert!(!store.active.join("config.toml").exists());
    let renew = register(&store, "tom", 3)?;
    assert!(store.wallpaper(renew)?.is_some());
    request(
        &store,
        json!({"op":"style","id":renew,"style":{},"wallpaper":""}),
    )?;
    assert!(store.wallpaper(renew)?.is_none());
    Ok(())
}
#[cfg(windows)]
#[test]
fn dpapi_pin_idle_lock_backup_and_empty_restore() -> Result<()> {
    let (_tmp, store) = isolated()?;
    let a = register(&store, "alex", 1)?;
    let b = register(&store, "tom", 2)?;
    let active = fs::read(store.active.join("auth.json"))?;
    let control = |action: &str, pin: &str| {
        request(
            &store,
            json!({"op":"security","action":action,"confirmed":true,"enabled":true,"pin":pin}),
        )
    };
    assert!(control("enablepin", "312456").is_err());
    control("encrypt", "")?;
    assert_eq!(store.state()?["security"]["encrypted"], true);
    for id in [a, b] {
        assert!(!store.home(id).join("auth.json").exists());
        let bytes = fs::read(store.home(id).join("login.dpapi"))?;
        assert!(!String::from_utf8_lossy(&bytes).contains("@example.test"));
        let db = store.read()?;
        let acc = &db.accounts[db.pos(id)?];
        let scratch = store.working(acc, true)?;
        let path = scratch.path().to_owned();
        assert_eq!(codex::identity(&path)?["key"], acc.key);
        drop(scratch);
        assert!(!path.exists());
    }
    assert!(control("enablepin", "123").is_err());
    let view = control("enablepin", "312456")?;
    assert!(view["security"]["lockAt"].as_i64().unwrap() > Utc::now().timestamp_millis());
    assert!(!String::from_utf8_lossy(&bytes(&store)?).contains("312456"));
    control("lock", "")?;
    let locked = store.state()?;
    assert_eq!(locked["locked"], true);
    assert!(locked["security"]["lockAt"].is_null());
    assert_eq!(locked["accounts"], json!([]));
    for req in [
        json!({"op":"history"}),
        json!({"op":"refresh"}),
        json!({"op":"asset","id":a,"kind":"avatar"}),
        json!({"op":"diagnostics"}),
        json!({"op":"switch","id":a,"confirmed":true}),
        json!({"op":"wipe","confirmed":true}),
    ] {
        assert!(request(&store, req).is_err());
    }
    assert!(control("unlock", "123456").is_err());
    control("unlock", "312456")?;
    let mut old: Value = serde_json::from_slice(&bytes(&store)?)?;
    old["security"]["lastAccess"] = json!(Utc::now().timestamp() - 86400);
    fs::write(store.root.join("index.json"), serde_json::to_vec(&old)?)?;
    assert_eq!(store.state()?["accounts"], json!([]));
    control("unlock", "312456")?;
    let backup = |action: &str, pass: &str| {
        request(
            &store,
            json!({"op":"backup","action":action,"confirmed":true,"password":pass}),
        )
    };
    let secret = "sample.passphrase.123";
    backup("export", secret)?;
    let archive = fs::read(store.backup_file())?;
    assert!(!String::from_utf8_lossy(&archive).contains("@example.test"));
    assert!(backup("restore", secret).is_err());
    assert!(request(&store, json!({"op":"wipe","confirmed":true,"pin":"111111"})).is_err());
    request(&store, json!({"op":"wipe","confirmed":true,"pin":"312456"}))?;
    assert_eq!(store.state()?["accounts"], json!([]));
    assert_eq!(fs::read(store.backup_file())?, archive);
    assert!(backup("restore", "bad passphrase here").is_err());
    assert_eq!(store.state()?["accounts"], json!([]));
    let restored = backup("restore", secret)?;
    assert_eq!(restored["accounts"].as_array().unwrap().len(), 2);
    assert!(
        restored["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["active"] == false)
    );
    assert_eq!(restored["settings"]["monitor"], false);
    assert_eq!(restored["security"]["pin"], false);
    assert_eq!(fs::read(store.active.join("auth.json"))?, active);
    assert!(!store.home(b).join("auth.json").exists());
    Ok(())
}
#[test]
fn automation_needs_fresh_zero_and_positive_target_and_never_force() -> Result<()> {
    let (_t, store) = isolated()?;
    let one = register(&store, "alex", 1)?;
    let _two = register(&store, "tom", 2)?;
    let mut db = store.read()?;
    for a in &mut db.accounts {
        a.updated_at = Some(Utc::now().to_rfc3339());
        a.usage = Some(json!({"five":if a.active{0}else{77},"weekly":80}));
    }
    assert!(store.automatic_allowed(&db, one).is_err());
    db.settings.auto_switch = true;
    store.automatic_allowed(&db, one)?;
    db.accounts[0].subscription_error = Some("mismatch".into());
    assert!(store.automatic_allowed(&db, one).is_err());
    db.accounts[0].subscription_error = None;
    db.accounts[0].subscription = Some(serde_json::from_value(
        json!({"plan":"team","active":false,"checkedAt":Utc::now()}),
    )?);
    assert!(store.automatic_allowed(&db, one).is_err());
    db.accounts[0].subscription = None;
    db.accounts[0].usage.as_mut().unwrap()["validUntil"] = json!("2001-02-03T01:00:00Z");
    assert!(store.automatic_allowed(&db, one).is_err());
    db.accounts[0].usage.as_mut().unwrap()["validUntil"] = Value::Null;
    store.automatic_allowed(&db, one)?;
    db.accounts[1].usage = Some(json!({"five":1}));
    assert!(store.automatic_allowed(&db, one).is_err());
    db.accounts[1].usage = Some(json!({"five":0}));
    db.accounts[0].updated_at = Some("2025-01-01T00:00:00Z".into());
    assert!(store.automatic_allowed(&db, one).is_err());
    db.accounts[0].updated_at = Some(Utc::now().to_rfc3339());
    store.save(&db)?;
    for _ in 0..3 {
        store.record(&db, None, None)?;
    }
    let h = store.history_view(&db)?;
    assert_eq!(h["history"]["samples"].as_array().unwrap().len(), 2);
    assert!(!h.to_string().contains("alex"));
    store.record(&db, Some((one, 2300)), None)?;
    assert!(store.automatic_allowed(&db, one).is_err());
    assert!(
        request(
            &store,
            json!({"op":"switch","id":one,"automatic":true,"confirmed":true,"force":true})
        )
        .is_err()
    );
    Ok(())
}
#[test]
fn abandoned_private_sessions_removed_only_under_writer_lock() -> Result<()> {
    let (_temp, s) = isolated()?;
    let id = register(&s, "alex", 1)?;
    let _guard = s.lock()?;
    let stale = [
        ".session-a4xtPH",
        ".restore-M5n1bD",
        "profiles/.adding-4wT7pQ",
    ];
    for name in stale
        .iter()
        .chain([".session-irrelevant", "profiles/.restore-123456"].iter())
    {
        let dir = s.root.join(name);
        fs::create_dir(&dir)?;
        fs::write(dir.join("test"), b"sample")?;
    }
    assert!(s.lock().is_err());
    assert!(s.root.join(stale[0]).exists());
    drop(_guard);
    let _guard = s.lock()?;
    assert!(stale.into_iter().all(|name| !s.root.join(name).exists()));
    assert!(s.root.join(".session-irrelevant").exists());
    assert!(s.root.join("profiles/.restore-123456").exists());
    assert!(s.home(id).join("auth.json").exists());
    Ok(())
}
