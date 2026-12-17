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
    "store-site-backend-static.ak.epicgames.com",
    "epicgames.com",
    "store.epicgames.com",
    "catalog.gog.com",
    "gog.com",
    "www.gog.com",
    "itch.io",
    "www.itch.io",
    "gaming.amazon.com",
    "amazon.com",
    "www.amazon.com",
    "indiegala.com",
    "www.indiegala.com",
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

/// Returns `true` for hostnames that only resolve inside a local network.
///
/// The caller passes an ASCII-lowercased host without IPv6 brackets, so the
/// label comparison below is exact. Matching on the trailing labels keeps this
/// a suffix test without the shape of a file-extension comparison.
fn is_internal_feed_host(host: &str) -> bool {
    let mut labels = host.rsplit('.');
    matches!(
        (labels.next(), labels.next()),
        (Some("localhost" | "local" | "internal"), _) | (Some("arpa"), Some("home"))
    )
}

/// Validates user-configured HTTPS feed URLs against SSRF targets.
///
/// This is a purely lexical check: it cannot know where a hostname resolves.
/// Callers that actually fetch a feed must additionally resolve the host and
/// reject blocked addresses ([`is_blocked_feed_ip`]) after resolution to close
/// the DNS-rebinding gap; see `sfv_providers::http::GuardedResolver`.
pub fn validate_feed_url(raw: &str) -> Result<Url, CoreError> {
    let parsed =
        Url::parse(raw.trim()).map_err(|err| CoreError::InvalidExternalUrl(err.to_string()))?;
    if parsed.scheme() != "https" {
        return Err(CoreError::InvalidExternalUrl(
            "feed URL must use https://".to_string(),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(CoreError::InvalidExternalUrl(
            "embedded credentials are not allowed in feed URLs".to_string(),
        ));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| CoreError::InvalidExternalUrl("feed URL missing host".to_string()))?
        .to_ascii_lowercase();
    let bare_host = host.trim_start_matches('[').trim_end_matches(']');
    if is_internal_feed_host(bare_host) {
        return Err(CoreError::InvalidExternalUrl(
            "local or loopback feed hosts are blocked".to_string(),
        ));
    }
    if let Ok(ip) = bare_host.parse::<std::net::IpAddr>() {
        if is_blocked_feed_ip(ip) {
            return Err(CoreError::InvalidExternalUrl(
                "private network IP addresses are blocked for feeds".to_string(),
            ));
        }
    }
    Ok(parsed)
}

/// Returns `true` for IP addresses a user-configured feed must never reach.
///
/// Covers loopback, private, link-local, carrier-grade NAT, unspecified,
/// multicast, broadcast, and reserved IPv4 space. IPv6 is denied by default:
/// only global unicast space (`2000::/3`) is reachable for a feed, minus the
/// special-use blocks inside it (Teredo `2001::/32`, benchmarking
/// `2001:2::/48`, ORCHID `2001:10::/28` and `2001:20::/28`, documentation
/// `2001:db8::/32`, 6to4 `2002::/16`, documentation `3fff::/20`, and segment
/// routing `5f00::/16`). Addresses in any transition prefix that embeds an
/// IPv4 address ([`embedded_ipv4`]) are additionally blocked whenever the
/// embedded address itself would be blocked, so a NAT64 line to
/// `169.254.169.254` cannot slip through.
#[must_use]
pub fn is_blocked_feed_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_documentation()
                // 0.0.0.0/8 "this network"
                || octets[0] == 0
                // 100.64.0.0/10 carrier-grade NAT
                || (octets[0] == 100 && (64..128).contains(&octets[1]))
                // 192.0.0.0/24 IETF protocol assignments
                || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
                // 198.18.0.0/15 benchmarking
                || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
                // 240.0.0.0/4 reserved (broadcast already covered above)
                || octets[0] >= 240
        }
        std::net::IpAddr::V6(v6) => {
            if let Some(v4) = embedded_ipv4(v6) {
                if is_blocked_feed_ip(std::net::IpAddr::V4(v4)) {
                    return true;
                }
            }
            let segments = v6.segments();
            // Deny by default: only global unicast (2000::/3) may be reached.
            // This already rejects ::1, ::, fc00::/7, fe80::/10, and ff00::/8.
            if (segments[0] & 0xe000) != 0x2000 {
                return true;
            }
            if segments[0] == 0x2001
                && (
                    // 2001::/23 IETF protocol assignments, which carries
                    // Teredo 2001::/32 and benchmarking 2001:2::/48
                    segments[1] < 0x0200
                    // 2001:10::/28 and 2001:20::/28 ORCHID
                    || (segments[1] & 0xfff0) == 0x0010
                    || (segments[1] & 0xfff0) == 0x0020
                    // 2001:db8::/32 documentation
                    || segments[1] == 0x0db8
                )
            {
                return true;
            }
            // 3fff::/20 documentation, 5f00::/16 segment routing
            (segments[0] & 0xfff0) == 0x3ff0 || segments[0] == 0x5f00
        }
    }
}

