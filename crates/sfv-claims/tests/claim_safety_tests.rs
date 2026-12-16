use std::collections::HashSet;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use chrono::{Duration, Utc};
use sfv_auth::{AuthService, InMemorySecretStore, SecretKey, SecretStore};
use sfv_claims::{
    evaluate_claim_eligibility, AssistedClaimProvider, ClaimEligibilityContext, ClaimError,
    ClaimProvider, ClaimQueueManager, DryRunClaimProvider, MockClaimProvider,
};
use sfv_core::logging::RedactingMakeWriter;
use sfv_core::{
    ClaimMode, Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability,
    VerificationStatus,
};
use sfv_providers::SteamStoreProvider;
use sfv_storage::VaultStore;
use tracing_subscriber::fmt::MakeWriter;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn valid_offer(id: &str, app_id: u32) -> Offer {
    let now = Utc::now();
    Offer {
        id: id.to_string(),
        steam_app_id: Some(app_id),
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("Claimable Game {id}"),
        description: "Free to keep forever on Steam.".to_string(),
        publisher: Some("Publisher".to_string()),
        developer: Some("Developer".to_string()),
        content_type: "game".to_string(),
        category: OfferCategory::FreeToKeep,
        original_price_cents: Some(1999),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(24)),
        store_url: format!("https://store.steampowered.com/app/{app_id}/"),
        image_url: None,
        source_provider: "steam_store".to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::NotOwned,
        required_base_app_id: None,
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    }
}

fn default_ctx() -> ClaimEligibilityContext {
    ClaimEligibilityContext {
        mode: ClaimMode::AssistedClaim,
        now: Utc::now(),
        attempts: 0,
        max_retries: 3,
        owned_base_app_ids: HashSet::new(),
    }
}

#[test]
fn rejects_one_cent_price_offer() {
    let mut offer = valid_offer("one-cent", 310_200);
    offer.current_price_cents = Some(1);
    let decision = evaluate_claim_eligibility(&offer, &default_ctx());
    assert!(!decision.eligible);
    assert_eq!(decision.blocking_status, Some(OfferStatus::Failed));
}

#[test]
fn rejects_unknown_price_offer() {
    let mut offer = valid_offer("unknown-price", 310_201);
    offer.current_price_cents = None;
    let decision = evaluate_claim_eligibility(&offer, &default_ctx());
    assert!(!decision.eligible);
    assert_eq!(decision.blocking_status, Some(OfferStatus::Unverified));
}

#[test]
fn rejects_expired_offer() {
    let mut offer = valid_offer("expired", 310_202);
    offer.expires_at = Some(Utc::now() - Duration::minutes(1));
    let decision = evaluate_claim_eligibility(&offer, &default_ctx());
    assert!(!decision.eligible);
    assert_eq!(decision.blocking_status, Some(OfferStatus::Expired));
}

#[test]
fn rejects_free_weekend_demo_playtest_and_temporary_licenses() {
    for category in [
        OfferCategory::FreeWeekend,
        OfferCategory::Demo,
        OfferCategory::Playtest,
        OfferCategory::TemporaryLicense,
    ] {
        let mut offer = valid_offer("temp-cat", 310_203);
        offer.category = category;
        let decision = evaluate_claim_eligibility(&offer, &default_ctx());
        assert!(!decision.eligible, "category {category:?} must be rejected");
        assert_eq!(decision.blocking_status, Some(OfferStatus::Skipped));
    }
}

#[test]
fn rejects_ambiguous_and_unverified_license_types() {
    for verif in [
        VerificationStatus::AmbiguousLicense,
        VerificationStatus::Unverified,
    ] {
        let mut offer = valid_offer("ambig", 310_204);
        offer.verification_status = verif;
        let decision = evaluate_claim_eligibility(&offer, &default_ctx());
        assert!(!decision.eligible);
        assert_eq!(decision.blocking_status, Some(OfferStatus::Unverified));
    }
}

#[test]
fn enforces_idempotency_for_claimed_already_owned_and_owned_offers() {
    let mut claimed = valid_offer("claimed", 310_205);
    claimed.status = OfferStatus::Claimed;
    let d1 = evaluate_claim_eligibility(&claimed, &default_ctx());
    assert!(!d1.eligible);
    assert_eq!(d1.blocking_status, Some(OfferStatus::Claimed));

    let mut already_owned = valid_offer("owned-status", 310_206);
    already_owned.status = OfferStatus::AlreadyOwned;
    let d2 = evaluate_claim_eligibility(&already_owned, &default_ctx());
    assert!(!d2.eligible);
    assert_eq!(d2.blocking_status, Some(OfferStatus::AlreadyOwned));

    let mut owned_flag = valid_offer("owned-flag", 310_207);
    owned_flag.ownership_status = OwnershipStatus::Owned;
    let d3 = evaluate_claim_eligibility(&owned_flag, &default_ctx());
    assert!(!d3.eligible);
    assert_eq!(d3.blocking_status, Some(OfferStatus::AlreadyOwned));
}

