//! Bounded, local history. Deliberately excludes account names, provider
//! responses, credential identifiers, raw errors and billing information.
use super::*;
use chrono::DateTime;
use std::collections::HashSet;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct History {
    samples: Vec<Sample>,
    switches: Vec<Transition>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Sample {
    at: DateTime<Utc>,
    id: Uuid,
    five: Option<f64>,
    weekly: Option<f64>,
    thirty: Option<f64>,
    reset_five: Option<DateTime<Utc>>,
    reset_weekly: Option<DateTime<Utc>>,
    reset_thirty: Option<DateTime<Utc>>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Transition {
    at: DateTime<Utc>,
    id: Uuid,
    ms: u64,
}
fn sample(a: &Account) -> Option<Sample> {
    if a.error.is_some() {
        return None;
    }
    let data = a.usage.as_ref()?;
    let at = a.updated_at.as_deref()?.parse().ok()?;
    let number = |k: &str| data[k].as_f64().filter(|v| (0.0..=100.0).contains(v));
    let date = |k: &str| {
        data[k]
            .as_str()
            .and_then(|v| v.parse::<DateTime<Utc>>().ok())
    };
    let item = Sample {
        at,
        id: a.id,
        five: number("five"),
        weekly: number("weekly"),
        thirty: number("thirty"),
        reset_five: date("resetFive"),
        reset_weekly: date("resetWeekly"),
        reset_thirty: date("resetThirty"),
    };
    (item.five.is_some() || item.weekly.is_some() || item.thirty.is_some()).then_some(item)
}
impl History {
    fn prune(&mut self, db: &Index) {
        let ids: HashSet<_> = db.accounts.iter().map(|a| a.id).collect();
        let now = Utc::now();
        let mut seen = HashSet::new();
        self.samples.sort_by_key(|s| std::cmp::Reverse(s.at));
        self.samples.retain(|s| {
            let age = (now - s.at).num_seconds();
            let stride = match age {
                -60..=86400 => 300,
                86401..=604800 => 3600,
                604801..=2678400 => 21600,
                2678401..=7776000 => 86400,
                _ => return false,
            };
            ids.contains(&s.id) && seen.insert((s.id, stride, s.at.timestamp() / stride))
        });
        self.samples.truncate(3100);
        self.samples.reverse();
        self.switches
            .retain(|s| ids.contains(&s.id) && (now - s.at).num_days() < 90);
        if self.switches.len() > 300 {
            self.switches.drain(..self.switches.len() - 300);
        }
    }
}
impl Store {
    fn history_data(&self) -> Result<History> {
        let file = self.root.join("history.json");
        platform::reject_links(&file)?;
        if !file.try_exists()? {
            return Ok(History::default());
        }
        ensure!(
            file.is_file() && file.metadata()?.len() < 960000,
            "Usage history is too large."
        );
        Ok(serde_json::from_slice(&fs::read(file)?)?)
    }
    pub(super) fn history_view(&self, db: &Index) -> Result<Value> {
        let mut h = self.history_data()?;
        h.prune(db);
        Ok(json!({"history":h}))
    }
    pub(super) fn record(
        &self,
        db: &Index,
        switch: Option<(Uuid, u128)>,
        migrate: Option<(Uuid, Uuid)>,
    ) -> Result<()> {
        let mut h = self.history_data()?;
        if let Some((old, new)) = migrate {
            for row in &mut h.samples {
                if row.id == old {
                    row.id = new;
                }
            }
            for row in &mut h.switches {
                if row.id == old {
                    row.id = new;
                }
            }
        }
        h.samples.extend(db.accounts.iter().filter_map(sample));
        if let Some((id, ms)) = switch {
            h.switches.push(Transition {
                id,
                ms: ms.min(u128::from(u64::MAX)) as u64,
                at: Utc::now(),
            });
        }
        h.prune(db);
        let bytes = serde_json::to_vec(&h)?;
        ensure!(bytes.len() < 950000, "Usage history is too large.");
        platform::atomic_write(&self.root.join("history.json"), &bytes)
    }
    pub(super) fn automatic_allowed(&self, db: &Index, id: Uuid) -> Result<()> {
        ensure!(
            db.settings.auto_switch && db.settings.monitor,
            "Automatic switching is off."
        );
        let now = Utc::now();
        let recent = |a: &Account| {
            if a.subscription_error.as_deref() == Some("mismatch") {
                return false;
            }
            let valid_until = a
                .usage
                .as_ref()
                .and_then(|u| u.get("validUntil"))
                .map(|t| t.as_str())
                .unwrap_or(a.valid_until.as_deref());
            if let Some(subscription) = a.subscription.as_ref()
                && subscription.inactive()
            {
                return false;
            }
            let expired = if let Some(subscription) = a
                .subscription
                .as_ref()
                .filter(|s| a.subscription_error.is_none() && s.fresh_at(now))
            {
                subscription.expired_at(now)
            } else {
                valid_until.is_some_and(|v| !v.parse::<DateTime<Utc>>().is_ok_and(|d| d > now))
            };
            if expired {
                return false;
            }
            a.updated_at
                .as_deref()
                .and_then(|s| s.parse::<DateTime<Utc>>().ok())
                .is_some_and(|d| (0..=600).contains(&(now - d).num_seconds()))
        };
        let active = db
            .accounts
            .iter()
            .find(|a| a.provider == Provider::Codex && a.active)
            .context("Save the current login first.")?;
        let target = &db.accounts[db.pos(id)?];
        let current = sample(active).context("No fresh usage for the current profile.")?;
        let candidate = sample(target).context("The target needs fresh limits.")?;
        let viable = |s: &Sample| {
            [s.reset_five, s.reset_weekly, s.reset_thirty]
                .into_iter()
                .flatten()
                .all(|t| t > now)
        };
        ensure!(
            target.provider == Provider::Codex
                && !target.active
                && recent(active)
                && recent(target)
                && viable(&current)
                && viable(&candidate),
            "Recheck the current and target usage before switching."
        );
        ensure!(
            [current.five, current.weekly, current.thirty]
                .into_iter()
                .flatten()
                .any(|n| n == 0.0)
                && [candidate.five, candidate.weekly, candidate.thirty]
                    .into_iter()
                    .flatten()
                    .all(|n| n > 0.0),
            "No automatic switch is needed."
        );
        if let Some(last) = self.history_data()?.switches.last() {
            ensure!(
                (now - last.at).num_seconds() >= 900,
                "Automatic switching is cooling down."
            )
        }
        Ok(())
    }
}