/// Extracts the IPv4 address carried by an IPv6 transition or special-use form.
///
/// Returns `None` for native IPv6 addresses. Recognised forms:
///
/// - `::a.b.c.d` (IPv4-compatible), where the first six segments are zero
/// - `::ffff:a.b.c.d` (IPv4-mapped)
/// - `64:ff9b::/96` and `64:ff9b:1::/48` (NAT64), IPv4 in the last two segments
/// - `2002::/16` (6to4), IPv4 in segments 1 and 2
fn embedded_ipv4(v6: std::net::Ipv6Addr) -> Option<std::net::Ipv4Addr> {
    let segments = v6.segments();
    let octets = v6.octets();
    let from_last_two = || std::net::Ipv4Addr::new(octets[12], octets[13], octets[14], octets[15]);
    if segments[0] == 0
        && segments[1] == 0
        && segments[2] == 0
        && segments[3] == 0
        && segments[4] == 0
        && (segments[5] == 0 || segments[5] == 0xffff)
    {
        return Some(from_last_two());
    }
    // 2002::/16 6to4
    if segments[0] == 0x2002 {
        return Some(std::net::Ipv4Addr::new(
            (segments[1] >> 8) as u8,
            segments[1] as u8,
            (segments[2] >> 8) as u8,
            segments[2] as u8,
        ));
    }
    // 64:ff9b::/96 NAT64 well-known prefix
    if segments[0] == 0x0064
        && segments[1] == 0xff9b
        && segments[2] == 0
        && segments[3] == 0
        && segments[4] == 0
        && segments[5] == 0
    {
        return Some(from_last_two());
    }
    // 64:ff9b:1::/48 local-use NAT64
    if segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2] == 1 {
        return Some(from_last_two());
    }
    None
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

    #[test]
    fn rejects_feed_urls_on_reserved_and_mapped_addresses() {
        // IPv4: unspecified network, CGNAT, multicast, broadcast, reserved.
        assert!(validate_feed_url("https://0.0.0.0/feed.xml").is_err());
        assert!(validate_feed_url("https://0.1.2.3/feed.xml").is_err());
        assert!(validate_feed_url("https://100.64.0.1/feed.xml").is_err());
        assert!(validate_feed_url("https://100.127.255.254/feed.xml").is_err());
        assert!(validate_feed_url("https://224.0.0.1/feed.xml").is_err());
        assert!(validate_feed_url("https://255.255.255.255/feed.xml").is_err());
        assert!(validate_feed_url("https://240.0.0.1/feed.xml").is_err());
        // IPv4 addresses embedded in IPv6 forms.
        assert!(validate_feed_url("https://[::ffff:127.0.0.1]/feed.xml").is_err());
        assert!(validate_feed_url("https://[::ffff:169.254.1.1]/feed.xml").is_err());
        assert!(validate_feed_url("https://[::ffff:10.0.0.5]/feed.xml").is_err());
        assert!(validate_feed_url("https://[2002:7f00:1::]/feed.xml").is_err());
        // IPv6 multicast, unique-local, and link-local.
        assert!(validate_feed_url("https://[ff02::1]/feed.xml").is_err());
        assert!(validate_feed_url("https://[fd00::1]/feed.xml").is_err());
        assert!(validate_feed_url("https://[fe80::1]/feed.xml").is_err());
    }

    #[test]
    fn rejects_internal_dns_suffix_feed_hosts() {
        assert!(validate_feed_url("https://vault.localhost/feed.xml").is_err());
        assert!(validate_feed_url("https://metadata.internal/feed.xml").is_err());
        assert!(validate_feed_url("https://router.home.arpa/feed.xml").is_err());
    }

    #[test]
    fn rejects_ipv6_transition_and_special_use_addresses() {
        for url in [
            // NAT64 well-known prefix and local-use NAT64.
            "https://[64:ff9b::a00:1]/feed.xml",
            "https://[64:ff9b:1::a00:1]/feed.xml",
            // IPv4-compatible and IPv4-mapped forms.
            "https://[::a00:1]/feed.xml",
            "https://[::ffff:a00:1]/feed.xml",
            // 6to4 and Teredo transition space.
            "https://[2002:a00:1::]/feed.xml",
            "https://[2001::a00:1]/feed.xml",
            // Special-use prefixes that are not global unicast.
            "https://[fec0::1]/feed.xml",
            "https://[100::1]/feed.xml",
            "https://[2001:db8::1]/feed.xml",
            "https://[2001:2::1]/feed.xml",
            "https://[3fff::1]/feed.xml",
        ] {
            assert!(validate_feed_url(url).is_err(), "{url} must be rejected");
        }
    }

    #[test]
    fn classifies_ipv6_prefixes_that_embed_blocked_ipv4() {
        // Each transition prefix family must stay blocked for every embedded
        // address a cloud metadata service or a LAN service could use.
        for embedded in ["10.0.0.5", "192.168.1.20", "169.254.169.254", "127.0.0.1"] {
            let v4: std::net::Ipv4Addr = embedded.parse().expect("test literal must parse");
            let [a, b, c, d] = v4.octets();
            let high = u16::from(a) << 8 | u16::from(b);
            let low = u16::from(c) << 8 | u16::from(d);
            let forms = [
                format!("::ffff:{embedded}"),
                format!("::{high:x}:{low:x}"),
                format!("64:ff9b::{high:x}:{low:x}"),
                format!("64:ff9b:1::{high:x}:{low:x}"),
                format!("2002:{high:x}:{low:x}::"),
            ];
            for form in forms {
                let ip: std::net::IpAddr = form.parse().expect("test literal must parse");
                assert!(is_blocked_feed_ip(ip), "{form} must be blocked");
            }
        }
    }

    #[test]
    fn accepts_public_feed_addresses() {
        assert!(validate_feed_url("https://93.184.216.34/feed.xml").is_ok());
        assert!(validate_feed_url("https://[2606:4700:4700::1111]/feed.xml").is_ok());
        for allowed in [
            "2606:4700:4700::1111",
            "2001:4860:4860::8888",
            "2a00:1450:4001:80f::200e",
            "2a02:26f0:3500:1b::1724:a39e",
        ] {
            let ip: std::net::IpAddr = allowed.parse().expect("test literal must parse");
            assert!(!is_blocked_feed_ip(ip), "{allowed} must be allowed");
        }
    }

    #[test]
    fn classifies_blocked_feed_ips_consistently() {
        for blocked in [
            "0.0.0.0",
            "127.0.0.1",
            "10.1.2.3",
            "172.16.4.5",
            "192.168.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "::ffff:127.0.0.1",
            "2002:a9fe:a9fe::",
            "fc00::1",
            "fe80::1",
            "ff02::1",
        ] {
            let ip: std::net::IpAddr = blocked.parse().expect("test literal must parse");
            assert!(is_blocked_feed_ip(ip), "{blocked} must be blocked");
        }

        for allowed in ["93.184.216.34", "8.8.8.8", "2606:4700:4700::1111"] {
            let ip: std::net::IpAddr = allowed.parse().expect("test literal must parse");
            assert!(!is_blocked_feed_ip(ip), "{allowed} must be allowed");
        }
    }
}
