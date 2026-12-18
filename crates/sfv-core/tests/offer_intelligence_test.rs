use chrono::{Duration, Utc};
use sfv_core::offer_type::{OfferEvidence, OfferKind, OfferTrustLevel};
use sfv_core::price::{parse_price_minor_units, verifiable_savings_minor, PriceStatus};

#[test]
fn price_status_distinguishes_known_unknown_invalid_and_not_applicable() {
    let free = PriceStatus::known_minor(0, "EUR", true);
    assert!(free.is_verified_free());
    assert!(free.is_known());
    assert_eq!(free.minor_units(), Some(0));

    let paid = PriceStatus::known_minor(1999, "EUR", true);
    assert!(!paid.is_verified_free());
    assert!(paid.is_known());
    assert_eq!(paid.minor_units(), Some(1999));

    let unknown = PriceStatus::Unknown;
    assert!(!unknown.is_verified_free());
    assert!(!unknown.is_known());
    assert_eq!(unknown.minor_units(), None);

    let invalid = PriceStatus::Invalid {
        raw: "bad-price".to_string(),
    };
    assert!(!invalid.is_verified_free());
    assert!(!invalid.is_known());
    assert_eq!(invalid.minor_units(), None);

    let na = PriceStatus::NotApplicable;
    assert!(!na.is_verified_free());
    assert!(!na.is_known());
    assert_eq!(na.minor_units(), None);
}

#[test]
fn decimal_price_parser_uses_exact_integer_minor_units_without_floats() {
    assert_eq!(
        parse_price_minor_units(Some("19.99"), "USD", 2, true),
        PriceStatus::Known {
            amount_minor: 1999,
            currency: "USD".to_string(),
            verified: true,
        }
    );
    assert_eq!(
        parse_price_minor_units(Some("0.00"), "EUR", 2, true),
        PriceStatus::Known {
            amount_minor: 0,
            currency: "EUR".to_string(),
            verified: true,
        }
    );
    assert_eq!(
        parse_price_minor_units(Some("0"), "EUR", 2, true),
        PriceStatus::Known {
            amount_minor: 0,
            currency: "EUR".to_string(),
            verified: true,
        }
    );
    assert_eq!(
        parse_price_minor_units(Some("1500"), "JPY", 0, true),
        PriceStatus::Known {
            amount_minor: 1500,
            currency: "JPY".to_string(),
            verified: true,
        }
    );
    assert_eq!(
        parse_price_minor_units(None, "USD", 2, true),
        PriceStatus::Unknown
    );
    assert_eq!(
        parse_price_minor_units(Some("   "), "USD", 2, true),
        PriceStatus::Unknown
    );
    assert_eq!(
        parse_price_minor_units(Some("19.99"), "", 2, true),
        PriceStatus::Unknown
    );
    assert!(matches!(
        parse_price_minor_units(Some("-5.00"), "USD", 2, true),
        PriceStatus::Invalid { .. }
    ));
    assert!(matches!(
        parse_price_minor_units(Some("free"), "USD", 2, true),
        PriceStatus::Invalid { .. }
    ));
}

#[test]
fn unknown_original_price_never_produces_fabricated_savings() {
    let cur = PriceStatus::known_minor(0, "EUR", true);
    assert_eq!(verifiable_savings_minor(&PriceStatus::Unknown, &cur), None);
    assert_eq!(
        verifiable_savings_minor(
            &PriceStatus::Invalid {
                raw: "nan".to_string()
            },
            &cur
        ),
        None
    );
    assert_eq!(
        verifiable_savings_minor(&PriceStatus::NotApplicable, &cur),
        None
    );

    let orig_usd = PriceStatus::known_minor(1499, "USD", true);
    assert_eq!(verifiable_savings_minor(&orig_usd, &cur), None);

    let unverified_cur = PriceStatus::known_minor(0, "EUR", false);
    let orig_eur = PriceStatus::known_minor(1499, "EUR", true);
    assert_eq!(verifiable_savings_minor(&orig_eur, &unverified_cur), None);

    assert_eq!(verifiable_savings_minor(&orig_eur, &cur), Some(1499));
}

#[test]
fn offer_kind_and_evidence_capture_full_model_and_missing_fields() {
    let kinds = [
        OfferKind::FreeToKeep,
        OfferKind::FreeToPlay,
        OfferKind::FreeWeekend,
        OfferKind::Trial,
        OfferKind::Giveaway,
        OfferKind::ExternalKey,
        OfferKind::DrmFreeDownload,
        OfferKind::SubscriptionAccess,
        OfferKind::DlcGiveaway,
        OfferKind::Bundle,
        OfferKind::Discount,
        OfferKind::Unknown,
    ];
    assert_eq!(kinds.len(), 12);
    assert!(OfferKind::FreeToKeep.grants_permanent_license());
    assert!(OfferKind::DrmFreeDownload.grants_permanent_license());
    assert!(!OfferKind::FreeWeekend.grants_permanent_license());
    assert!(!OfferKind::Trial.grants_permanent_license());
    assert!(!OfferKind::SubscriptionAccess.grants_permanent_license());
    assert!(!OfferKind::Unknown.grants_permanent_license());

    let checked_at = Utc::now();
    let evidence = OfferEvidence {
        source: "epic_store".to_string(),
        checked_at,
        starts_at: Some(checked_at - Duration::hours(2)),
        ends_at: Some(checked_at + Duration::hours(48)),
        trust_level: OfferTrustLevel::Unverified,
        membership_required: None,
        tax_included: None,
        missing_fields: vec!["original_price".to_string(), "currency".to_string()],
    };
    assert!(!evidence.is_confirmed_free_opportunity());
}
