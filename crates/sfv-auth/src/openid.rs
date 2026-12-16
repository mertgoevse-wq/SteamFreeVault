use std::collections::BTreeMap;
use std::time::Duration;

use rand::Rng;
use reqwest::Client;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use url::Url;

use crate::error::AuthError;

pub const STEAM_OPENID_ENDPOINT: &str = "https://steamcommunity.com/openid/login";

#[derive(Debug, Clone)]
pub struct PendingOpenIdAuth {
    pub auth_url: String,
    pub nonce: String,
    pub port: u16,
}

use std::fmt::Write as _;

#[must_use]
pub fn generate_csrf_nonce() -> String {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 16] = rng.gen();
    let mut out = String::with_capacity(32);
    for b in bytes {
        // Writing hex into an in-memory String cannot fail.
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn build_openid_login_url(
    openid_endpoint: &str,
    return_to: &str,
    realm: &str,
) -> Result<String, AuthError> {
    let mut url =
        Url::parse(openid_endpoint).map_err(|e| AuthError::InvalidOpenIdCallback(e.to_string()))?;
    url.query_pairs_mut()
        .append_pair("openid.ns", "http://specs.openid.net/auth/2.0")
        .append_pair("openid.mode", "checkid_setup")
        .append_pair("openid.return_to", return_to)
        .append_pair("openid.realm", realm)
        .append_pair(
            "openid.identity",
            "http://specs.openid.net/auth/2.0/identifier_select",
        )
        .append_pair(
            "openid.claimed_id",
            "http://specs.openid.net/auth/2.0/identifier_select",
        );
    Ok(url.to_string())
}

pub fn extract_steam_id64(claimed_id: &str) -> Result<String, AuthError> {
    let id = claimed_id
        .strip_prefix("https://steamcommunity.com/openid/id/")
        .or_else(|| claimed_id.strip_prefix("http://steamcommunity.com/openid/id/"))
        .ok_or_else(|| {
            AuthError::InvalidOpenIdCallback("unexpected claimed_id prefix".to_string())
        })?;

    if id.len() != 17 || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err(AuthError::InvalidOpenIdCallback(
            "claimed SteamID64 must be 17 digits".to_string(),
        ));
    }
    Ok(id.to_string())
}

/// Verifies `OpenID` callback parameters, CSRF nonce, and Steam server signature.
pub async fn verify_openid_callback(
    client: &Client,
    openid_endpoint: &str,
    params: &BTreeMap<String, String>,
    expected_nonce: &str,
) -> Result<String, AuthError> {
    let received_nonce = params.get("sfv_nonce").map_or("", String::as_str);
    if received_nonce != expected_nonce {
        return Err(AuthError::CsrfNonceMismatch);
    }

    let mode = params.get("openid.mode").map_or("", String::as_str);
    if mode != "id_res" {
        return Err(AuthError::InvalidOpenIdCallback(format!(
            "unexpected openid.mode: {mode}"
        )));
    }

    let claimed_id = params
        .get("openid.claimed_id")
        .ok_or_else(|| AuthError::InvalidOpenIdCallback("missing openid.claimed_id".to_string()))?;
    let steam_id64 = extract_steam_id64(claimed_id)?;

    let mut form: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k.starts_with("openid."))
        .map(|(k, v)| {
            if k == "openid.mode" {
                (k.clone(), "check_authentication".to_string())
            } else {
                (k.clone(), v.clone())
            }
        })
        .collect();

    if !form.iter().any(|(k, _)| k == "openid.mode") {
        form.push((
            "openid.mode".to_string(),
            "check_authentication".to_string(),
        ));
    }

    let resp = client.post(openid_endpoint).form(&form).send().await?;
    let body = resp.text().await?;
    let is_valid = body
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("is_valid:true"));

    if !is_valid {
        return Err(AuthError::OpenIdVerificationFailed);
    }

    Ok(steam_id64)
}

/// Binds an ephemeral localhost loopback socket to receive one Steam `OpenID` callback.
pub async fn bind_loopback_listener() -> Result<(TcpListener, PendingOpenIdAuth), AuthError> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let nonce = generate_csrf_nonce();
    let realm = format!("http://127.0.0.1:{port}/");
    let return_to = format!("http://127.0.0.1:{port}/callback?sfv_nonce={nonce}");
    let auth_url = build_openid_login_url(STEAM_OPENID_ENDPOINT, &return_to, &realm)?;

    Ok((
        listener,
        PendingOpenIdAuth {
            auth_url,
            nonce,
            port,
        },
    ))
}

pub async fn await_loopback_callback(
    listener: TcpListener,
    client: &Client,
    expected_nonce: &str,
    timeout: Duration,
) -> Result<String, AuthError> {
    await_loopback_callback_with_endpoint(
        listener,
        client,
        STEAM_OPENID_ENDPOINT,
        expected_nonce,
        timeout,
    )
    .await
}

pub async fn await_loopback_callback_with_endpoint(
    listener: TcpListener,
    client: &Client,
    openid_endpoint: &str,
    expected_nonce: &str,
    timeout: Duration,
) -> Result<String, AuthError> {
    let (mut socket, _) = tokio::time::timeout(timeout, listener.accept())
        .await
        .map_err(|_| AuthError::Timeout)??;

    let mut reader = BufReader::new(&mut socket);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).await?;

    let path_and_query = request_line.split_whitespace().nth(1).unwrap_or("/");
    let parsed_url = Url::parse(&format!("http://127.0.0.1{path_and_query}"))
        .map_err(|e| AuthError::InvalidOpenIdCallback(e.to_string()))?;

    let params: BTreeMap<String, String> = parsed_url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    let verification =
        verify_openid_callback(client, openid_endpoint, &params, expected_nonce).await;

    let (status_line, body_html) = match &verification {
        Ok(steam_id) => (
            "HTTP/1.1 200 OK",
            format!(
                "<!doctype html><html><body style='font-family:sans-serif;background:#0d1117;color:#e6edf3;padding:40px'>\
                 <h2>SteamFreeVault sign-in verified</h2>\
                 <p>Connected SteamID64: <code>{steam_id}</code>. You can close this browser tab.</p></body></html>"
            ),
        ),
        Err(err) => (
            "HTTP/1.1 400 Bad Request",
            format!(
                "<!doctype html><html><body style='font-family:sans-serif;background:#0d1117;color:#f87171;padding:40px'>\
                 <h2>SteamFreeVault sign-in failed</h2>\
                 <p>{err}</p></body></html>"
            ),
        ),
    };

    let response = format!(
        "{status_line}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body_html.len(),
        body_html
    );
    let _ = socket.write_all(response.as_bytes()).await;
    let _ = socket.shutdown().await;

    verification
}
