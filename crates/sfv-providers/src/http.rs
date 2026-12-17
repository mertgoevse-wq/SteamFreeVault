use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::{Client, Response, StatusCode};
use sfv_core::url_guard::{is_blocked_feed_ip, validate_feed_url};

use crate::error::ProviderError;

const USER_AGENT: &str = "SteamFreeVault/1.0.0 (+https://github.com/mertgoevse-wq/SteamFreeVault)";
const MAX_FEED_REDIRECTS: usize = 5;

pub fn build_http_client(timeout_secs: u64) -> Result<Client, ProviderError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(ProviderError::from)
}

/// Builds the client used to fetch user-configured feed URLs.
///
/// Unlike [`build_http_client`] this client is SSRF hardened: every hostname is
/// resolved through [`GuardedResolver`] only after [`screen_feed_addrs`] has
/// accepted the answer, redirects are re-validated with
/// [`validate_feed_url`], and plain `http://` requests are refused outright.
pub fn build_feed_client(timeout_secs: u64) -> Result<Client, ProviderError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .dns_resolver(Arc::new(GuardedResolver))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= MAX_FEED_REDIRECTS {
                return attempt.error("too many feed redirects");
            }
            if validate_feed_url(attempt.url().as_str()).is_ok() {
                attempt.follow()
            } else {
                attempt.error("feed redirect target rejected")
            }
        }))
        .https_only(true)
        .build()
        .map_err(ProviderError::from)
}

/// Resolver that refuses to hand back private, loopback, or otherwise reserved
/// addresses to the feed client.
///
/// [`validate_feed_url`] already rejects blocked IP literals; hyper-util skips
/// DNS for those and connects directly. This resolver closes the remaining gap,
/// where a public hostname resolves to an internal address (DNS rebinding).
#[derive(Debug, Clone, Copy, Default)]
pub struct GuardedResolver;

impl Resolve for GuardedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let resolved: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|err| Box::new(err) as Box<dyn std::error::Error + Send + Sync>)?
                .collect();
            let screened = screen_feed_addrs(&host, resolved)?;
            Ok(Box::new(screened) as Addrs)
        })
    }
}

/// Rejects a DNS answer set if it is empty or contains any blocked address.
///
/// A single internal address is enough to refuse the whole set: otherwise an
/// attacker could keep one public address next to a loopback entry and rely on
/// the connector picking the latter.
pub fn screen_feed_addrs(
    host: &str,
    addrs: Vec<SocketAddr>,
) -> Result<std::vec::IntoIter<SocketAddr>, Box<dyn std::error::Error + Send + Sync>> {
    if addrs.is_empty() {
        return Err(
            std::io::Error::other(format!("feed host {host} resolved to no addresses")).into(),
        );
    }
    if let Some(blocked) = addrs.iter().find(|addr| is_blocked_feed_ip(addr.ip())) {
        return Err(std::io::Error::other(format!(
            "feed host {host} resolved to blocked address {blocked}"
        ))
        .into());
    }
    Ok(addrs.into_iter())
}

/// Fetches an endpoint with bounded exponential backoff on 5xx and respects 429 Retry-After.
pub async fn get_with_retry(
    client: &Client,
    url: &str,
    api_key_header: Option<(&str, &str)>,
    max_retries: u32,
) -> Result<Response, ProviderError> {
    let mut attempt: u32 = 0;
    loop {
        let mut req = client.get(url);
        if let Some((name, val)) = api_key_header {
            req = req.header(name, val);
        }

        match req.send().await {
            Ok(resp) => {
                let status = resp.status();
                if status == StatusCode::TOO_MANY_REQUESTS {
                    let retry_after = resp
                        .headers()
                        .get(reqwest::header::RETRY_AFTER)
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(60);
                    return Err(ProviderError::RateLimited {
                        retry_after_secs: retry_after,
                    });
                }
                if status.is_server_error() && attempt < max_retries {
                    attempt += 1;
                    let backoff_ms = 250u64.saturating_mul(1u64 << attempt);
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                    continue;
                }
                if !status.is_success() {
                    return Err(ProviderError::UnexpectedStatus {
                        status: status.as_u16(),
                        message: status
                            .canonical_reason()
                            .unwrap_or("http error")
                            .to_string(),
                    });
                }
                return Ok(resp);
            }
            Err(err) => {
                if attempt < max_retries && (err.is_timeout() || err.is_connect()) {
                    attempt += 1;
                    let backoff_ms = 250u64.saturating_mul(1u64 << attempt);
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                    continue;
                }
                return Err(ProviderError::Http(err));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

    use super::screen_feed_addrs;

    fn v4(addr: [u8; 4], port: u16) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::from(addr), port))
    }

    #[test]
    fn screens_feed_resolutions_that_point_into_private_space() {
        let loopback = v4([127, 0, 0, 1], 0);
        assert!(screen_feed_addrs("evil.example", vec![loopback]).is_err());

        // A single blocked address in a mixed answer set is enough to refuse.
        let mixed = vec![v4([93, 184, 216, 34], 0), loopback];
        assert!(screen_feed_addrs("mixed.example", mixed).is_err());

        assert!(screen_feed_addrs("nobody.example", Vec::new()).is_err());
    }

    #[test]
    fn accepts_feed_resolutions_that_stay_public() {
        let addrs = vec![
            v4([93, 184, 216, 34], 443),
            SocketAddr::from((
                Ipv6Addr::new(0x2606, 0x4700, 0x4700, 0, 0, 0, 0, 0x1111),
                443,
            )),
        ];
        let screened = screen_feed_addrs("feeds.example.org", addrs).expect("public addrs pass");
        assert_eq!(screened.count(), 2);
    }
}
