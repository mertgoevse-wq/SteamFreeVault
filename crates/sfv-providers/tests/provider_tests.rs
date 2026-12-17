use std::sync::Arc;

use sfv_core::{OfferCategory, ProviderHealthStatus, VerificationStatus};
use sfv_providers::{
    AuthorizedFeedProvider, GamerPowerProvider, ItadProvider, OfferProvider, ProviderError,
    ProviderRegistry, SteamStoreProvider,
};
use sfv_storage::{OfferFilter, VaultStore};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const GP_FIXTURE: &str = include_str!("../../../tests/fixtures/gamerpower_steam.json");
const STEAM_FEAT_FIXTURE: &str =
    include_str!("../../../tests/fixtures/steam_featuredcategories.json");
const STEAM_APPDETAILS_FIXTURE: &str =
    include_str!("../../../tests/fixtures/steam_appdetails.json");
const ITAD_FIXTURE: &str = include_str!("../../../tests/fixtures/itad_giveaways.json");
const RSS_FIXTURE: &str = include_str!("../../../tests/fixtures/rss_giveaways.xml");

#[test]
fn parses_gamerpower_and_extracts_steam_ids_and_categories() {
    let provider = GamerPowerProvider::new(None).unwrap();
    let offers = provider.parse_payload(GP_FIXTURE).unwrap();
    assert_eq!(offers.len(), 3);

    assert_eq!(offers[0].steam_app_id, Some(245_600));
    assert_eq!(offers[0].category, OfferCategory::FreeToKeep);
    assert_eq!(offers[0].original_price_cents, Some(1999));

    assert_eq!(offers[1].steam_app_id, Some(245_610));
    assert_eq!(offers[1].category, OfferCategory::FreeDlc);

    assert_eq!(offers[2].category, OfferCategory::Playtest);
    assert!(offers[2].category.is_excluded_by_default());
}

#[test]
fn parses_steam_featured_and_ignores_one_cent_items() {
    let steam = SteamStoreProvider::new(None).unwrap();
    let offers = steam.parse_featured_payload(STEAM_FEAT_FIXTURE).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].steam_app_id, Some(310_100));
    assert_eq!(offers[0].current_price_cents, Some(0));
}

#[test]
fn parses_steam_appdetails_with_required_base_game() {
    let steam = SteamStoreProvider::new(None).unwrap();
    let dlc = steam
        .parse_app_details(245_610, STEAM_APPDETAILS_FIXTURE)
        .unwrap()
        .unwrap();
    assert_eq!(dlc.content_type, "dlc");
    assert_eq!(dlc.required_base_app_id, Some(245_600));
}

#[tokio::test]
async fn feed_provider_refuses_hosts_that_resolve_into_private_space() {
    // wiremock answers on http://127.0.0.1:<port>, exactly the shape of a feed
    // URL that points at an internal service. The hardened feed client must
    // never fetch it, even though the mock would answer happily.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/feed.xml"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RSS_FIXTURE))
        .mount(&server)
        .await;

    let provider = AuthorizedFeedProvider::new(vec![format!("{}/feed.xml", server.uri())])
        .expect("client builds");
    let err = provider.fetch_offers("DE").await.unwrap_err();
    assert!(
        matches!(err, ProviderError::Core(_)),
        "http:// feed URL must be rejected before any request, got {err:?}"
    );

    let https_loopback =
        AuthorizedFeedProvider::new(vec!["https://127.0.0.1/feed.xml".to_string()]).unwrap();
    assert!(https_loopback.fetch_offers("DE").await.is_err());
    assert!(https_loopback.health_check("DE").await.is_err());
}

#[test]
fn parses_itad_and_rss_fixtures_and_reports_unconfigured_state() {
    let itad_unconf = ItadProvider::new(None, None).unwrap();
    assert!(!itad_unconf.is_configured());

    let itad_conf = ItadProvider::new(Some("demo-key".to_string()), None).unwrap();
    let itad_offers = itad_conf.parse_giveaways(ITAD_FIXTURE).unwrap();
    assert_eq!(itad_offers.len(), 1);
    assert_eq!(itad_offers[0].steam_app_id, Some(551_200));

    let feed = AuthorizedFeedProvider::new(vec![]).unwrap();
    assert!(!feed.is_configured());
    let rss_offers = feed.parse_rss_xml(RSS_FIXTURE).unwrap();
    assert_eq!(rss_offers.len(), 1);
    assert_eq!(rss_offers[0].steam_app_id, Some(772_200));
}

#[test]
fn rss_decodes_entities_without_losing_surrounding_text() {
    let feed = AuthorizedFeedProvider::new(vec![]).unwrap();
    let offers = feed
        .parse_rss_xml(
            "<rss><channel><item><title>Rock &amp; Roll &#x26; More &#33;</title><link>https://store.steampowered.com/app/772200/</link><description>Keep &lt;this&gt; game</description></item></channel></rss>",
        )
        .unwrap();

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Rock  Roll  More ");
    assert_eq!(offers[0].description, "Keep this game");
}

