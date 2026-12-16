use std::time::Duration;

use reqwest::{Client, Response, StatusCode};

use crate::error::ProviderError;

pub fn build_http_client(timeout_secs: u64) -> Result<Client, ProviderError> {
    Client::builder()
        .user_agent("SteamFreeVault/1.0.0 (+https://github.com/mertgoevse-wq/SteamFreeVault)")
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(ProviderError::from)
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
