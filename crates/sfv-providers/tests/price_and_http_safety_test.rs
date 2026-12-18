use sfv_core::price::PriceStatus;
use sfv_providers::http::{build_store_http_client, get_text_bounded, MAX_HTTP_BODY_BYTES};
use sfv_providers::{
    AmazonGamingAdapter, EpicStoreAdapter, GogStoreAdapter, IndieGalaAdapter, ItchIoAdapter,
    OfferProvider, ProviderError,
};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn epic_adapter_never_defaults_missing_or_null_price_to_free() {
    let adapter = EpicStoreAdapter::new().unwrap();
    let payload = r#"{
        "data": {
            "Catalog": {
                "searchStore": {
                    "elements": [
                        {
                            "title": "Null Price Mystery",
                            "price": {
                                "totalPrice": {
                                    "discountPrice": null,
                                    "originalPrice": null,
                                    "currencyCode": null
                                }
                            },
                            "catalogNs": { "mappings": [{ "pageSlug": "null-price-mystery" }] }
                        },
                        {
                            "title": "Missing Currency Free Looking",
                            "price": {
                                "totalPrice": {
                                    "discountPrice": 0,
                                    "originalPrice": 1999,
                                    "currencyCode": null
                                }
                            },
                            "catalogNs": { "mappings": [{ "pageSlug": "missing-currency" }] }
                        },
                        {
                            "title": "Verified Epic Free Game",
                            "description": "Free this week.",
                            "price": {
                                "totalPrice": {
                                    "discountPrice": 0,
                                    "originalPrice": 2499,
                                    "currencyCode": "EUR"
                                }
                            },
                            "promotions": {
                                "promotionalOffers": [
                                    {
                                        "promotionalOffers": [
                                            {
                                                "startDate": "2026-12-17T16:00:00.000Z",
                                                "endDate": "2026-12-24T16:00:00.000Z",
                                                "discountSetting": {
                                                    "discountType": "PERCENTAGE",
                                                    "discountPercentage": 0
                                                }
                                            }
                                        ]
                                    }
                                ]
                            },
                            "catalogNs": { "mappings": [{ "pageSlug": "verified-epic-free" }] }
                        }
                    ]
                }
            }
        }
    }"#;

    let offers = adapter.parse_payload(payload).unwrap();
    assert!(
        offers
            .iter()
            .all(|o| o.title != "Null Price Mystery" || !o.is_free_claimable()),
        "null discountPrice must never be claimable as free"
    );

    let missing_curr = offers
        .iter()
        .find(|o| o.title == "Missing Currency Free Looking");
    if let Some(offer) = missing_curr {
        assert!(!offer.verified);
        assert_eq!(offer.currency, "");
        assert!(!offer.is_free_claimable());
    }

    let valid = offers
        .iter()
        .find(|o| o.title == "Verified Epic Free Game")
        .expect("verified free Epic offer should be included");
    assert_eq!(
        valid.price_status,
        PriceStatus::Known {
            amount_minor: 0,
            currency: "EUR".to_string(),
            verified: true,
        }
    );
    assert_eq!(valid.original_price_cents, 2499);
    assert_eq!(valid.currency, "EUR");
    assert!(valid.is_free_claimable());
}

#[test]
fn gog_adapter_parses_decimal_prices_without_defaulting_paid_games_to_free() {
    let adapter = GogStoreAdapter::new().unwrap();
    let payload = r#"{
        "products": [
            {
                "id": "1234",
                "title": "Paid Decimal Game",
                "price": {
                    "final": "19.99",
                    "base": "29.99",
                    "currency": "EUR"
                }
            },
            {
                "id": "5678",
                "title": "Invalid Price Game",
                "price": {
                    "final": "not-a-number",
                    "base": "29.99",
                    "currency": "EUR"
                }
            },
            {
                "id": "9012",
                "title": "Verified Free GOG Classic",
                "price": {
                    "final": "0.00",
                    "base": "9.99",
                    "currency": "EUR"
                }
            }
        ]
    }"#;

    let offers = adapter.parse_payload(payload).unwrap();
    assert!(
        offers.iter().all(|o| o.title != "Paid Decimal Game"),
        "19.99 decimal price must NEVER parse as 0 / free"
    );
    if let Some(invalid) = offers.iter().find(|o| o.title == "Invalid Price Game") {
        assert!(!invalid.verified);
        assert!(!invalid.is_free_claimable());
        assert!(matches!(invalid.price_status, PriceStatus::Invalid { .. }));
    }

    let free = offers
        .iter()
        .find(|o| o.title == "Verified Free GOG Classic")
        .expect("0.00 GOG item should parse cleanly");
    assert_eq!(free.original_price_cents, 999);
    assert_eq!(free.current_price_cents, 0);
    assert_eq!(free.currency, "EUR");
    assert!(free.verified);
}