#[test]
fn rss_preserves_cdata_as_literal_text() {
    let feed = AuthorizedFeedProvider::new(vec![]).unwrap();
    let offers = feed
        .parse_rss_xml(
            "<rss><channel><item><title><![CDATA[Rock &amp; Roll]]></title><link>https://store.steampowered.com/app/772200/</link><description><![CDATA[Keep <this> game]]></description></item></channel></rss>",
        )
        .unwrap();

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Rock &amp; Roll");
    assert_eq!(offers[0].description, "Keep <this> game");
}

#[test]
fn atom_decodes_link_attribute_entities() {
    let feed = AuthorizedFeedProvider::new(vec![]).unwrap();
    let offers = feed
        .parse_rss_xml(
            "<feed><entry><title>Free game</title><link href=\"https://store.steampowered.com/app/772200/?a=1&amp;b=2\"/><summary>Keep this game</summary></entry></feed>",
        )
        .unwrap();

    assert_eq!(offers.len(), 1);
    assert_eq!(
        offers[0].store_url,
        "https://store.steampowered.com/app/772200/?a=1&b=2"
    );
}

#[tokio::test]
async fn registry_scans_mock_servers_deduplicates_and_enriches_dlc_base_game() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/giveaways"))
        .respond_with(ResponseTemplate::new(200).set_body_string(GP_FIXTURE))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/featuredcategories"))
        .respond_with(ResponseTemplate::new(200).set_body_string(STEAM_FEAT_FIXTURE))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/appdetails"))
        .respond_with(ResponseTemplate::new(200).set_body_string(STEAM_APPDETAILS_FIXTURE))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/giveaways/list/v2"))
        .and(header("ITAD-API-Key", "test-key"))
        .respond_with(ResponseTemplate::new(200).set_body_string(ITAD_FIXTURE))
        .mount(&server)
        .await;

    let gp = Arc::new(GamerPowerProvider::new(Some(server.uri())).unwrap());
    let steam = Arc::new(SteamStoreProvider::new(Some(server.uri())).unwrap());
    let steam_verifier = SteamStoreProvider::new(Some(server.uri())).unwrap();
    let itad =
        Arc::new(ItadProvider::new(Some("test-key".to_string()), Some(server.uri())).unwrap());
    let feeds_unconf = Arc::new(AuthorizedFeedProvider::new(vec![]).unwrap());

    let registry = ProviderRegistry::new(vec![gp, steam, itad, feeds_unconf], Some(steam_verifier));
    let store = VaultStore::open_in_memory().unwrap();

    let summary = registry.run_scan(&store, "DE", true, None).await.unwrap();
    assert_eq!(summary.providers_succeeded, 3);
    assert_eq!(summary.providers_skipped_unconfigured, 1);

    let offers = store
        .list_offers(&OfferFilter {
            include_excluded_defaults: false,
            ..OfferFilter::default()
        })
        .unwrap();
    assert_eq!(offers.len(), 4);

    let dlc = offers
        .iter()
        .find(|o| o.steam_app_id == Some(245_610))
        .unwrap();
    assert_eq!(dlc.required_base_app_id, Some(245_600));
    assert_eq!(dlc.verification_status, VerificationStatus::Verified);
}

#[tokio::test]
async fn gamerpower_defaults_to_steam_platform_scope() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/giveaways"))
        .and(query_param("platform", "steam"))
        .respond_with(ResponseTemplate::new(200).set_body_string(GP_FIXTURE))
        .mount(&server)
        .await;

    let gp = GamerPowerProvider::new(Some(server.uri())).unwrap();
    let offers = gp.fetch_offers("DE").await.unwrap();
    assert_eq!(offers.len(), 3);
}

#[tokio::test]
async fn gamerpower_uses_configured_platform_scope_in_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/giveaways"))
        .and(query_param("platform", "steam,gog,epic-games-store"))
        .respond_with(ResponseTemplate::new(200).set_body_string(GP_FIXTURE))
        .mount(&server)
        .await;

    let gp = GamerPowerProvider::new(Some(server.uri()))
        .unwrap()
        .with_platforms(vec![
            "steam".to_string(),
            "gog".to_string(),
            "epic-games-store".to_string(),
        ]);
    let offers = gp.fetch_offers("DE").await.unwrap();
    assert_eq!(offers.len(), 3);
}

#[test]
fn gamerpower_platform_scope_filters_payload_items() {
    let gog_only = GamerPowerProvider::new(None)
        .unwrap()
        .with_platforms(vec!["gog".to_string()]);
    assert_eq!(gog_only.parse_payload(GP_FIXTURE).unwrap(), Vec::new());

    let epic_and_steam = GamerPowerProvider::new(None)
        .unwrap()
        .with_platforms(vec!["epic-games-store".to_string(), "steam".to_string()]);
    assert_eq!(epic_and_steam.parse_payload(GP_FIXTURE).unwrap().len(), 3);
}

