use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::{Client, Response, StatusCode};
use sfv_core::url_guard::{is_blocked_feed_ip, validate_external_url, validate_feed_url};

use crate::error::ProviderError;

const USER_AGENT: &str =
    "ProjectAurora/2.0.0-beta.1 (+https://github.com/mertgoevse-wq/SteamFreeVault)";
const MAX_FEED_REDIRECTS: usize = 5;
pub const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Builds a baseline HTTP client with explicit timeout for test mock overrides (`http://127.0.0.1`).
/// Production store providers must use [`build_store_http_client`] or [`build_feed_client`].
pub fn build_http_client(timeout_secs: u64) -> Result<Client, ProviderError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(ProviderError::from)
}

/// Builds a hardened HTTPS client for storefront and aggregator APIs with
/// [`GuardedResolver`] DNS-rebinding checks, `https_only(true)`, proxy bypass,
/// and redirect target screening against [`validate_external_url`].
pub fn build_store_http_client(timeout_secs: u64) -> Result<Client, ProviderError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .dns_resolver(Arc::new(GuardedResolver))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= MAX_FEED_REDIRECTS {
                return attempt.error("too many store redirects");
            }
            if validate_external_url(attempt.url().as_str()).is_ok() {
                attempt.follow()
            } else {
                attempt.error("store redirect target rejected by allowlist")
            }
        }))
        .https_only(true)
        .no_proxy()
        .build()
        .map_err(ProviderError::from)
}

/// Chooses the hardened production client when `base_url` is unset, or allows
/// loopback HTTP mock targets when an explicit test `base_url` is injected.
pub(crate) fn build_client_for_endpoint(
    base_url: Option<&str>,
    timeout_secs: u64,
) -> Result<Client, ProviderError> {
    match base_url {
        Some(url) if url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost") => {
            build_http_client(timeout_secs)
        }
        _ => build_store_http_client(timeout_secs),
    }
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
        .no_proxy()
        .build()
        .map_err(ProviderError::from)
}

/// Resolver that refuses to hand back private, loopback, or otherwise reserved
/// addresses to the feed or store client.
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
pub fn screen_feed_addrs(
    host: &str,
    addrs: Vec<SocketAddr>,
) -> Result<std::vec::IntoIter<SocketAddr>, Box<dyn std::error::Error + Send + Sync>> {
    if addrs.is_empty() {
        return Err(std::io::Error::other(format!("host {host} resolved to no addresses")).into());
    }
    if let Some(blocked) = addrs.iter().find(|addr| is_blocked_feed_ip(addr.ip())) {
        return Err(std::io::Error::other(format!(
            "host {host} resolved to blocked address {blocked}"
        ))
        .into());
    }
    Ok(addrs.into_iter())
}

/// Reads a response body up to `limit_bytes`, failing fast if exceeded.
pub async fn read_response_text_bounded(
    mut resp: Response,
    limit_bytes: usize,
) -> Result<String, ProviderError> {
    if let Some(len) = resp.content_length() {
        if len > limit_bytes as u64 {
            return Err(ProviderError::ResponseTooLarge { limit_bytes });
        }
    }

    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if buf.len().saturating_add(chunk.len()) > limit_bytes {
            return Err(ProviderError::ResponseTooLarge { limit_bytes });
        }
        buf.extend_from_slice(&chunk);
    }

    String::from_utf8(buf)
        .map_err(|err| ProviderError::Parse(format!("invalid UTF-8 response payload: {err}")))
}

/// Fetches an endpoint with retry handling and returns a bounded UTF-8 text body.
pub async fn get_text_bounded(
    client: &Client,
    url: &str,
    api_key_header: Option<(&str, &str)>,
    max_retries: u32,
) -> Result<String, ProviderError> {
    let resp = get_with_retry(client, url, api_key_header, max_retries).await?;
    read_response_text_bounded(resp, MAX_HTTP_BODY_BYTES).await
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
    use std::ffi::OsString;
    use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::{build_feed_client, build_http_client, screen_feed_addrs};

    static PROXY_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    struct ProxyEnv {
        key: &'static str,
        previous: Option<OsString>,
    }

    impl ProxyEnv {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var_os(key);
            std::env::set_var(key, value);
            Self { key, previous }
        }
    }

    impl Drop for ProxyEnv {
        fn drop(&mut self) {
            match self.previous.take() {
                Some(value) => std::env::set_var(self.key, value),
                None => std::env::remove_var(self.key),
            }
        }
    }

    async fn proxy_attempts(server: &MockServer) -> usize {
        for _ in 0..20 {
            if server
                .received_requests()
                .await
                .is_some_and(|requests| !requests.is_empty())
            {
                return server
                    .received_requests()
                    .await
                    .map_or(0, |requests| requests.len());
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        0
    }

    #[tokio::test]
    async fn feed_client_ignores_configured_proxies() {
        let _guard = PROXY_ENV_LOCK.lock().await;

        let proxy_server = MockServer::start().await;
        Mock::given(method("CONNECT"))
            .respond_with(ResponseTemplate::new(502))
            .mount(&proxy_server)
            .await;

        let _proxy_env = ProxyEnv::set("HTTPS_PROXY", &proxy_server.uri());

        let unscreened = build_http_client(3).expect("client builds");
        assert!(unscreened
            .get("https://feed-proxy-control.invalid/feed.xml")
            .send()
            .await
            .is_err());
        assert!(
            proxy_attempts(&proxy_server).await > 0,
            "control client must reach the proxy, otherwise this test proves nothing"
        );

        let direct_proxy_server = MockServer::start().await;
        Mock::given(method("CONNECT"))
            .respond_with(ResponseTemplate::new(502))
            .mount(&direct_proxy_server)
            .await;
        let _direct_proxy_env = ProxyEnv::set("HTTPS_PROXY", &direct_proxy_server.uri());

        let screened = build_feed_client(3).expect("client builds");
        assert!(screened
            .get("https://feed-proxy-control.invalid/feed.xml")
            .send()
            .await
            .is_err());
        assert_eq!(
            proxy_attempts(&direct_proxy_server).await,
            0,
            "feed client must fetch directly and never hand the host to a proxy"
        );
    }

    fn v4(addr: [u8; 4], port: u16) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::from(addr), port))
    }

    #[test]
    fn screens_feed_resolutions_that_point_into_private_space() {
        let loopback = v4([127, 0, 0, 1], 0);
        assert!(screen_feed_addrs("evil.example", vec![loopback]).is_err());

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
