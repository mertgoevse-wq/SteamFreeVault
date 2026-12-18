use chrono::{TimeZone, Utc};
use sfv_core::hardware::HardwareProfile;
use sfv_storage::aurora_intelligence::{
    BacklogEntryRecord, BundleItemRecord, BundleRecord, CanonicalGameRecord,
    ClaimEvidenceHistoryRecord, CollectionRecord, DealAgentPreferencesRecord,
    GameDnaRelationRecord, GameJournalEntryRecord, MediaCacheIndexRecord, NotificationCenterRecord,
    PriceObservationRecord, ReversibleActionRecord, SavedFilterRecord,
};
use sfv_storage::VaultStore;

fn seed_hades(store: &VaultStore) -> Result<(), Box<dyn std::error::Error>> {
    let now = Utc::now();
    store.upsert_canonical_game(&CanonicalGameRecord {
        id: "canon-hades".to_string(),
        canonical_title: "Hades".to_string(),
        normalized_title: "hades".to_string(),
        release_date: Some("2020-09-17".to_string()),
        developer_id: Some("dev-supergiant".to_string()),
        publisher_id: Some("pub-supergiant".to_string()),
        franchise_id: Some("fran-hades".to_string()),
        genres: vec!["roguelike".to_string(), "action".to_string()],
        platforms: vec!["windows".to_string(), "macos".to_string()],
        min_reqs_json: None,
        rec_reqs_json: None,
        linux_compat: "compatibility_layer".to_string(),
        cover_url: Some("https://cdn.example/hades.png".to_string()),
        hero_url: None,
        description: "Rogue-like dungeon crawler.".to_string(),
        metadata_source: "local".to_string(),
        updated_at: now,
    })?;
    Ok(())
}

