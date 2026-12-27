//! Shared quota presentation and CLI-backed usage and credit operations.
use super::{Reader, auth::Credential, rpc::Server};
use crate::platform::{atomic_write, reject_links};
use anyhow::{Context, Result, anyhow, ensure};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

// Reads are independent. Only one request that could redeem a credit may be
// in flight. Also check cancellation after waiting, before reserving a credit.
static RESET_SERIAL: Mutex<()> = Mutex::new(());

fn iso(seconds: i64) -> Option<String> {
    DateTime::<Utc>::from_timestamp(seconds, 0)
        .map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true))
}

fn snapshot<'a>(data: &'a Value, workspace: &str) -> Result<&'a Value> {
    if let Some(found) = data["accountId"].as_str() {
        ensure!(
            found == workspace,
            "Usage belongs to a different workspace. Sign in again."
        );
    }
    data["rateLimitsByLimitId"]
        .get("codex")
        .filter(|v| v.is_object())
        .or_else(|| data.get("rateLimits").filter(|v| v.is_object()))
        .context("Codex did not return quota data.")
}

pub(super) fn validate_user(identity: &Credential, data: &Value) -> Result<()> {
    let account = &data["account"];
    let email = account["email"]
        .as_str()
        .context("No signed-in ChatGPT account was found.")?;
    ensure!(
        account["type"] == "chatgpt" && identity.email.eq_ignore_ascii_case(email),
        "This Codex login has changed. Register it again."
    );
    if let (Some(saved), Some(actual)) = (identity.user.as_deref(), data["userId"].as_str()) {
        ensure!(
            saved == actual,
            "Codex selected a different workspace member."
        );
    }
    for id in [
        &account["accountId"],
        &account["accountID"],
        &account["chatgptAccountId"],
        &data["workspaceRouting"]["chatgptAccountId"],
    ] {
        ensure!(
            id.is_null() || id.as_str() == Some(&identity.workspace),
            "Codex is using another workspace."
        );
    }
    Ok(())
}

fn public_usage(identity: &Credential, account: &Value, data: &Value) -> Result<Value> {
    validate_user(identity, account)?;
    let bucket = snapshot(data, &identity.workspace)?;
    render(
        identity,
        bucket,
        &account["account"]["planType"],
        &data["rateLimitResetCredits"]["availableCount"],
    )
    .context("No supported Codex usage window was returned.")
}

pub(super) fn render(
    identity: &Credential,
    bucket: &Value,
    account_plan: &Value,
    available: &Value,
) -> Option<Value> {
    let valid_plan = |s: &&str| {
        !s.is_empty()
            && s.len() <= 64
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    let plan = bucket["planType"]
        .as_str()
        .filter(valid_plan)
        .or_else(|| account_plan.as_str().filter(valid_plan))
        .or(identity.plan.as_deref());
    let credits = &bucket["credits"];
    let balance = if credits["hasCredits"] == true && credits["unlimited"] == false {
        credits["balance"].as_str().map(str::trim).filter(|s| {
            let n = s.strip_prefix('-').unwrap_or(s);
            let mut parts = n.split('.');
            let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
            n.len() <= 48
                && parts.next().is_some_and(digits)
                && parts.next().is_none_or(digits)
                && parts.next().is_none()
        })
    } else {
        None
    };
    let mut out = json!({
        "five":null,"weekly":null,"thirty":null,"resetFive":null,"resetWeekly":null,"resetThirty":null,
        "resets":available.as_u64(),
        "credits":balance,"plan":plan,"validUntil":identity.valid_until,
        "subscriptionCheckedAt":identity.checked,"consumed":0
    });
    let mut longest = 0;
    for w in [&bucket["primary"], &bucket["secondary"]] {
        let Some(used) = w["usedPercent"].as_f64() else {
            continue;
        };
        let length = w["windowDurationMins"]
            .as_u64()
            .or_else(|| w["durationMinutes"].as_u64());
        let (amount, reset) = match length {
            Some(300) => ("five", "resetFive"),
            Some(43_200) => ("thirty", "resetThirty"),
            Some(mins @ 8640..=11520) if mins > longest => {
                longest = mins;
                ("weekly", "resetWeekly")
            }
            _ => continue,
        };
        out[amount] = json!((100.0 - used).round().clamp(0., 100.) as u8);
        out[reset] = json!(w["resetsAt"].as_i64().and_then(iso));
    }
    let supported = !out["five"].is_null() || !out["weekly"].is_null() || !out["thirty"].is_null();
    supported.then_some(out)
}

/// Keep only hashed event keys and timestamps in local recovery data. Never
/// send credit IDs or consumption keys to Chrome. An ambiguous (interrupted)
/// attempt is intentionally not retried automatically.
#[derive(Serialize, Deserialize)]
struct Attempt {
    event: String,
    checkpoint: u8,
    timestamp: i64,
    outcome: String,
}

fn checkpoint(now: i64, expiry: i64) -> Option<u8> {
    match expiry.saturating_sub(now) {
        301..=600 => Some(10),
        61..=300 => Some(5),
        1..=60 => Some(1),
        _ => None,
    }
}

fn ledger(path: &Path) -> Result<Vec<Attempt>> {
    reject_links(path)?;
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    ensure!(
        path.metadata()?.len() < 256 * 1024,
        "Reset history requires review."
    );
    serde_json::from_slice(&fs::read(path)?).map_err(|_| anyhow!("Reset history requires review."))
}

fn persist(path: &Path, events: &[Attempt]) -> Result<()> {
    atomic_write(path, &serde_json::to_vec(events)?)
}

fn redeem(
    data: &Value,
    login_key: &str,
    dir: &Path,
    now: i64,
    consume: impl FnOnce(&str, &str) -> Result<String>,
) -> Result<(u8, bool)> {
    let Some(rows) = data["rateLimitResetCredits"]["credits"].as_array() else {
        return Ok((0, false));
    };
    let path = dir.join("reset-history.json");
    let mut events = ledger(&path)?;
    let mut eligible: Vec<_> = rows
        .iter()
        .filter_map(|credit| {
            if credit["status"] != "available" || credit["resetType"] != "codexRateLimits" {
                return None;
            }
            let id = credit["id"]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() <= 256)?;
            let expires = credit["expiresAt"].as_i64()?;
            Some((expires, checkpoint(now, expires)?, id))
        })
        .collect();
    eligible.sort_unstable_by_key(|(expiry, _, _)| *expiry);
    for (expiry, stage, credit) in eligible {
        let event = format!(
            "{:x}",
            Sha256::digest(format!("{login_key}\0{credit}\0{expiry}").as_bytes())
        );
        if events
            .iter()
            .any(|a| a.event == event && (a.checkpoint == stage || a.outcome != "nothingToReset"))
        {
            continue;
        }
        // At most one attempt per read. Failure to persist the reservation
        // prevents any redemption. Do not consume a second eligible credit
        // before rereading actual balances.
        events.retain(|a| a.timestamp > now - 7 * 86400);
        ensure!(
            events.len() < 500,
            "Too many recent reset attempts. Review saved accounts."
        );
        events.push(Attempt {
            event,
            checkpoint: stage,
            timestamp: now,
            outcome: "uncertain".into(),
        });
        persist(&path, &events)?;
        let result = consume(credit, &uuid::Uuid::new_v4().to_string())?;
        let count = u8::from(result == "reset");
        if let Some(last) = events.last_mut() {
            last.outcome = result;
        }
        persist(&path, &events)?;
        return Ok((count, true));
    }
    Ok((0, false))
}