#[test]
fn rejects_dlc_when_required_base_game_is_missing_or_unowned() {
    let mut dlc_missing_id = valid_offer("dlc-no-base", 245_610);
    dlc_missing_id.category = OfferCategory::FreeDlc;
    dlc_missing_id.required_base_app_id = None;
    let d1 = evaluate_claim_eligibility(&dlc_missing_id, &default_ctx());
    assert!(!d1.eligible);
    assert_eq!(d1.blocking_status, Some(OfferStatus::BaseGameRequired));

    let mut dlc_unowned = valid_offer("dlc-unowned", 245_610);
    dlc_unowned.category = OfferCategory::FreeDlc;
    dlc_unowned.required_base_app_id = Some(245_600);
    let d2 = evaluate_claim_eligibility(&dlc_unowned, &default_ctx());
    assert!(!d2.eligible);
    assert_eq!(d2.blocking_status, Some(OfferStatus::BaseGameRequired));

    let mut ctx_with_base = default_ctx();
    ctx_with_base.owned_base_app_ids.insert(245_600);
    let d3 = evaluate_claim_eligibility(&dlc_unowned, &ctx_with_base);
    assert!(d3.eligible);
}

#[test]
fn rejects_invalid_and_manipulated_store_urls() {
    for bad_url in [
        "steam://install/245600",
        "steam://run/245600",
        "https://store.steampowered.com.evil.example/app/245600/",
        "https://store.steampowered.com/checkout/addfreelicense/1",
        "http://store.steampowered.com/app/245600/",
    ] {
        let mut offer = valid_offer("bad-url", 245_600);
        offer.store_url = bad_url.to_string();
        let decision = evaluate_claim_eligibility(&offer, &default_ctx());
        assert!(!decision.eligible, "URL {bad_url} must be rejected");
        assert_eq!(decision.blocking_status, Some(OfferStatus::Failed));
    }
}

#[test]
fn rejects_auto_claim_mode_with_auto_claim_unsupported() {
    let offer = valid_offer("auto-block", 245_600);
    let mut ctx = default_ctx();
    ctx.mode = ClaimMode::AutoClaim;
    let decision = evaluate_claim_eligibility(&offer, &ctx);
    assert!(!decision.eligible);
    assert_eq!(
        decision.blocking_status,
        Some(OfferStatus::AutoClaimUnsupported)
    );
}

#[test]
fn rejects_auth_required_rate_limited_and_max_retries_exceeded() {
    let mut auth_offer = valid_offer("auth-req", 245_601);
    auth_offer.status = OfferStatus::AuthRequired;
    let d1 = evaluate_claim_eligibility(&auth_offer, &default_ctx());
    assert!(!d1.eligible);
    assert_eq!(d1.blocking_status, Some(OfferStatus::AuthRequired));

    let mut rate_offer = valid_offer("rate-lim", 245_602);
    rate_offer.status = OfferStatus::RateLimited;
    let d2 = evaluate_claim_eligibility(&rate_offer, &default_ctx());
    assert!(!d2.eligible);
    assert_eq!(d2.blocking_status, Some(OfferStatus::RateLimited));

    let normal_offer = valid_offer("retry-cap", 245_603);
    let mut ctx = default_ctx();
    ctx.attempts = 3;
    ctx.max_retries = 3;
    let d3 = evaluate_claim_eligibility(&normal_offer, &ctx);
    assert!(!d3.eligible);
    assert_eq!(d3.blocking_status, Some(OfferStatus::Failed));
}

#[tokio::test]
async fn assisted_claim_re_verifies_live_price_and_blocks_price_change() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/appdetails"))
        .and(query_param("appids", "310100"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "310100": {
                    "success": true,
                    "data": {
                        "type": "game",
                        "name": "Harbor Signal",
                        "steam_appid": 310100,
                        "is_free": false,
                        "price_overview": {
                            "currency": "EUR",
                            "initial": 1499,
                            "final": 499,
                            "discount_percent": 67
                        }
                    }
                }
            }"#,
        ))
        .mount(&server)
        .await;

    let opened = Arc::new(Mutex::new(Vec::<String>::new()));
    let opened_clone = opened.clone();
    let verifier = SteamStoreProvider::new(Some(server.uri())).unwrap();
    let provider = AssistedClaimProvider::new(
        Some(verifier),
        Arc::new(move |url| {
            opened_clone
                .lock()
                .map_err(|_| "lock poisoned".to_string())?
                .push(url.to_string());
            Ok(())
        }),
    );

    let offer = valid_offer("live-paid", 310_100);
    let result = provider.execute_claim(&offer, "DE").await.unwrap();
    assert_eq!(result.status, OfferStatus::Failed);
    assert!(!result.is_simulated);
    assert!(opened.lock().unwrap().is_empty());
}

