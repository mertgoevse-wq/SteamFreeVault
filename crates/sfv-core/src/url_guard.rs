use url::Url;

use crate::error::CoreError;

const ALLOWED_HTTPS_HOSTS: &[&str] = &[
    "store.steampowered.com",
    "steamcommunity.com",
    "www.gamerpower.com",
    "gamerpower.com",
    "isthereanydeal.com",
    "steamdb.info",
    "github.com",
];

/// Validates external URLs against strict scheme, host, and path rules.
/// Rejects `steam://install/`, `steam://run/`, `javascript:`, `file:`, and `http://`.
pub fn validate_external_url(raw: &str) -> Result<String, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err(CoreError::InvalidExternalUrl(
            "URL must be between 1 and 2048 characters".to_string(),
        ));
    }

    if let Some(rest) = trimmed.strip_prefix("steam://") {
        if let Some(app_id) = rest.strip_prefix("store/") {
            if !app_id.is_empty() && app_id.chars().all(|c| c.is_ascii_digit()) {
                return Ok(format!("steam://store/{app_id}"));
            }
        }
        return Err(CoreError::InvalidExternalUrl(
            "only steam://store/<app_id> is permitted".to_string(),
        ));
    }

    let parsed =
        Url::parse(trimmed).map_err(|err| CoreError::InvalidExternalUrl(err.to_string()))?;

    if parsed.scheme() != "https" {
        return Err(CoreError::InvalidExternalUrl(
            "only https:// or steam://store/ URLs are permitted".to_string(),
        ));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(CoreError::InvalidExternalUrl(
            "embedded credentials are not allowed in URLs".to_string(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| CoreError::InvalidExternalUrl("missing host".to_string()))?
        .to_ascii_lowercase();

    if !ALLOWED_HTTPS_HOSTS.contains(&host.as_str()) {
        return Err(CoreError::InvalidExternalUrl(format!(
            "host '{host}' is not on the allowlist"
        )));
    }

    if parsed.path().contains("..") {
        return Err(CoreError::InvalidExternalUrl(
            "path traversal segments are not allowed".to_string(),
        ));
    }

    if host == "store.steampowered.com" && !is_valid_steam_store_path(parsed.path()) {
        return Err(CoreError::InvalidExternalUrl(format!(
            "disallowed Steam store path: {}",
            parsed.path()
        )));
    }

    Ok(parsed.to_string())
}

fn is_valid_steam_store_path(path: &str) -> bool {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        ["app" | "sub" | "bundle", id, ..] => {
            !id.is_empty() && id.chars().all(|c| c.is_ascii_digit())
        }
        ["account", "licenses"] => true,
        _ => false,
    }
}

/// Validates user-configured HTTPS feed URLs against SSRF targets.
pub fn validate_feed_url(raw: &str) -> Result<Url, CoreError> {
    let parsed =
        Url::parse(raw.trim()).map_err(|err| CoreError::InvalidExternalUrl(err.to_string()))?;
    if parsed.scheme() != "https" {
        return Err(CoreError::InvalidExternalUrl(
            "feed URL must use https://".to_string(),
        ));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| CoreError::InvalidExternalUrl("feed URL missing host".to_string()))?
        .to_ascii_lowercase();
    if host == "localhost"
        || host == "127.0.0.1"
        || host.trim_start_matches('[').trim_end_matches(']') == "::1"
        || std::path::Path::new(&host)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("local"))
    {
        return Err(CoreError::InvalidExternalUrl(
            "local or loopback feed hosts are blocked".to_string(),
        ));
    }
    if let Ok(ip) = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::IpAddr>()
    {
        let is_blocked = match ip {
            std::net::IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
        if is_blocked {
            return Err(CoreError::InvalidExternalUrl(
                "private network IP addresses are blocked for feeds".to_string(),
            ));
        }
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_valid_steam_store_and_steam_protocol_store_links() {
        assert!(
            validate_external_url("https://store.steampowered.com/app/730/CounterStrike_2/")
                .is_ok()
        );
        assert!(validate_external_url("https://store.steampowered.com/sub/12345/").is_ok());
        assert!(validate_external_url("https://store.steampowered.com/bundle/999/").is_ok());
        assert_eq!(
            validate_external_url("steam://store/440").unwrap(),
            "steam://store/440"
        );
    }

    #[test]
    fn rejects_install_run_javascript_http_and_phishing_urls() {
        assert!(validate_external_url("steam://install/730").is_err());
        assert!(validate_external_url("steam://run/730").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("http://store.steampowered.com/app/730/").is_err());
        assert!(
            validate_external_url("https://store.steampowered.com.evil.example/app/730/").is_err()
        );
        assert!(
            validate_external_url("https://user:pass@store.steampowered.com/app/730/").is_err()
        );
        assert!(
            validate_external_url("https://store.steampowered.com/checkout/addfreelicense/1")
                .is_err()
        );
    }

    #[test]
    fn accepts_https_feed_urls_with_host_and_path() {
        assert!(validate_feed_url("https://example.com/feed.xml").is_ok());
        assert!(validate_feed_url("  https://gamerpower.com/api/giveaways  ").is_ok());
        assert_eq!(
            validate_feed_url("https://feeds.example.org/rss?tag=free")
                .unwrap()
                .as_str(),
            "https://feeds.example.org/rss?tag=free"
        );
    }

    #[test]
    fn rejects_feed_urls_with_non_https_scheme() {
        assert!(validate_feed_url("http://example.com/feed.xml").is_err());
        assert!(validate_feed_url("ftp://example.com/feed.xml").is_err());
        assert!(validate_feed_url("file:///etc/passwd").is_err());
        assert!(validate_feed_url("not a url").is_err());
    }

    #[test]
    fn rejects_loopback_local_and_private_feed_hosts() {
        assert!(validate_feed_url("https://localhost/feed.xml").is_err());
        assert!(validate_feed_url("https://127.0.0.1/feed.xml").is_err());
        assert!(validate_feed_url("https://[::1]/feed.xml").is_err());
        assert!(validate_feed_url("https://printer.local/feed.xml").is_err());
        assert!(validate_feed_url("https://10.0.0.5/feed.xml").is_err());
        assert!(validate_feed_url("https://192.168.1.20/feed.xml").is_err());
        assert!(validate_feed_url("https://169.254.10.1/feed.xml").is_err());
    }
}