#[test]
fn canonical_gamedna_evidence_bundles_and_prices_roundtrip() {
    let store = VaultStore::open_in_memory().unwrap();
    let now = Utc::now();
    seed_hades(&store).unwrap();

    let loaded_game = store.get_canonical_game("canon-hades").unwrap().unwrap();
    assert_eq!(loaded_game.canonical_title, "Hades");
    assert_eq!(loaded_game.genres, vec!["roguelike", "action"]);
    assert_eq!(store.list_canonical_games().unwrap().len(), 1);

    let rel_id = store
        .insert_gamedna_relation(&GameDnaRelationRecord {
            id: 0,
            from_game_id: "canon-hades".to_string(),
            to_id: "steam-1145360".to_string(),
            relation_type: "same_game".to_string(),
            confidence: "confirmed".to_string(),
            source: "steam".to_string(),
            is_manual_override: false,
            override_note: None,
            updated_at: now,
        })
        .unwrap();
    store
        .update_gamedna_relation_override(rel_id, "confirmed", true, Some("Verified manually"))
        .unwrap();
    let rels = store.list_gamedna_relations("canon-hades").unwrap();
    assert_eq!(rels.len(), 1);
    assert!(rels[0].is_manual_override);

    store
        .insert_claim_evidence(&ClaimEvidenceHistoryRecord {
            id: 0,
            offer_id: "offer-1".to_string(),
            store_id: "steam".to_string(),
            account_id: Some("acc-1".to_string()),
            source_provider: "steam_store".to_string(),
            validated_at: now,
            verified_price_minor: Some(0),
            currency: Some("EUR".to_string()),
            price_status: "known_verified_free".to_string(),
            user_decision: "approved_open".to_string(),
            claim_mode: "assisted_claim".to_string(),
            action_result: "store_page_opened".to_string(),
            ownership_confirmed: false,
            error_reason: None,
            next_check_at: None,
        })
        .unwrap();
    let evidence = store.list_claim_evidence(Some("offer-1"), 10).unwrap();
    assert_eq!(evidence.len(), 1);
    assert!(!evidence[0].ownership_confirmed);

    store
        .upsert_bundle(&BundleRecord {
            id: "bundle-1".to_string(),
            title: "Supergiant Classics".to_string(),
            store_id: "humble_bundle".to_string(),
            bundle_price_minor: Some(1200),
            currency: Some("EUR".to_string()),
            source: "humble".to_string(),
            url: Some("https://www.humblebundle.com/games/test".to_string()),
            expires_at: None,
            updated_at: now,
        })
        .unwrap();
    store
        .replace_bundle_items(
            "bundle-1",
            &[BundleItemRecord {
                id: 0,
                bundle_id: "bundle-1".to_string(),
                canonical_game_id: Some("canon-hades".to_string()),
                title: "Hades".to_string(),
                item_kind: "game".to_string(),
                individual_price_minor: Some(2499),
                currency: Some("EUR".to_string()),
            }],
        )
        .unwrap();
    assert_eq!(store.list_bundles().unwrap().len(), 1);
    assert_eq!(store.list_bundle_items("bundle-1").unwrap().len(), 1);

    store
        .insert_price_observation(&PriceObservationRecord {
            id: 0,
            product_id: "steam-1145360".to_string(),
            store_id: "steam".to_string(),
            observed_at: now,
            current_price_minor: Some(1249),
            base_price_minor: Some(2499),
            currency: Some("EUR".to_string()),
            discount_pct: Some(50),
            offer_kind: "discount".to_string(),
            source: "steam_store".to_string(),
        })
        .unwrap();
    assert_eq!(
        store
            .list_price_observations("steam-1145360", 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn hardware_backlog_collections_filters_and_journal_roundtrip() {
    let store = VaultStore::open_in_memory().unwrap();
    let profile = store.create_profile("Primary Profile", false).unwrap();
    let now = Utc::now();
    seed_hades(&store).unwrap();

    let preset = HardwareProfile::dell_latitude_5530_preset();
    store
        .upsert_hardware_profile(Some(&profile.id), &preset)
        .unwrap();
    let loaded_hw = store
        .get_hardware_profile(preset.id.as_str())
        .unwrap()
        .unwrap();
    assert_eq!(loaded_hw.ram_mb, 16_384);
    assert_eq!(loaded_hw.dedicated_vram_mb, 0);

    store
        .upsert_backlog_entry(&BacklogEntryRecord {
            canonical_game_id: "canon-hades".to_string(),
            profile_id: profile.id.clone(),
            play_status: "playing".to_string(),
            priority: 10,
            personal_rating: Some(9),
            estimated_remaining_mins: Some(180),
            preferred_session_mins: Some(30),
            progress_pct: 45,
            tags: vec!["portable".to_string()],
            notes: "Great on laptop".to_string(),
            updated_at: now,
        })
        .unwrap();
    assert_eq!(
        store
            .get_backlog_entry("canon-hades", &profile.id)
            .unwrap()
            .unwrap()
            .progress_pct,
        45
    );

    store
        .upsert_collection(&CollectionRecord {
            id: "col-favs".to_string(),
            profile_id: profile.id.clone(),
            name: "Favorites".to_string(),
            description: "Top picks".to_string(),
            is_smart_filter: false,
            filter_json: None,
            created_at: now,
        })
        .unwrap();
    store
        .add_collection_item("col-favs", "canon-hades")
        .unwrap();
    assert_eq!(
        store.list_collection_items("col-favs").unwrap(),
        vec!["canon-hades"]
    );

    store
        .upsert_saved_filter(&SavedFilterRecord {
            id: "flt-free".to_string(),
            profile_id: profile.id.clone(),
            name: "Permanent Free".to_string(),
            filter_json: "{\"permanent_free_only\":true}".to_string(),
            created_at: now,
        })
        .unwrap();
    assert_eq!(store.list_saved_filters(&profile.id).unwrap().len(), 1);

    let completed_2026 = Utc.with_ymd_and_hms(2026, 6, 15, 18, 0, 0).unwrap();
    store
        .insert_journal_entry(&GameJournalEntryRecord {
            id: "jrnl-1".to_string(),
            canonical_game_id: "canon-hades".to_string(),
            profile_id: profile.id.clone(),
            entry_type: "completion".to_string(),
            title: "First Escape".to_string(),
            notes_md: "Escaped Tartarus to the surface.".to_string(),
            started_on: Some("2026-05-01".to_string()),
            completed_on: Some("2026-06-15".to_string()),
            rating: Some(10),
            screenshot_path: None,
            highlights: vec!["Beat final boss".to_string()],
            favorite_characters: vec!["Zagreus".to_string()],
            goals: vec!["High heat run".to_string()],
            tags: vec!["completed".to_string()],
            created_at: completed_2026,
        })
        .unwrap();
    let yig = store
        .compute_year_in_gaming_summary(&profile.id, 2026)
        .unwrap();
    assert_eq!(yig.completed_count, 1);
    assert_eq!(yig.average_rating_tenths, Some(100));
    let yig_empty = store
        .compute_year_in_gaming_summary(&profile.id, 2025)
        .unwrap();
    assert_eq!(yig_empty.journal_entry_count, 0);
    assert_eq!(yig_empty.average_rating_tenths, None);
}

#[test]
fn deal_prefs_notifications_undo_media_and_integrity_roundtrip() {
    let store = VaultStore::open_in_memory().unwrap();
    let profile = store.create_profile("Primary Profile", false).unwrap();
    let now = Utc::now();

    store
        .upsert_deal_agent_preferences(&DealAgentPreferencesRecord {
            profile_id: profile.id.clone(),
            favorite_genres: vec!["roguelike".to_string()],
            preferred_stores: vec!["steam".to_string(), "gog".to_string()],
            hidden_publishers: vec!["Blocked Corp".to_string()],
            max_budget_minor: Some(1500),
            budget_currency: Some("EUR".to_string()),
            permanent_free_only: true,
            allowed_license_types: vec!["free_to_keep".to_string()],
            weights_json: "{}".to_string(),
            feedback_history_json: "[]".to_string(),
            updated_at: now,
        })
        .unwrap();
    let loaded_prefs = store
        .get_deal_agent_preferences(&profile.id)
        .unwrap()
        .unwrap();
    assert!(loaded_prefs.permanent_free_only);
    assert_eq!(loaded_prefs.max_budget_minor, Some(1500));

    let notif_id = store
        .insert_notification(&NotificationCenterRecord {
            id: 0,
            category: "free_to_keep".to_string(),
            priority: 10,
            title: "New Free Game".to_string(),
            body: "Claim before Friday".to_string(),
            offer_id: Some("offer-1".to_string()),
            is_read: false,
            is_starred: false,
            is_archived: false,
            muted_rule: None,
            created_at: now,
        })
        .unwrap();
    store.mark_notification_read(notif_id, true).unwrap();
    store.set_notification_starred(notif_id, true).unwrap();
    let notifs = store.list_notifications(false, 20).unwrap();
    assert_eq!(notifs.len(), 1);
    assert!(notifs[0].is_read && notifs[0].is_starred);

    store
        .record_reversible_action(&ReversibleActionRecord {
            id: "act-1".to_string(),
            action_kind: "gamedna_override".to_string(),
            payload_before_json: "{\"confidence\":\"possible_match\"}".to_string(),
            payload_after_json: "{\"confidence\":\"confirmed\"}".to_string(),
            created_at: now,
            undone_at: None,
        })
        .unwrap();
    assert_eq!(
        store
            .latest_pending_reversible_action()
            .unwrap()
            .unwrap()
            .id,
        "act-1"
    );
    store.mark_action_undone("act-1").unwrap();
    assert!(store.latest_pending_reversible_action().unwrap().is_none());

    store
        .upsert_media_cache_entry(&MediaCacheIndexRecord {
            cache_key: "hades-cover".to_string(),
            source_url: "https://cdn.example/hades.png".to_string(),
            local_rel_path: "hades-cover.png".to_string(),
            mime_type: "image/png".to_string(),
            byte_size: 4096,
            width: 320,
            height: 180,
            sha256: "deadbeef".to_string(),
            last_accessed_at: now,
        })
        .unwrap();
    assert_eq!(
        store
            .get_media_cache_entry("hades-cover")
            .unwrap()
            .unwrap()
            .byte_size,
        4096
    );

    let report = store.check_integrity_report().unwrap();
    assert!(report.ok);
    assert_eq!(report.foreign_key_violations, 0);
    assert_eq!(report.schema_version, 20_261_218_000_001);
}