pub fn usage(
    home: &Path,
    reset: Option<&AtomicBool>,
    log_dir: &Path,
    mut reuse: Option<&mut Reader>,
    expected_key: &str,
) -> Result<Value> {
    let initial = Credential::read(home)?;
    ensure!(
        initial.key == expected_key,
        "Different login detected. Register the current account."
    );
    // A disconnected idle process can be replaced before any quota read or
    // redemption. Never replay a failed usage request or a credit operation.
    let ready = reuse
        .as_deref_mut()
        .and_then(|reader| reader.take(home, &initial));
    let (mut server, checked) = if let Some(mut server) = ready {
        match server.account() {
            Ok(account) => (server, Some(account)),
            Err(_) => {
                drop(server);
                initial.verify(home)?;
                (Server::new(home)?, None)
            }
        }
    } else {
        (Server::new(home)?, None)
    };
    let (account, limits) = if checked.is_none() && reset.is_none() && server.summary_reads {
        // The CLI confirmed its profile directory. Recheck the exact login
        // after launch before overlapping two read-only requests. No results
        // can leave this function before both identity checks have passed.
        initial.verify(home)?;
        let (account, limits) = server.poll()?;
        validate_user(&initial, &account)?;
        (account, limits)
    } else {
        let account = match checked {
            Some(account) => account,
            None => server.account()?,
        };
        validate_user(&initial, &account)?;
        (account, server.limits(reset.is_some())?)
    };
    let current = Credential::read(home)?;
    ensure!(
        current.key == initial.key,
        "Codex changed accounts during refresh. Try again."
    );
    let mut result = public_usage(&current, &account, &limits)?;
    if let Some(cancel) = reset {
        let _guard = RESET_SERIAL
            .lock()
            .map_err(|_| anyhow!("Reset checks stopped."))?;
        if cancel.load(Ordering::Acquire) {
            return Ok(result);
        }
        // Require an explicit workspace match for an operation that spends a credit.
        if limits["accountId"].as_str() != Some(&current.workspace) {
            result["warning"] =
                "Automatic reset skipped because Codex could not confirm the workspace.".into();
            return Ok(result);
        }
        let reset = redeem(
            &limits,
            &current.key,
            log_dir,
            Utc::now().timestamp(),
            |id, key| {
                current.verify(home)?;
                ensure!(!cancel.load(Ordering::Acquire), "Reset cancelled.");
                server.consume(id, key)
            },
        );
        match reset {
            Ok((count, true)) => {
                let recheck = server
                    .limits(true)
                    .and_then(|fresh| public_usage(&current, &account, &fresh));
                if let Ok(updated) = recheck {
                    result = updated;
                } else {
                    result["warning"] =
                        "Reset submitted. Refresh usage to verify the result.".into();
                }
                result["consumed"] = json!(count);
            }
            Ok((_, false)) => {}
            Err(_) => {
                result["warning"] =
                    "Cannot verify the expiring reset. Check the usage details.".into()
            }
        }
    }
    if let Some(pool) = reuse
        && reset.is_none()
        && current.fingerprint() == initial.fingerprint()
    {
        pool.keep(home, &current, server);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::super::tests::tempdir;
    use super::*;
    fn sample() -> Value {
        json!({"rateLimitResetCredits":{"availableCount":1,"credits":[{
          "status":"available","resetType":"codexRateLimits","expiresAt":1200,"id":"example-private-credit"
        }]}})
    }
    #[test]
    fn expires_at_10_5_and_1_minutes() {
        for (left, expected) in [
            (601, None),
            (600, Some(10)),
            (301, Some(10)),
            (300, Some(5)),
            (61, Some(5)),
            (60, Some(1)),
            (1, Some(1)),
            (0, None),
        ] {
            assert_eq!(checkpoint(1000, 1000 + left), expected);
        }
    }
    #[test]
    fn redemption_checkpoints_and_result_survive_restart() {
        let dir = tempdir().unwrap();
        let run = |now, expected: &str| {
            redeem(&sample(), "profile", dir.path(), now, |_, _| {
                assert_ne!(expected, "none");
                Ok(expected.into())
            })
            .unwrap()
        };
        assert_eq!(run(599, "none"), (0, false));
        assert_eq!(run(600, "nothingToReset"), (0, true));
        assert_eq!(run(650, "none"), (0, false));
        assert_eq!(run(900, "reset"), (1, true));
        assert_eq!(run(1140, "none"), (0, false));
        let bytes = fs::read_to_string(dir.path().join("reset-history.json")).unwrap();
        assert!(!bytes.contains("example-private-credit"));
    }
    #[test]
    fn ambiguous_redemption_stays_reserved() {
        let dir = tempdir().unwrap();
        assert!(
            redeem(&sample(), "profile", dir.path(), 610, |_, _| Err(anyhow!(
                "timeout"
            )))
            .is_err()
        );
        assert_eq!(
            redeem(&sample(), "profile", dir.path(), 909, |_, _| panic!()).unwrap(),
            (0, false)
        );
    }
    #[test]
    fn thirty_day_limit_is_never_reported_as_weekly() {
        let dir = tempdir().unwrap();
        super::super::tests::fixture(dir.path(), "f", "personal", "r1", 1);
        let c = Credential::read(dir.path()).unwrap();
        let account =
            json!({"account":{"email":"f@example.test","type":"chatgpt","planType":"free"}});
        let mut data = json!({"accountId":"personal","rateLimits":{"primary":{
            "usedPercent":36,"windowDurationMins":43200,"resetsAt":1981345352},"secondary":null}});
        let got = public_usage(&c, &account, &data).unwrap();
        assert_eq!(got["thirty"], 64);
        assert!(got["five"].is_null() && got["weekly"].is_null());
        assert!(got["resetThirty"].as_str().unwrap().ends_with('Z'));
        data["rateLimits"]["primary"]["windowDurationMins"] = json!(1234);
        assert!(public_usage(&c, &account, &data).is_err());
    }
    #[test]
    fn prefers_codex_bucket_and_maps_durations() {
        let dir = tempdir().unwrap();
        super::super::tests::fixture(dir.path(), "sam", "team", "r1", 1);
        let c = Credential::read(dir.path()).unwrap();
        let account = json!({"account":{"email":"SAM@example.test","type":"chatgpt"}});
        let mut data = sample();
        data["accountId"] = "team".into();
        data["rateLimitsByLimitId"] = json!({"codex":{
            "primary":{"usedPercent":21,"windowDurationMins":10080,"resetsAt":1981345352},
            "secondary":{"usedPercent":68,"windowDurationMins":300,"resetsAt":1981112345},
            "credits":{"hasCredits":true,"unlimited":false,"balance":"43.50"}
        }});
        let got = public_usage(&c, &account, &data).unwrap();
        assert_eq!(got["five"], 32);
        assert_eq!(got["weekly"], 79);
        assert_eq!(got["credits"], "43.50");
        assert_eq!(got["resets"], 1);
        assert!(got["resetWeekly"].as_str().unwrap().ends_with('Z'));
        assert!(!got.to_string().contains("example-private"));
        let mut another_user = account.clone();
        another_user["userId"] = "another-user".into();
        assert!(public_usage(&c, &another_user, &data).is_err());
        data["accountId"] = "elsewhere".into();
        assert!(public_usage(&c, &account, &data).is_err());
    }
}