async fn mount_steam_mocks() -> (MockServer, MockServer) {
    let steam_store_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/appdetails"))
        .and(query_param("appids", "245600"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "245600": {
                    "success": true,
                    "data": {
                        "type": "game",
                        "name": "Orbital Vault",
                        "steam_appid": 245600,
                        "is_free": false,
                        "price_overview": {
                            "currency": "EUR",
                            "initial": 1999,
                            "final": 0,
                            "discount_percent": 100
                        }
                    }
                }
            }"#,
        ))
        .mount(&steam_store_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/appdetails"))
        .and(query_param("appids", "245699"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "245699": {
                    "success": true,
                    "data": {
                        "type": "game",
                        "name": "Unverified Vault Game",
                        "steam_appid": 245699,
                        "is_free": false,
                        "price_overview": {
                            "currency": "EUR",
                            "initial": 999,
                            "final": 0,
                            "discount_percent": 100
                        }
                    }
                }
            }"#,
        ))
        .mount(&steam_store_server)
        .await;

    let steam_api_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/IPlayerService/GetOwnedGames/v0001/"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"response": {"games": [{"appid": 245600, "name": "Orbital Vault"}]}}"#,
        ))
        .mount(&steam_api_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/ISteamUser/GetPlayerSummaries/v0002/"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"response": {"players": [{"personaname": "VaultTester"}]}}"#),
        )
        .mount(&steam_api_server)
        .await;

    (steam_store_server, steam_api_server)
}

#[tokio::test]
async fn sequential_assisted_queue_opens_url_and_verifies_via_owned_games() {
    let (steam_store_server, steam_api_server) = mount_steam_mocks().await;

    let store = VaultStore::open_in_memory().unwrap();
    let offer_verified = valid_offer("q-1", 245_600);
    let offer_unverified = valid_offer("q-2", 245_699);
    store
        .upsert_offers(&[offer_verified.clone(), offer_unverified.clone()])
        .unwrap();

    let opened = Arc::new(Mutex::new(Vec::<String>::new()));
    let opened_clone = opened.clone();
    let verifier = SteamStoreProvider::new(Some(steam_store_server.uri())).unwrap();
    let assisted = Arc::new(AssistedClaimProvider::new(
        Some(verifier),
        Arc::new(move |url| {
            opened_clone
                .lock()
                .map_err(|_| "lock poisoned".to_string())?
                .push(url.to_string());
            Ok(())
        }),
    ));

    let manager = ClaimQueueManager::new(store.clone(), assisted, 3);
    manager
        .enqueue(&offer_verified, ClaimMode::AssistedClaim)
        .unwrap();
    manager
        .enqueue(&offer_unverified, ClaimMode::AssistedClaim)
        .unwrap();

    manager.pause().unwrap();
    let paused_err = manager
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap_err();
    assert!(matches!(paused_err, ClaimError::QueuePaused));
    manager.resume().unwrap();

    let step1 = manager
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(step1.offer_id, "q-1");
    assert_eq!(step1.status, OfferStatus::ManualActionRequired);
    assert_eq!(
        opened.lock().unwrap().as_slice(),
        &["https://store.steampowered.com/app/245600/"]
    );

    let vault = Arc::new(InMemorySecretStore::default());
    let auth = AuthService::new(vault.clone()).unwrap();
    auth.complete_openid_signin(&store, "76561198000000001".to_string())
        .await
        .unwrap();
    vault
        .set_secret(SecretKey::SteamWebApiKey, "secret-steam-key")
        .unwrap();

    let verify_ok = manager
        .verify_assisted_claim("q-1", &auth, Some(&steam_api_server.uri()))
        .await
        .unwrap();
    assert_eq!(verify_ok.status, OfferStatus::Claimed);

    let step2 = manager
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(step2.offer_id, "q-2");
    assert_eq!(step2.status, OfferStatus::ManualActionRequired);

    let verify_missing = manager
        .verify_assisted_claim("q-2", &auth, Some(&steam_api_server.uri()))
        .await
        .unwrap();
    assert_eq!(verify_missing.status, OfferStatus::Unverified);

    let lib = store.list_claimed_library().unwrap();
    assert_eq!(lib.len(), 1);
    assert_eq!(lib[0].offer_id, "q-1");
}