#[test]
fn gamerpower_empty_platform_list_falls_back_to_steam() {
    let provider = GamerPowerProvider::new(None)
        .unwrap()
        .with_platforms(vec!["  ".to_string()]);
    assert_eq!(provider.platform_scope(), vec!["steam".to_string()]);
    assert_eq!(provider.parse_payload(GP_FIXTURE).unwrap().len(), 3);
}

#[tokio::test]
async fn rate_limited_provider_marks_health_and_propagates_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/giveaways"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "45")
                .set_body_string("rate limit"),
        )
        .mount(&server)
        .await;

    let gp = Arc::new(GamerPowerProvider::new(Some(server.uri())).unwrap());
    let err = gp.fetch_offers("US").await.unwrap_err();
    match err {
        ProviderError::RateLimited { retry_after_secs } => assert_eq!(retry_after_secs, 45),
        other => panic!("expected RateLimited, got {other:?}"),
    }

    let registry = ProviderRegistry::new(vec![gp], None);
    let store = VaultStore::open_in_memory().unwrap();
    let summary = registry.run_scan(&store, "US", false, None).await.unwrap();
    assert_eq!(summary.providers_failed, 1);

    let stats = store.list_providers().unwrap();
    assert_eq!(stats[0].health, ProviderHealthStatus::RateLimited);
}

#[test]
fn parses_epic_free_games_payload() {
    let adapter = sfv_providers::EpicStoreAdapter::new().unwrap();
    let fixture = r#"{
        "data": {
            "Catalog": {
                "searchStore": {
                    "elements": [
                        {
                            "title": "Submerged",
                            "description": "Explore ancient ruins.",
                            "keyImages": [{"type": "Thumbnail", "url": "https://epic.com/img.jpg"}],
                            "price": {
                                "totalPrice": {
                                    "discountPrice": 0,
                                    "originalPrice": 1499,
                                    "currencyCode": "USD"
                                }
                            },
                            "catalogNs": {"mappings": [{"pageSlug": "submerged-slug"}]}
                        }
                    ]
                }
            }
        }
    }"#;
    let offers = adapter.parse_payload(fixture).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Submerged");
    assert_eq!(offers[0].store_id, sfv_core::StoreId::Epic);
    assert_eq!(offers[0].current_price_cents, 0);
    assert_eq!(offers[0].original_price_cents, 1499);
}

#[test]
fn parses_gog_free_games_payload() {
    let adapter = sfv_providers::GogStoreAdapter::new().unwrap();
    let fixture = r#"{
        "products": [
            {
                "id": "1234567890",
                "title": "Beneath a Steel Sky",
                "price": {
                    "final": "0",
                    "base": "599",
                    "currency": "USD"
                }
            }
        ]
    }"#;
    let offers = adapter.parse_payload(fixture).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Beneath a Steel Sky");
    assert_eq!(offers[0].store_id, sfv_core::StoreId::Gog);
    assert_eq!(offers[0].current_price_cents, 0);
    assert_eq!(offers[0].original_price_cents, 599);
}

#[test]
fn parses_itch_payload() {
    let adapter = sfv_providers::ItchIoAdapter::new().unwrap();
    let fixture = r#"{
        "games": [
            {
                "id": 999,
                "title": "Itch Free Game",
                "url": "https://example.itch.io/game",
                "price": "0"
            }
        ]
    }"#;
    let offers = adapter.parse_payload(fixture).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Itch Free Game");
    assert_eq!(offers[0].store_id, sfv_core::StoreId::ItchIo);
    assert_eq!(offers[0].current_price_cents, 0);
}

#[test]
fn parses_amazon_payload() {
    let adapter = sfv_providers::AmazonGamingAdapter::new().unwrap();
    let fixture = r#"{
        "items": [
            {
                "id": "amz-1",
                "title": "Prime Game",
                "price": "0"
            }
        ]
    }"#;
    let offers = adapter.parse_payload(fixture).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "Prime Game");
    assert_eq!(offers[0].store_id, sfv_core::StoreId::AmazonGaming);
    assert_eq!(offers[0].current_price_cents, 0);
}

#[test]
fn parses_indiegala_payload() {
    let adapter = sfv_providers::IndieGalaAdapter::new().unwrap();
    let fixture = r#"{
        "freebies": [
            {
                "id": "ig-1",
                "title": "IndieGala Free Game"
            }
        ]
    }"#;
    let offers = adapter.parse_payload(fixture).unwrap();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].title, "IndieGala Free Game");
    assert_eq!(offers[0].store_id, sfv_core::StoreId::IndieGala);
    assert_eq!(offers[0].current_price_cents, 0);
}
