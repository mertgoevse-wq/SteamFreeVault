use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use reqwest::Client;
use sfv_auth::openid::{
    await_loopback_callback_with_endpoint, bind_loopback_listener, extract_steam_id64,
    verify_openid_callback,
};
use sfv_auth::steam_api::fetch_owned_games;
use sfv_auth::{
    AuthError, AuthService, HeadlessEnvVault, InMemorySecretStore, SecretKey, SecretStore,
};
use sfv_core::{
    Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability, VerificationStatus,
};
use sfv_storage::VaultStore;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn sample_offer(id: &str, app_id: u32) -> Offer {
    let now = Utc::now();
    Offer {
        id: id.to_string(),
        steam_app_id: Some(app_id),
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("Offer {id}"),
        description: "Free promotion".to_string(),
        publisher: None,
        developer: None,
        content_type: "game".to_string(),
        category: OfferCategory::FreeToKeep,
        original_price_cents: Some(1499),
        current_price_cents: Some(0),
        currency: Some("USD".to_string()),
        discount_percent: Some(100),
        starts_at: None,
        expires_at: None,
        store_url: format!("https://store.steampowered.com/app/{app_id}/"),
        image_url: None,
        source_provider: "steam_store".to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::Unknown,
        required_base_app_id: None,
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    }
}

#[tokio::test]
async fn openid_loopback_verification_accepts_valid_steam_response() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/openid/login"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("ns:http://specs.openid.net/auth/2.0\nis_valid:true\n"),
        )
        .mount(&server)
        .await;

    let (listener, pending) = bind_loopback_listener().await.unwrap();
    assert!(pending.auth_url.contains("openid.mode=checkid_setup"));
    assert!(pending.auth_url.contains(&pending.nonce));

    let client = Client::new();
    let endpoint = format!("{}/openid/login", server.uri());
    let nonce = pending.nonce.clone();
    let handle = tokio::spawn(async move {
        await_loopback_callback_with_endpoint(
            listener,
            &client,
            &endpoint,
            &nonce,
            Duration::from_secs(5),
        )
        .await
    });

    let callback_url = format!(
        "http://127.0.0.1:{}/callback?sfv_nonce={}&openid.mode=id_res&openid.claimed_id=https%3A%2F%2Fsteamcommunity.com%2Fopenid%2Fid%2F76561198000000001&openid.sig=VALID_SIG",
        pending.port, pending.nonce
    );
    let resp = Client::new().get(callback_url).send().await.unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let body = resp.text().await.unwrap();
    assert!(body.contains("76561198000000001"));

    let steam_id = handle.await.unwrap().unwrap();
    assert_eq!(steam_id, "76561198000000001");
}

#[tokio::test]
async fn openid_loopback_rejects_invalid_signature_nonce_and_mode() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/openid/login"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("ns:http://specs.openid.net/auth/2.0\nis_valid:false\n"),
        )
        .mount(&server)
        .await;

    let (listener, pending) = bind_loopback_listener().await.unwrap();
    let client = Client::new();
    let endpoint = format!("{}/openid/login", server.uri());
    let nonce = pending.nonce.clone();
    let handle = tokio::spawn(async move {
        await_loopback_callback_with_endpoint(
            listener,
            &client,
            &endpoint,
            &nonce,
            Duration::from_secs(5),
        )
        .await
    });

    let callback_url = format!(
        "http://127.0.0.1:{}/callback?sfv_nonce={}&openid.mode=id_res&openid.claimed_id=https%3A%2F%2Fsteamcommunity.com%2Fopenid%2Fid%2F76561198000000001&openid.sig=TAMPERED",
        pending.port, pending.nonce
    );
    let resp = Client::new().get(callback_url).send().await.unwrap();
    assert_eq!(resp.status().as_u16(), 400);

    let err = handle.await.unwrap().unwrap_err();
    assert!(matches!(err, AuthError::OpenIdVerificationFailed));

    let mut bad_nonce_params = BTreeMap::new();
    bad_nonce_params.insert("sfv_nonce".to_string(), "wrong-nonce".to_string());
    bad_nonce_params.insert("openid.mode".to_string(), "id_res".to_string());
    bad_nonce_params.insert(
        "openid.claimed_id".to_string(),
        "https://steamcommunity.com/openid/id/76561198000000001".to_string(),
    );
    let nonce_err = verify_openid_callback(
        &Client::new(),
        &format!("{}/openid/login", server.uri()),
        &bad_nonce_params,
        "expected-nonce",
    )
    .await
    .unwrap_err();
    assert!(matches!(nonce_err, AuthError::CsrfNonceMismatch));

    assert!(extract_steam_id64("https://evil.example/openid/id/76561198000000001").is_err());
    assert!(extract_steam_id64("https://steamcommunity.com/openid/id/12345").is_err());
}

