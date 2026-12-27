//! Optional subscription metadata. No URLs, login bytes or provider diagnostics
//! cross the UI boundary. A failed check cannot change a valid usage reading.
use super::{auth::Credential, rpc::Server, usage::validate_user};
use crate::online::{self, Response};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Deserialize)]
struct Status {
    plan_type: String,
    active_until: Option<String>,
    is_active: bool,
    will_renew: Option<bool>,
    is_delinquent: Option<bool>,
    #[serde(alias = "accountId")]
    account_id: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Subscription {
    plan: String,
    valid_until: Option<DateTime<Utc>>,
    active: bool,
    will_renew: Option<bool>,
    delinquent: Option<bool>,
    checked_at: DateTime<Utc>,
}
pub type Check = Result<Subscription, &'static str>;
impl Subscription {
    pub(crate) fn inactive(&self) -> bool {
        !self.active
    }
    pub(crate) fn fresh_at(&self, now: DateTime<Utc>) -> bool {
        let age = now.signed_duration_since(self.checked_at);
        age >= chrono::Duration::minutes(-1) && age <= chrono::Duration::minutes(15)
    }
    pub(crate) fn expired_at(&self, now: DateTime<Utc>) -> bool {
        self.valid_until.is_some_and(|d| d <= now)
    }
}

fn parse(response: Response, workspace: &str) -> Check {
    match response.code {
        200 => (),
        401 => return Err("signin"),
        403 => return Err("forbidden"),
        429 => return Err("rateLimited"),
        _ => return Err("unavailable"),
    }
    let raw: Status = serde_json::from_slice(&response.bytes).map_err(|_| "invalid")?;
    if raw.account_id.is_some_and(|id| id != workspace) {
        return Err("mismatch");
    }
    let plan = raw.plan_type.trim();
    if plan.is_empty()
        || plan.len() > 64
        || !plan
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        return Err("invalid");
    }
    let valid_until = raw
        .active_until
        .map(|s| s.parse::<DateTime<Utc>>())
        .transpose()
        .map_err(|_| "invalid")?;
    if raw.is_active && !plan.eq_ignore_ascii_case("free") && valid_until.is_none() {
        return Err("invalid");
    }
    Ok(Subscription {
        plan: plan.to_owned(),
        valid_until,
        active: raw.is_active,
        will_renew: raw.will_renew,
        delinquent: raw.is_delinquent,
        checked_at: Utc::now(),
    })
}

fn read(
    home: &Path,
    live: &Path,
    key: &str,
    active: bool,
    mut fetch: impl FnMut(&str, &str) -> anyhow::Result<Response>,
    renew: impl FnOnce(&Credential) -> anyhow::Result<()>,
) -> Check {
    let checked = || {
        let id = Credential::read(home).map_err(|_| "signin")?;
        if id.key != key
            || (active && home != live)
            || (!active
                && (home == live
                    || Credential::optional(live)
                        .map_err(|_| "mismatch")?
                        .is_some_and(|running| running.key == key)))
        {
            return Err("mismatch");
        }
        Ok(id)
    };
    let before = checked()?;
    let mut query = |id: &Credential| {
        let token = id.subscription_access().map_err(|_| "signin")?;
        let response = fetch(&id.workspace, &token).map_err(|_| "unavailable")?;
        parse(response, &id.workspace)
    };
    let mut result = query(&before);
    if matches!(result, Err("signin")) && !active {
        // Never ask a second CLI to renew a grant currently used by Desktop.
        // Detect an external sign-in or a concurrently rotated copy first.
        let saved = checked()?;
        if saved.verify(home).is_err() {
            return Err("mismatch");
        }
        if before.verify(home).is_ok() {
            renew(&saved).map_err(|_| "signin")?;
        }
        let next = checked()?;
        result = query(&next);
    }
    checked()?;
    result
}

