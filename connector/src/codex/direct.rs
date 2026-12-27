//! A read-only, verified usage summary for optional fast manual refreshes.
//! The CLI remains responsible for browser login, token rotation and all resets.
use super::{auth::Credential, usage::render};
use crate::online::{self, Response};
use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use zeroize::Zeroizing;

// Decode routing separately. Even if a provider changes the quota schema,
// an explicit identity mismatch must stop here instead of triggering a retry.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ResponseIdentity {
    account_id: Value,
    user_id: Value,
    email: Value,
}

#[derive(Deserialize)]
struct Summary {
    plan_type: Option<String>,
    rate_limit: Option<Limits>,
    rate_limit_reset_credits: Option<Bank>,
    credits: Option<Credits>,
}

#[derive(Deserialize)]
struct Limits {
    primary_window: Option<Window>,
    secondary_window: Option<Window>,
}

#[derive(Deserialize)]
struct Window {
    used_percent: f64,
    limit_window_seconds: u64,
    reset_at: i64,
}

#[derive(Deserialize)]
struct Bank {
    available_count: u32,
}

#[derive(Deserialize)]
struct Credits {
    has_credits: bool,
    unlimited: bool,
    balance: Option<Value>,
}

fn window(raw: Option<Window>) -> Option<Value> {
    let Some(w) = raw else {
        return Some(Value::Null);
    };
    let seconds = w.limit_window_seconds;
    if !w.used_percent.is_finite()
        || !(0.0..=100.0).contains(&w.used_percent)
        || seconds == 0
        || !seconds.is_multiple_of(60)
        || w.reset_at <= 0
        || chrono::DateTime::from_timestamp(w.reset_at, 0).is_none()
    {
        return None;
    }
    Some(
        json!({"usedPercent":w.used_percent, "windowDurationMins":seconds/60, "resetsAt":w.reset_at}),
    )
}

fn parse(id: &Credential, response: Response) -> Result<Option<Value>> {
    let bytes = Zeroizing::new(response.bytes);
    match response.code {
        200 => (),
        // Never retry a throttled request, a refusal, or a redirect.
        429 => bail!("Codex usage is temporarily rate limited. Try again later."),
        403 => bail!("Codex did not allow this usage request. Check your sign-in."),
        300..=399 => bail!("Unexpected redirect when checking Codex usage."),
        // A 401 can need the CLI's normal token renewal. An absent
        // endpoint or incompatible schema can require an older client.
        401 | 404 | 405 => return Ok(None),
        _ => bail!("Codex usage is temporarily unavailable. Try again later."),
    }
    let Ok(who) = serde_json::from_slice::<ResponseIdentity>(&bytes) else {
        return Ok(None);
    };
    if !who.account_id.is_null() {
        ensure!(
            who.account_id.as_str() == Some(&id.workspace),
            "Usage belongs to a different workspace. Sign in again."
        );
    }
    if !who.user_id.is_null() {
        ensure!(
            id.user.is_some() && who.user_id.as_str() == id.user.as_deref(),
            "Usage belongs to another workspace member."
        );
    }
    if !who.email.is_null() {
        ensure!(
            who.email
                .as_str()
                .is_some_and(|email| email.eq_ignore_ascii_case(&id.email)),
            "This Codex login has changed. Register it again."
        );
    }
    if who.account_id.is_null() || who.user_id.is_null() || who.email.is_null() {
        return Ok(None);
    }
    let Ok(data) = serde_json::from_slice::<Summary>(&bytes) else {
        return Ok(None);
    };
    let Some(limits) = data.rate_limit else {
        return Ok(None);
    };
    let (Some(primary), Some(secondary)) = (
        window(limits.primary_window),
        window(limits.secondary_window),
    ) else {
        return Ok(None);
    };
    let credits = data.credits.map(|c| {
        let balance = c.balance.and_then(|v| match v {
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(s),
            _ => None,
        });
        json!({"hasCredits":c.has_credits,"unlimited":c.unlimited,"balance":balance})
    });
    let bucket = json!({"planType":data.plan_type,"primary":primary,"secondary":secondary,"credits":credits});
    let resets = json!(data.rate_limit_reset_credits.map(|b| b.available_count));
    let Some(mut value) = render(id, &bucket, &Value::Null, &resets) else {
        return Ok(None);
    };
    value["source"] = "summary".into();
    Ok(Some(value))
}

fn read(
    home: &Path,
    expected: &str,
    fetch: impl FnOnce(&str, &str) -> Result<Response>,
) -> Result<Option<Value>> {
    let id = Credential::read(home)?;
    ensure!(
        id.key == expected,
        "Different login detected. Register the current account."
    );
    let Some(token) = id.usage_access(home)? else {
        return Ok(None);
    };
    let raw = fetch(&id.workspace, &token);
    drop(token);
    // A change during the request invalidates the result, even with the
    // same email or workspace. Never write, replace or renew the login here.
    id.verify(home)?;
    match raw {
        Ok(reply) => parse(&id, reply),
        Err(_) => Ok(None),
    }
}

/// Resolve the route once per batch before starting the reader threads.
pub(crate) fn standard_usage_route() -> bool {
    !std::env::vars_os().any(|(name, value)| {
        !value.is_empty()
            && matches!(
                name.to_string_lossy().to_ascii_uppercase().as_str(),
                "HTTP_PROXY"
                    | "HTTPS_PROXY"
                    | "ALL_PROXY"
                    | "OPENAI_BASE_URL"
                    | "CHATGPT_BASE_URL"
                    | "CODEX_MANAGED_NETWORK_PROXY"
                    | "CODEX_NETWORK_PROXY"
            )
    }) && crate::platform::standard_usage_cli()
}

pub(crate) fn manual_usage(home: &Path, expected: &str) -> Result<Option<Value>> {
    read(home, expected, online::usage)
}

#[cfg(test)]
mod tests;
