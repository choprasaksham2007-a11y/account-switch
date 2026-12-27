//! Fixed read-only HTTPS requests. No URL or HTTP header is accepted from the UI.
//! Native OS trust, no cookies, no redirects and no forwarding of transport diagnostics.
use anyhow::{Result, bail, ensure};
use std::{io::Read, sync::OnceLock, time::Duration};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub(crate) const RELEASES: &str = "https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/latest";
const LATEST: &str = "https://api.github.com/repos/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/latest";
const SUBSCRIPTION: &str = "https://chatgpt.com/backend-api/subscriptions?account_id=";
const USAGE: &str = "https://chatgpt.com/backend-api/wham/usage";
const MAX: u64 = 1_048_576;

pub(crate) struct Response {
    pub code: u16,
    pub bytes: Vec<u8>,
}

fn client() -> ureq::Agent {
    https_client(15, 1)
}

fn https_client(timeout: u64, idle: usize) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .https_only(true)
        .proxy(None)
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .max_idle_connections(idle)
        .max_idle_connections_per_host(idle)
        .max_idle_age(Duration::from_secs(55))
        .timeout_global(Some(Duration::from_secs(timeout)))
        .user_agent(concat!("account-switch/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}
fn read(mut response: ureq::http::Response<ureq::Body>) -> Result<Response> {
    let code = response.status().as_u16();
    let mut bytes = Vec::new();
    if code == 200 {
        response
            .body_mut()
            .as_reader()
            .take(MAX + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| anyhow::anyhow!("Network response incomplete."))?;
        ensure!(bytes.len() as u64 <= MAX, "Network response too large.");
    }
    Ok(Response { code, bytes })
}

fn authenticated(
    agent: &ureq::Agent,
    endpoint: Endpoint,
    workspace: &str,
    access: &str,
) -> Result<Response> {
    ensure!(
        valid_workspace(workspace) && valid_token(access),
        "Invalid Codex sign-in."
    );
    let value = zeroize::Zeroizing::new(format!("Bearer {access}"));
    let mut authorization = ureq::http::HeaderValue::from_str(&value)
        .map_err(|_| anyhow::anyhow!("Invalid Codex sign-in."))?;
    authorization.set_sensitive(true);
    let request = match endpoint {
        Endpoint::Usage => agent.get(USAGE).header("Cache-Control", "no-cache"),
        Endpoint::Subscription => agent.get(format!("{SUBSCRIPTION}{workspace}")),
    };
    let response = request
        .header("Accept", "application/json")
        .header("ChatGPT-Account-ID", workspace)
        .header("OpenAI-Beta", "codex-1")
        .header("Originator", "account-switch")
        .header("Authorization", authorization)
        .call()
        .map_err(|_| anyhow::anyhow!("Could not contact the Codex service."))?;
    read(response)
}
enum Endpoint {
    Usage,
    Subscription,
}

pub(crate) fn subscription(workspace: &str, access: &str) -> Result<Response> {
    authenticated(&client(), Endpoint::Subscription, workspace, access)
}

/// A connection may be reused, never an authorization header or a reading.
/// Cookies are disabled at compile time. No user-controlled origin or redirect.
pub(crate) fn usage(workspace: &str, access: &str) -> Result<Response> {
    static CLIENT: OnceLock<ureq::Agent> = OnceLock::new();
    let agent = CLIENT.get_or_init(|| https_client(7, 5));
    authenticated(agent, Endpoint::Usage, workspace, access)
}
fn valid_workspace(s: &str) -> bool {
    (1..=160).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}
fn valid_token(s: &str) -> bool {
    (1..=32768).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_graphic())
}

fn version(value: &str) -> Option<[u32; 3]> {
    let version = value.strip_prefix('v').unwrap_or(value);
    let mut numbers = version.split('.');
    let mut parts = [0; 3];
    for part in &mut parts {
        let number = numbers.next()?;
        if number.is_empty()
            || !number.bytes().all(|n| n.is_ascii_digit())
            || (number.len() > 1 && number.starts_with('0'))
        {
            return None;
        }
        *part = number.parse().ok()?;
    }
    numbers.next().is_none().then_some(parts)
}
fn release_info(bytes: &[u8], current: &str) -> Result<serde_json::Value> {
    let body: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|_| anyhow::anyhow!("Invalid release information."))?;
    let tag = body["tag_name"].as_str().unwrap_or_default();
    let Some(latest) = version(tag) else {
        bail!("Invalid release version.")
    };
    ensure!(
        body["draft"] == false && body["prerelease"] == false && tag.starts_with('v'),
        "Release not available."
    );
    Ok(
        serde_json::json!({"version":&tag[1..],"newer":Some(latest)>version(current),
       "checkedAt":chrono::Utc::now().to_rfc3339()}),
    )
}

pub(crate) fn latest() -> Result<serde_json::Value> {
    let response = client()
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| anyhow::anyhow!("Could not check GitHub releases."))?;
    let result = read(response)?;
    ensure!(
        result.code == 200,
        "GitHub release information is unavailable. Try again later."
    );
    release_info(&result.bytes, crate::store::VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_url_or_header_injection() {
        for x in ["", "a&query=bad", "/", "a%20", "a\nb", "?x=1", "a b", "a@b"] {
            assert!(!valid_workspace(x));
        }
        for x in ["", "a\r\nTest: bad", "x y", "\0"] {
            assert!(!valid_token(x));
        }
        assert!(valid_workspace("abc-123") && valid_token("opaque.access"));
        // Native TLS must be configured explicitly, even on a no-default-features build.
        let _ = client();
    }
    #[test]
    fn only_stable_versions_no_remote_urls_or_commands() {
        for tag in [
            "v0.5.0",
            "v0.10.1",
            "v0.4.0",
            "v0.3.9",
            "v1.0.0",
            "v0.4",
            "v0.7.5-beta",
            "v02.2.0",
            "v1.2.3.4",
            "https://example.invalid",
            "0.5.0",
        ] {
            let data = serde_json::json!({"tag_name":tag,"draft":false,"prerelease":false,"browser_download_url":"ignore"});
            let result = release_info(data.to_string().as_bytes(), "0.4.0");
            match tag {
                "v0.5.0" | "v0.10.1" | "v1.0.0" => assert_eq!(result.unwrap()["newer"], true),
                "v0.4.0" | "v0.3.9" => assert_eq!(result.unwrap()["newer"], false),
                _ => assert!(result.is_err()),
            }
        }
        assert!(
            release_info(
                br#"{"tag_name":"v1.0.0","draft":false,"prerelease":true}"#,
                "0.4.0"
            )
            .is_err()
        );
    }
}
