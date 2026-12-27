use super::super::{fixture, tempdir};
use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::Utc;
use std::fs;

fn make(home: &Path, life: i64) -> Credential {
    fixture(home, "sam", "team", "test", 1);
    let file = home.join("auth.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let access = json!({"iss":"https://auth.openai.com","exp": Utc::now().timestamp()+life,
        "https://api.openai.com/auth":{"chatgpt_user_id":"sam","chatgpt_account_id":"team"}});
    data["tokens"]["access_token"] =
        format!("dummy.{}.dummy", URL_SAFE_NO_PAD.encode(access.to_string())).into();
    fs::write(file, data.to_string()).unwrap();
    Credential::read(home).unwrap()
}

fn response(data: Value) -> Response {
    Response {
        code: 200,
        bytes: serde_json::to_vec(&data).unwrap(),
    }
}

fn sample() -> Value {
    json!({"account_id":"team","user_id":"sam","email":"Sam@example.test","plan_type":"team",
       "credits":{"has_credits":true,"unlimited":false,"balance":"23.50"},
       "rate_limit_reset_credits":{"available_count":2,"credits":[{"id":"do-not-forward"}]},
       "rate_limit":{"primary_window":{"used_percent":20,"limit_window_seconds":18000,"reset_at":2000000000},
            "secondary_window":{"used_percent":61,"limit_window_seconds":604800,"reset_at":2000200000}}})
}

#[test]
fn real_read_each_time_with_no_private_payload() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    let mut calls = 0;
    for used in [20, 32] {
        let result = read(dir.path(), &id.key, |workspace, token| {
            assert_eq!(workspace, "team");
            assert!(token.starts_with("dummy."));
            calls += 1;
            let mut data = sample();
            data["rate_limit"]["primary_window"]["used_percent"] = used.into();
            Ok(response(data))
        })?
        .unwrap();
        assert_eq!(result["source"], "summary");
        assert_eq!(result["five"], 100 - used);
        assert_eq!(result["weekly"], 39);
        assert_eq!(result["resets"], 2);
        assert_eq!(result["credits"], "23.50");
        assert_eq!(result["consumed"], 0);
        assert!(result["resetWeekly"].is_string());
        for s in [
            "do-not-forward",
            "@example.test",
            "account_id",
            "dummy.",
            "user_id",
            "access_token",
        ] {
            assert!(!result.to_string().contains(s));
        }
    }
    assert_eq!(calls, 2);
    id.verify(dir.path())
}

#[test]
fn one_month_window_and_missing_secondary_are_supported() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    let mut data = sample();
    data["rate_limit"]["primary_window"]["limit_window_seconds"] = 2_592_000.into();
    data["rate_limit"]["secondary_window"] = Value::Null;
    data["credits"]["balance"] = json!(2.25);
    let result = parse(&id, response(data))?.unwrap();
    assert_eq!(result["thirty"], 80);
    assert!(result["weekly"].is_null() && result["five"].is_null());
    assert!(result["resetThirty"].is_string());
    assert_eq!(result["credits"], "2.25");
    Ok(())
}

#[test]
fn require_matching_workspace_member_and_email() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    for key in ["account_id", "user_id", "email"] {
        let mut data = sample();
        data[key] = "PRIVATE-UNRELATED".into();
        let err = parse(&id, response(data)).unwrap_err();
        assert!(!err.to_string().contains("PRIVATE"));
        let mut data = sample();
        data.as_object_mut().unwrap().remove(key);
        assert!(parse(&id, response(data))?.is_none());
    }
    let mut incomplete = sample();
    incomplete["email"] = Value::Null;
    incomplete["user_id"] = "unrelated".into();
    assert!(parse(&id, response(incomplete)).is_err());
    assert!(
        read(dir.path(), "another-key", |_, _| panic!(
            "identity must be checked first"
        ))
        .is_err()
    );
    Ok(())
}

#[test]
fn old_or_custom_logins_stay_on_cli() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    for ttl in [-500, 240] {
        let id = make(home, ttl);
        assert!(read(home, &id.key, |_, _| panic!("no direct request"))?.is_none());
    }
    let id = make(home, 3600);
    for custom in [
        "chatgpt_base_url = 'https://example.invalid'",
        "model_provider = 'other'",
        "forced_chatgpt_workspace_id = 'team'",
        "[network]\nenabled = false",
    ] {
        fs::write(home.join("config.toml"), custom)?;
        assert!(
            read(home, &id.key, |_, _| panic!(
                "custom routing must stay on CLI"
            ))?
            .is_none()
        );
    }
    Ok(())
}

#[test]
fn changed_login_discards_even_a_matching_reply() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    assert!(
        read(dir.path(), &id.key, |_, _| {
            fixture(dir.path(), "sam", "team", "rotated", 2);
            Ok(response(sample()))
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn unrecognized_or_empty_windows_defer_to_the_cli() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    for primary in [
        Value::Null,
        json!({
            "used_percent":19, "limit_window_seconds":3600, "reset_at":2000000000
        }),
    ] {
        let mut data = sample();
        data["rate_limit"] = json!({"primary_window":primary, "secondary_window":null});
        assert!(parse(&id, response(data))?.is_none());
    }
    Ok(())
}

#[test]
fn incompatible_quota_must_not_mask_identity_mismatch() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    for key in ["account_id", "user_id", "email"] {
        let mut data = sample();
        data[key] = "other-private-identity".into();
        data["rate_limit"]["primary_window"]["used_percent"] = "unknown".into();
        let err = parse(&id, response(data)).unwrap_err();
        assert!(!err.to_string().contains("other-private-identity"));
    }
    Ok(())
}

#[test]
fn incompatible_summaries_fall_back_and_errors_are_sanitized() -> Result<()> {
    let dir = tempdir()?;
    let id = make(dir.path(), 3600);
    for status in [301, 302, 307, 308, 403, 429, 500, 502, 503] {
        let err = parse(
            &id,
            Response {
                code: status,
                bytes: b"PRIVATE".to_vec(),
            },
        )
        .unwrap_err();
        assert!(!err.to_string().contains("PRIVATE"));
    }
    for status in [200, 401, 404, 405] {
        assert!(
            parse(
                &id,
                Response {
                    code: status,
                    bytes: b"PRIVATE".to_vec()
                }
            )?
            .is_none()
        );
    }
    for (field, val) in [
        ("used_percent", 101),
        ("used_percent", -1),
        ("reset_at", 0),
        ("limit_window_seconds", 1),
    ] {
        let mut data = sample();
        data["rate_limit"]["primary_window"][field] = val.into();
        assert!(parse(&id, response(data))?.is_none());
    }
    Ok(())
}
