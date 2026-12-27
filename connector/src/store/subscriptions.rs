use super::*;
use chrono::Duration;

impl Store {
    pub(super) fn subscription(&self, db: &mut Index, id: Uuid, manual: bool) -> Result<()> {
        ensure!(
            db.settings.live_billing,
            "Enable live subscription checks in Settings first."
        );
        let idx = db.pos(id)?;
        self.read_subscription(&mut db.accounts[idx], db.security.encrypted, manual)
    }
    pub(super) fn read_subscription(
        &self,
        account: &mut Account,
        encrypted: bool,
        manual: bool,
    ) -> Result<()> {
        ensure!(
            account.provider == Provider::Codex,
            "Subscription checks are only available for Codex."
        );
        let now = Utc::now();
        if !manual
            && account.billing_attempt.is_some_and(|last| {
                let age = now.signed_duration_since(last);
                age >= Duration::zero() && age < Duration::minutes(15)
            })
        {
            return Ok(());
        }
        if manual
            && account.billing_attempt.is_some_and(|last| {
                let age = now.signed_duration_since(last);
                let seconds = if account.subscription_error.as_deref() == Some("rateLimited") {
                    900
                } else {
                    10
                };
                age >= Duration::zero() && age < Duration::seconds(seconds)
            })
        {
            bail!("A subscription check just ran. Wait before trying again.")
        }
        let saved = if account.active {
            None
        } else {
            Some(self.working(account, encrypted)?)
        };
        let home = saved
            .as_ref()
            .map_or(self.active.as_path(), vault::Working::path);
        let result = codex::billing::check(home, &self.active, &account.key, account.active);
        if let Some(s) = saved {
            s.sync()?;
        }
        account.record_billing(result, now);
        Ok(())
    }
}

impl Account {
    fn record_billing(&mut self, result: codex::billing::Check, now: chrono::DateTime<Utc>) {
        self.billing_attempt = Some(now);
        match result {
            Ok(info) => {
                self.subscription = Some(info);
                self.subscription_error = None;
            }
            Err(code) => self.subscription_error = Some(code.into()),
        }
    }
    pub(super) fn clear_billing(&mut self) {
        self.billing_attempt = None;
        self.subscription = None;
        self.subscription_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subscription_fallback_has_separate_error_and_retains_quota() {
        let mut account = Account::new(
            Uuid::new_v4(),
            Provider::Codex,
            &json!({"email":"a@example.test","key":"fake","validUntil":"2026-02-01T10:01:02Z"}),
        )
        .unwrap();
        let now = Utc::now();
        let valid = json!({"plan":"pro","validUntil":"2027-01-10T12:12:12Z","active":true,"willRenew":true,"delinquent":false,"checkedAt":now});
        account.usage = Some(json!({"weekly":87}));
        account.record_billing(Ok(serde_json::from_value(valid.clone()).unwrap()), now);
        account.record_billing(Err("forbidden"), now);
        assert_eq!(account.view()["subscription"], valid);
        assert_eq!(account.view()["subscriptionError"], "forbidden");
        assert_eq!(account.view()["usage"]["weekly"], 87);
        assert_eq!(account.view()["error"], Value::Null);
        account.clear_billing();
        assert!(account.view()["subscription"].is_null());
        assert!(account.view()["validUntil"].is_string());
    }
}
