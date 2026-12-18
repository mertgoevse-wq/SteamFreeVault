use sfv_core::gamedna::{
    evaluate_game_match, GameDnaCandidate, GameDnaEdge, GameDnaRelationType, ManualOverrideAction,
    MatchConfidence,
};
use sfv_core::universal_ids::{
    BundleId, CanonicalGameId, DeveloperId, EditionId, FranchiseId, PublisherId, StoreId,
};

#[test]
fn gamedna_typed_ids_and_all_eleven_relations_exist() {
    let canonical = CanonicalGameId::new("gdna-celeste");
    let edition = EditionId::new("ed-celeste-standard");
    let bundle = BundleId::new("bundle-indie-2026");
    let franchise = FranchiseId::new("fr-celeste");
    let dev = DeveloperId::new("dev-maddy-makes-games");
    let pub_id = PublisherId::new("pub-maddy-makes-games");

    assert_eq!(canonical.as_str(), "gdna-celeste");
    assert_eq!(edition.as_str(), "ed-celeste-standard");
    assert_eq!(bundle.as_str(), "bundle-indie-2026");
    assert_eq!(franchise.as_str(), "fr-celeste");
    assert_eq!(dev.as_str(), "dev-maddy-makes-games");
    assert_eq!(pub_id.as_str(), "pub-maddy-makes-games");

    let relations = [
        GameDnaRelationType::SameGame,
        GameDnaRelationType::AlternativeEdition,
        GameDnaRelationType::Remaster,
        GameDnaRelationType::Remake,
        GameDnaRelationType::Sequel,
        GameDnaRelationType::Prequel,
        GameDnaRelationType::DlcOf,
        GameDnaRelationType::IncludedInBundle,
        GameDnaRelationType::SoundtrackOf,
        GameDnaRelationType::DemoOf,
        GameDnaRelationType::RequiresBaseGame,
    ];
    assert_eq!(relations.len(), 11);
}

#[test]
fn similar_title_alone_never_auto_merges_into_confirmed() {
    let left = GameDnaCandidate {
        store_id: StoreId::Steam,
        external_id: Some("steam:100".to_string()),
        title: "Shadow Horizon".to_string(),
        developer: Some("Studio Alpha".to_string()),
        publisher: Some("Publisher One".to_string()),
        release_year: Some(2019),
        edition: Some("Standard".to_string()),
        platform: Some("Windows".to_string()),
        product_type: Some("game".to_string()),
    };
    let right_different_game = GameDnaCandidate {
        store_id: StoreId::Epic,
        external_id: Some("epic:other".to_string()),
        title: "Shadow Horizon".to_string(),
        developer: Some("Studio Beta".to_string()),
        publisher: Some("Publisher Two".to_string()),
        release_year: Some(2024),
        edition: Some("Standard".to_string()),
        platform: Some("Windows".to_string()),
        product_type: Some("game".to_string()),
    };

    let verdict = evaluate_game_match(&left, &right_different_game);
    assert_ne!(verdict.confidence, MatchConfidence::Confirmed);
    assert_ne!(verdict.confidence, MatchConfidence::HighConfidence);
    assert!(matches!(
        verdict.confidence,
        MatchConfidence::PossibleMatch | MatchConfidence::Unknown
    ));
}

#[test]
fn multi_signal_corroboration_produces_high_confidence_and_preserves_store_license_boundary() {
    let steam_copy = GameDnaCandidate {
        store_id: StoreId::Steam,
        external_id: Some("steam:504230".to_string()),
        title: "Celeste!".to_string(),
        developer: Some("Maddy Makes Games".to_string()),
        publisher: Some("Maddy Makes Games".to_string()),
        release_year: Some(2018),
        edition: Some("Standard Edition".to_string()),
        platform: Some("Windows".to_string()),
        product_type: Some("game".to_string()),
    };
    let gog_copy = GameDnaCandidate {
        store_id: StoreId::Gog,
        external_id: Some("gog:145622".to_string()),
        title: "Celeste".to_string(),
        developer: Some("Maddy Makes Games".to_string()),
        publisher: Some("Maddy Makes Games".to_string()),
        release_year: Some(2018),
        edition: Some("Standard".to_string()),
        platform: Some("Windows".to_string()),
        product_type: Some("game".to_string()),
    };

    let verdict = evaluate_game_match(&steam_copy, &gog_copy);
    assert_eq!(verdict.confidence, MatchConfidence::HighConfidence);
    assert!(!verdict.cross_store_license_compatible);
    assert!(verdict.signals.len() >= 3);
}

#[test]
fn manual_override_reject_and_undo_restores_previous_confidence() {
    let mut edge = GameDnaEdge::new(
        CanonicalGameId::new("gdna-1"),
        "epic:celeste",
        GameDnaRelationType::SameGame,
        MatchConfidence::PossibleMatch,
    );
    let undo_token = edge.apply_manual_override(ManualOverrideAction::Reject, "user correction");
    assert_eq!(edge.confidence, MatchConfidence::Rejected);
    assert!(edge.is_manual_override);

    edge.undo_override(&undo_token);
    assert_eq!(edge.confidence, MatchConfidence::PossibleMatch);
    assert!(!edge.is_manual_override);
}