#[test]
fn in_memory_secret_store_handles_crud_and_whitespace() {
    let vault = InMemorySecretStore::default();
    assert_eq!(vault.backend_name(), "IN_MEMORY_TEST_VAULT");
    assert!(!vault.is_persistent());
    assert_eq!(vault.get_secret(SecretKey::SteamWebApiKey).unwrap(), None);

    vault
        .set_secret(SecretKey::SteamWebApiKey, "  api-key-123  ")
        .unwrap();
    assert_eq!(
        vault
            .get_secret(SecretKey::SteamWebApiKey)
            .unwrap()
            .as_deref(),
        Some("api-key-123")
    );

    vault.set_secret(SecretKey::SteamWebApiKey, "   ").unwrap();
    assert_eq!(vault.get_secret(SecretKey::SteamWebApiKey).unwrap(), None);

    vault.set_secret(SecretKey::ItadApiKey, "itad-456").unwrap();
    vault.delete_secret(SecretKey::ItadApiKey).unwrap();
    assert_eq!(vault.get_secret(SecretKey::ItadApiKey).unwrap(), None);

    let account_key = SecretKey::account_token("epic", "acc-1");
    vault.set_secret(account_key.clone(), "tok-secret").unwrap();
    assert_eq!(
        vault.get_secret(account_key.clone()).unwrap().as_deref(),
        Some("tok-secret")
    );
    vault.delete_secret(account_key.clone()).unwrap();
    assert_eq!(vault.get_secret(account_key).unwrap(), None);
}

#[tokio::test]
async fn headless_env_vault_writes_zero_plaintext_secret_files_to_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("vault.db");
    let store = VaultStore::open(&db_path).unwrap();

    let vault = Arc::new(HeadlessEnvVault::default());
    assert_eq!(vault.backend_name(), "HEADLESS_ENV_NO_PLAINTEXT_DISK");
    assert!(!vault.is_persistent());

    let steam_secret = "PLAIN_TEXT_STEAM_SECRET_NEVER_ON_DISK_918273";
    let itad_secret = "PLAIN_TEXT_ITAD_SECRET_NEVER_ON_DISK_456123";
    vault
        .set_secret(SecretKey::SteamWebApiKey, steam_secret)
        .unwrap();

    let previous_itad_env = std::env::var(SecretKey::ItadApiKey.env_var_name()).ok();
    std::env::set_var(SecretKey::ItadApiKey.env_var_name(), itad_secret);
    let env_read = vault.get_secret(SecretKey::ItadApiKey).unwrap();
    if let Some(prev) = previous_itad_env {
        std::env::set_var(SecretKey::ItadApiKey.env_var_name(), prev);
    } else {
        std::env::remove_var(SecretKey::ItadApiKey.env_var_name());
    }
    assert_eq!(env_read.as_deref(), Some(itad_secret));

    let auth = AuthService::new(vault).unwrap();
    let caps = auth.current_capabilities(&store).unwrap();
    assert_eq!(caps.storage_backend, "HEADLESS_ENV_NO_PLAINTEXT_DISK");
    assert!(!caps.auto_claim_supported);

    drop(store);

    let entries: Vec<std::path::PathBuf> = std::fs::read_dir(tmp.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    for path in &entries {
        let name = path.file_name().unwrap().to_string_lossy();
        assert!(
            name.starts_with("vault.db"),
            "unexpected extra file created on disk: {name}"
        );
        let bytes = std::fs::read(path).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains(steam_secret),
            "steam secret leaked to disk in {name}"
        );
        assert!(
            !text.contains(itad_secret),
            "itad secret leaked to disk in {name}"
        );
    }
}