#[tokio::test]
async fn queue_stops_after_max_retries_and_rejects_region_unavailable() {
    let mut region_offer = valid_offer("region-blocked", 900_111);
    region_offer.regional_availability =
        RegionalAvailability::UnavailableInRegion("DE".to_string());
    let d_reg = evaluate_claim_eligibility(&region_offer, &default_ctx());
    assert!(!d_reg.eligible);
    assert_eq!(d_reg.blocking_status, Some(OfferStatus::RegionUnavailable));

    let store = VaultStore::open_in_memory().unwrap();
    let offer = valid_offer("retry-loop-guard", 900_112);
    store.upsert_offers(std::slice::from_ref(&offer)).unwrap();

    let mock_fail = Arc::new(MockClaimProvider::with_outcome(
        OfferStatus::Pending,
        Some("transient failure".to_string()),
    ));
    let mgr = ClaimQueueManager::new(store.clone(), mock_fail, 2);
    mgr.enqueue(&offer, ClaimMode::AssistedClaim).unwrap();

    let r1 = mgr
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r1.status, OfferStatus::Pending);

    let r2 = mgr
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r2.status, OfferStatus::Pending);

    let r3 = mgr
        .step_next(ClaimMode::AssistedClaim, "DE")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r3.status, OfferStatus::Failed);

    let queue = mgr.list().unwrap();
    assert_eq!(queue[0].attempts, 2);
    assert_eq!(queue[0].status, OfferStatus::Failed);
}

#[tokio::test]
async fn dry_run_and_mock_claims_stay_isolated_from_real_library_and_savings() {
    let store = VaultStore::open_in_memory().unwrap();
    let offer_dry = valid_offer("dry-1", 800_100);
    let offer_mock = valid_offer("mock-1", 800_101);
    store
        .upsert_offers(&[offer_dry.clone(), offer_mock.clone()])
        .unwrap();

    let dry_provider = Arc::new(DryRunClaimProvider);
    assert!(dry_provider.is_simulated());
    let dry_mgr = ClaimQueueManager::new(store.clone(), dry_provider, 3);
    dry_mgr
        .enqueue(&offer_dry, ClaimMode::AssistedClaim)
        .unwrap();
    let dry_res = dry_mgr
        .step_next(ClaimMode::AssistedClaim, "US")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(dry_res.status, OfferStatus::Claimed);
    assert!(dry_res.is_simulated);

    let mock_provider = Arc::new(MockClaimProvider::with_outcome(
        OfferStatus::Claimed,
        Some("mock test".to_string()),
    ));
    assert!(mock_provider.is_simulated());
    let mock_mgr = ClaimQueueManager::new(store.clone(), mock_provider, 3);
    mock_mgr
        .enqueue(&offer_mock, ClaimMode::AssistedClaim)
        .unwrap();
    let mock_res = mock_mgr
        .step_next(ClaimMode::AssistedClaim, "US")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(mock_res.status, OfferStatus::Claimed);
    assert!(mock_res.is_simulated);

    assert_eq!(store.list_claimed_library().unwrap(), Vec::new());
    let stats = store.compute_statistics().unwrap();
    assert_eq!(stats.claimed_games, 0);
    assert_eq!(stats.verified_savings_cents, 0);
    assert_eq!(store.list_claim_history(50, false).unwrap(), Vec::new());
    assert_eq!(store.list_claim_history(50, true).unwrap().len(), 2);
}

#[derive(Clone, Default)]
struct SharedBuffer {
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.bytes
            .lock()
            .map_err(|_| io::Error::other("buffer lock poisoned"))?
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for SharedBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[test]
fn tracing_redacts_api_keys_and_session_tokens_from_emitted_logs() {
    let buffer = SharedBuffer::default();
    let redacting = RedactingMakeWriter::new(buffer.clone());
    let subscriber = tracing_subscriber::fmt()
        .with_writer(redacting)
        .with_ansi(false)
        .json()
        .finish();

    let api_secret = "STEAM_API_KEY_999111222";
    let itad_secret = "ITAD_API_KEY_888333444";
    let session_cookie = "SESSION_COOKIE_SECRET_ZZZ";
    let bearer_token = "BEARER_TOKEN_SECRET_YYY";
    let openid_sig = "OPENID_SIG_SECRET_XXX";

    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(
            url = format!(
                "https://api.steampowered.com/?api_key={api_secret}&openid.sig={openid_sig}"
            ),
            "dispatching request"
        );
        tracing::warn!(
            "headers itad-api-key: {itad_secret}; sessionid={session_cookie}; Authorization: Bearer {bearer_token}"
        );
    });

    let captured = String::from_utf8(buffer.bytes.lock().unwrap().clone()).unwrap();
    assert!(!captured.contains(api_secret));
    assert!(!captured.contains(itad_secret));
    assert!(!captured.contains(session_cookie));
    assert!(!captured.contains(bearer_token));
    assert!(!captured.contains(openid_sig));
    assert!(captured.contains("[REDACTED]"));
}