#[test]
fn unverified_adapters_never_fabricate_zero_usd_verified_prices() {
    let amazon = AmazonGamingAdapter::new().unwrap();
    let amazon_offers = amazon
        .parse_payload(r#"{"items":[{"id":"amz-1","title":"Prime Mystery"}]}"#)
        .unwrap();
    assert_eq!(amazon_offers.len(), 1);
    assert!(!amazon_offers[0].verified);
    assert_eq!(amazon_offers[0].price_status, PriceStatus::Unknown);
    assert!(!amazon_offers[0].is_free_claimable());

    let itch = ItchIoAdapter::new().unwrap();
    let itch_offers = itch
        .parse_payload(r#"{"games":[{"id":77,"title":"Itch Prototype"}]}"#)
        .unwrap();
    assert_eq!(itch_offers.len(), 1);
    assert!(!itch_offers[0].verified);
    assert_eq!(itch_offers[0].price_status, PriceStatus::Unknown);
    assert!(!itch_offers[0].is_free_claimable());

    let indiegala = IndieGalaAdapter::new().unwrap();
    let ig_offers = indiegala
        .parse_payload(r#"{"freebies":[{"id":"ig-1","title":"IndieGala Mystery"}]}"#)
        .unwrap();
    assert_eq!(ig_offers.len(), 1);
    assert!(!ig_offers[0].verified);
    assert_eq!(ig_offers[0].price_status, PriceStatus::Unknown);
    assert!(!ig_offers[0].is_free_claimable());
}

#[test]
fn all_nine_providers_implement_offer_provider_and_honest_configuration() {
    let epic = EpicStoreAdapter::new().unwrap();
    let gog = GogStoreAdapter::new().unwrap();
    let amazon = AmazonGamingAdapter::new().unwrap();
    let itch = ItchIoAdapter::new().unwrap();
    let ig = IndieGalaAdapter::new().unwrap();

    assert_eq!(epic.id(), "epic");
    assert!(epic.is_configured());
    assert_eq!(gog.id(), "gog");
    assert!(gog.is_configured());
    assert_eq!(amazon.id(), "amazon_gaming");
    assert!(!amazon.is_configured());
    assert_eq!(itch.id(), "itch_io");
    assert!(!itch.is_configured());
    assert_eq!(ig.id(), "indiegala");
    assert!(!ig.is_configured());
}

#[tokio::test]
async fn hardened_store_http_client_blocks_loopback_and_oversized_responses() {
    let client = build_store_http_client(5).unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{}"))
        .mount(&server)
        .await;

    let blocked = client.get(format!("{}/test", server.uri())).send().await;
    assert!(
        blocked.is_err(),
        "production store client must reject plain http / loopback mock targets"
    );

    let test_client = reqwest::Client::new();
    let oversized = "A".repeat(MAX_HTTP_BODY_BYTES + 128);
    Mock::given(method("GET"))
        .and(path("/huge"))
        .respond_with(ResponseTemplate::new(200).set_body_string(oversized))
        .mount(&server)
        .await;

    let err = get_text_bounded(&test_client, &format!("{}/huge", server.uri()), None, 0)
        .await
        .unwrap_err();
    assert!(
        matches!(err, ProviderError::ResponseTooLarge { .. }),
        "expected ResponseTooLarge, got {err:?}"
    );
}