pub fn check(home: &Path, live: &Path, key: &str, active: bool) -> Check {
    read(home, live, key, active, online::subscription, |id| {
        let mut cli = Server::new(home)?;
        let account = cli.renew_inactive()?;
        validate_user(id, &account)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codex::{fixture, tempdir};
    use std::cell::Cell;
    fn response(code: u16, body: &str) -> Response {
        Response {
            code,
            bytes: body.as_bytes().to_vec(),
        }
    }
    const PAID: &str = r#"{"plan_type":"plus","active_until":"2027-08-01T10:00:00+02:00","is_active":true,"will_renew":false,"is_delinquent":true,"account_id":"workspace","other_key":"never share"}"#;
    #[test]
    fn renewal_is_tristate_and_output_is_allowlisted() {
        let data = serde_json::to_value(parse(response(200, PAID), "workspace").unwrap()).unwrap();
        assert_eq!(data["validUntil"], "2027-08-01T08:00:00Z");
        assert_eq!(data["willRenew"], false);
        assert_eq!(data["delinquent"], true);
        assert!(!data.to_string().contains("never share"));
        assert!(!data.to_string().contains("workspace"));
        assert_eq!(
            parse(response(200, PAID), "different").err(),
            Some("mismatch")
        );
        let free = parse(
            response(200, r#"{"plan_type":"free","is_active":true}"#),
            "x",
        )
        .unwrap();
        assert!(
            free.will_renew.is_none() && free.delinquent.is_none() && free.valid_until.is_none()
        );
        for body in [
            r#"{"plan_type":"pro","is_active":true}"#,
            r#"{"plan_type":"<bad>","is_active":false}"#,
            r#"{"plan_type":"free","is_active":true,"active_until":"unknown"}"#,
            r#"{"plan_type":"free","is_active":true,"is_active":false}"#,
        ] {
            assert_eq!(parse(response(200, body), "x").err(), Some("invalid"));
        }
        for (code, want) in [
            (301, "unavailable"),
            (403, "forbidden"),
            (401, "signin"),
            (429, "rateLimited"),
            (500, "unavailable"),
        ] {
            assert_eq!(parse(response(code, PAID), "workspace").err(), Some(want));
        }
    }
    #[test]
    fn retry_is_once_for_inactive_only_and_requires_unchanged_identity() {
        let temp = tempdir().unwrap();
        let profile = temp.path().join("saved");
        let live = temp.path().join("live");
        fixture(&profile, "bob", "workspace", "one", 1);
        fixture(&live, "sue", "workspace", "independent", 1);
        let key = Credential::read(&profile).unwrap().key;
        let n = Cell::new(0);
        let result = read(
            &profile,
            &live,
            &key,
            false,
            |workspace, _| {
                assert_eq!(workspace, "workspace");
                n.set(n.get() + 1);
                Ok(response(if n.get() == 1 { 401 } else { 200 }, PAID))
            },
            |_| {
                fixture(&profile, "bob", "workspace", "two", 2);
                Ok(())
            },
        );
        assert!(result.is_ok());
        assert_eq!(n.get(), 2);
        assert_eq!(
            read(
                &profile,
                &profile,
                &key,
                true,
                |_, _| Ok(response(401, "")),
                |_| panic!()
            )
            .err(),
            Some("signin")
        );
        assert_eq!(
            read(
                &profile,
                &live,
                &key,
                false,
                |_, _| Ok(response(401, "")),
                |_| {
                    fixture(&profile, "someone_else", "workspace", "three", 3);
                    Ok(())
                }
            )
            .err(),
            Some("mismatch")
        );
        assert_eq!(
            read(&profile, &live, &key, false, |_, _| panic!(), |_| panic!()).err(),
            Some("mismatch")
        );
        fixture(&profile, "sue", "workspace", "independent", 1);
        let same = Credential::read(&profile).unwrap().key;
        assert_eq!(
            read(&profile, &live, &same, false, |_, _| panic!(), |_| panic!()).err(),
            Some("mismatch")
        );
    }
}