#[tokio::test]
async fn fetch_owned_games_syncs_library_and_marks_owned_offers() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/IPlayerService/GetOwnedGames/v0001/"))
        .and(query_param("key", "test-web-api-key"))
        .and(query_param("steamid", "76561198000000001"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "response": {
                    "game_count": 2,
                    "games": [
                        { "appid": 245600, "name": "Orbital Vault" },
                        { "appid": 310100, "name": "Harbor Signal" }
                    ]
                }
            }"#,
        ))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/ISteamUser/GetPlayerSummaries/v0002/"))
        .and(query_param("key", "test-web-api-key"))
        .and(query_param("steamids", "76561198000000001"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "response": {
                    "players": [
                        { "personaname": "VaultArchivist" }
                    ]
                }
            }"#,
        ))
        .mount(&server)
        .await;

    let games = fetch_owned_games(
        &Client::new(),
        Some(&server.uri()),
        "test-web-api-key",
        "76561198000000001",
    )
    .await
    .unwrap();
    assert_eq!(games.len(), 2);
    assert_eq!(games[0], (245_600, Some("Orbital Vault".to_string())));

    let store = VaultStore::open_in_memory().unwrap();
    store
        .upsert_offers(&[
            sample_offer("owned-offer", 245_600),
            sample_offer("unowned-offer", 999_999),
        ])
        .unwrap();

    let vault = Arc::new(InMemorySecretStore::default());
    let auth = AuthService::new(vault.clone()).unwrap();

    let initial_caps = auth
        .complete_openid_signin(&store, "76561198000000001".to_string())
        .await
        .unwrap();
    assert!(initial_caps.identity_verified);
    assert!(!initial_caps.library_sync_available);
    assert!(!initial_caps.auto_claim_supported);

    vault
        .set_secret(SecretKey::SteamWebApiKey, "test-web-api-key")
        .unwrap();
    let synced_caps = auth
        .sync_library(&store, Some(&server.uri()))
        .await
        .unwrap();
    assert!(synced_caps.library_sync_available);
    assert_eq!(synced_caps.library_owned_count, Some(2));
    assert_eq!(synced_caps.persona_name.as_deref(), Some("VaultArchivist"));
    assert!(!synced_caps.auto_claim_supported);

    assert!(store.is_app_owned_cached(245_600).unwrap());
    assert!(store.is_app_owned_cached(310_100).unwrap());
    assert!(!store.is_app_owned_cached(999_999).unwrap());

    let owned_offer = store.get_offer("owned-offer").unwrap();
    assert_eq!(owned_offer.ownership_status, OwnershipStatus::Owned);
    assert_eq!(owned_offer.status, OfferStatus::AlreadyOwned);

    let unowned_offer = store.get_offer("unowned-offer").unwrap();
    assert_eq!(unowned_offer.ownership_status, OwnershipStatus::Unknown);
    assert_eq!(unowned_offer.status, OfferStatus::Available);

    auth.disconnect_and_purge(&store).unwrap();
    assert_eq!(vault.get_secret(SecretKey::SteamWebApiKey).unwrap(), None);
    assert!(!store.is_app_owned_cached(245_600).unwrap());
    let cleared_caps = auth.current_capabilities(&store).unwrap();
    assert!(!cleared_caps.identity_verified);
    assert!(cleared_caps.steam_id64.is_none());
}
