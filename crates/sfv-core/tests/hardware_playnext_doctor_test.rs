use chrono::Utc;
use sfv_core::hardware::{
    evaluate_hardware_compatibility, GameRequirements, HardwareCompatibilityState, HardwareProfile,
    LinuxSupportMode, OperatingSystemKind, RequirementTier,
};
use sfv_core::playnext::{
    pick_random_playnext, recommend_playnext, BacklogCandidate, BacklogStatus, PlayMood,
    PlayNextQuery, SessionLength,
};
use sfv_core::vault_doctor::{run_vault_doctor, HealthCheckKind, VaultHealthSnapshot};
use sfv_core::CanonicalGameId;

#[test]
fn hardware_lab_preset_never_equates_shared_memory_with_dedicated_vram_and_covers_all_5_states() {
    let latitude = HardwareProfile::dell_latitude_5530_preset();
    assert_eq!(latitude.dedicated_vram_mb, 0);
    assert!(latitude.shared_memory_mb > 0);
    assert_eq!(latitude.ram_mb, 16_384);
    assert!(latitude.cpu_model.contains("i5-1245U"));
    assert!(latitude.gpu_model.contains("Iris Xe"));

    // Game requiring 4096 MB dedicated VRAM must be ProbablyInsufficient on Iris Xe
    let heavy_vram = GameRequirements {
        supported_platforms: vec![OperatingSystemKind::Windows],
        linux_support: LinuxSupportMode::Unknown,
        minimum: Some(RequirementTier {
            ram_mb: Some(8192),
            dedicated_vram_mb: Some(4096),
            cpu_cores: Some(4),
            storage_gb: Some(40),
            required_graphics_apis: vec!["DirectX 12".to_string()],
        }),
        recommended: None,
    };
    let rep_heavy = evaluate_hardware_compatibility(&latitude, &heavy_vram);
    assert_eq!(
        rep_heavy.state,
        HardwareCompatibilityState::ProbablyInsufficient
    );
    assert_ne!(rep_heavy.disclaimer, "");

    // Lightweight game requiring 0 dedicated VRAM meets Recommended
    let indie = GameRequirements {
        supported_platforms: vec![OperatingSystemKind::Windows, OperatingSystemKind::Linux],
        linux_support: LinuxSupportMode::Native,
        minimum: Some(RequirementTier {
            ram_mb: Some(4096),
            dedicated_vram_mb: Some(0),
            cpu_cores: Some(2),
            storage_gb: Some(5),
            required_graphics_apis: vec!["DirectX 12".to_string()],
        }),
        recommended: Some(RequirementTier {
            ram_mb: Some(8192),
            dedicated_vram_mb: Some(0),
            cpu_cores: Some(4),
            storage_gb: Some(5),
            required_graphics_apis: vec!["DirectX 12".to_string()],
        }),
    };
    let rep_rec = evaluate_hardware_compatibility(&latitude, &indie);
    assert_eq!(
        rep_rec.state,
        HardwareCompatibilityState::RecommendedRequirementsMet
    );

    // Mid game: meets minimum (8 GB RAM) but not recommended (32 GB RAM)
    let mid = GameRequirements {
        supported_platforms: vec![OperatingSystemKind::Windows],
        linux_support: LinuxSupportMode::Unsupported,
        minimum: Some(RequirementTier {
            ram_mb: Some(8192),
            dedicated_vram_mb: Some(0),
            cpu_cores: Some(4),
            storage_gb: Some(10),
            required_graphics_apis: Vec::new(),
        }),
        recommended: Some(RequirementTier {
            ram_mb: Some(32_768),
            dedicated_vram_mb: Some(0),
            cpu_cores: Some(8),
            storage_gb: Some(10),
            required_graphics_apis: Vec::new(),
        }),
    };
    let rep_min = evaluate_hardware_compatibility(&latitude, &mid);
    assert_eq!(
        rep_min.state,
        HardwareCompatibilityState::MinimumRequirementsMet
    );

    // UnsupportedPlatform
    let mac_only = GameRequirements {
        supported_platforms: vec![OperatingSystemKind::MacOs],
        linux_support: LinuxSupportMode::Unsupported,
        minimum: None,
        recommended: None,
    };
    let rep_unsup = evaluate_hardware_compatibility(&latitude, &mac_only);
    assert_eq!(
        rep_unsup.state,
        HardwareCompatibilityState::UnsupportedPlatform
    );

    // Unknown when no requirements are provided
    let unknown_reqs = GameRequirements {
        supported_platforms: vec![OperatingSystemKind::Windows],
        linux_support: LinuxSupportMode::Unknown,
        minimum: None,
        recommended: None,
    };
    let rep_unknown = evaluate_hardware_compatibility(&latitude, &unknown_reqs);
    assert_eq!(rep_unknown.state, HardwareCompatibilityState::Unknown);

    // Real local host detector runs safely without panics
    let host = HardwareProfile::detect_local_host();
    assert!(host.is_detected_host);
    assert_ne!(host.arch, "");
}

#[test]
fn playnext_recommends_owned_games_deterministically_and_marks_unowned_clearly() {
    let candidates = vec![
        BacklogCandidate {
            canonical_game_id: CanonicalGameId::new("g-short"),
            title: "Into the Breach".to_string(),
            status: BacklogStatus::Unplayed,
            owned: true,
            priority: 10,
            estimated_session_mins: Some(25),
            estimated_remaining_mins: Some(300),
            moods: vec![PlayMood::Challenging, PlayMood::Relaxing],
            hardware_compatible: Some(true),
            progress_pct: 0,
        },
        BacklogCandidate {
            canonical_game_id: CanonicalGameId::new("g-wish"),
            title: "Wishlist Only Title".to_string(),
            status: BacklogStatus::Wishlist,
            owned: false,
            priority: 99,
            estimated_session_mins: Some(20),
            estimated_remaining_mins: Some(120),
            moods: vec![PlayMood::Relaxing],
            hardware_compatible: Some(true),
            progress_pct: 0,
        },
    ];

    let owned_only = PlayNextQuery {
        session: Some(SessionLength::Min30),
        mood: Some(PlayMood::Relaxing),
        include_unowned: false,
        require_hardware_compatible: true,
        limit: 5,
    };
    let picks = recommend_playnext(&candidates, &owned_only);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].canonical_game_id.as_str(), "g-short");
    assert!(picks[0].owned);
    assert!(picks[0].ownership_notice.is_none());

    // Seeded random picker is deterministic for same seed
    let r1 = pick_random_playnext(&candidates, &owned_only, 42);
    let r2 = pick_random_playnext(&candidates, &owned_only, 42);
    assert_eq!(r1, r2);

    // When include_unowned=true, unowned item is clearly marked
    let with_unowned = PlayNextQuery {
        include_unowned: true,
        ..owned_only
    };
    let all_picks = recommend_playnext(&candidates, &with_unowned);
    let wish = all_picks
        .iter()
        .find(|p| p.canonical_game_id.as_str() == "g-wish")
        .expect("wishlist item should be present when include_unowned is true");
    assert!(!wish.owned);
    assert!(wish.ownership_notice.is_some());
}

#[test]
fn vault_doctor_runs_all_eleven_checks_with_reversible_recommendations() {
    let snapshot = VaultHealthSnapshot {
        orphaned_dlc_ids: vec!["dlc-1".to_string()],
        possible_duplicate_ids: vec!["dup-1".to_string(), "dup-2".to_string()],
        expired_license_ids: vec!["exp-1".to_string()],
        edition_mismatch_ids: Vec::new(),
        failed_sync_sources: vec!["epic".to_string()],
        incomplete_metadata_ids: vec!["meta-1".to_string()],
        stale_offer_ids: Vec::new(),
        unreachable_media_keys: vec!["cover-1".to_string()],
        unknown_ownership_ids: vec!["own-1".to_string()],
        broken_db_reference_ids: Vec::new(),
        incomplete_series_ids: vec!["series-witcher".to_string()],
    };

    let report = run_vault_doctor(&snapshot, Utc::now());
    assert_eq!(report.checks.len(), 11);
    assert_eq!(report.total_issues, 9);
    assert_eq!(report.checks_with_issues, 8);

    let orphan_check = report
        .checks
        .iter()
        .find(|c| c.kind == HealthCheckKind::OrphanedDlcs)
        .expect("orphaned dlcs check must exist");
    assert_eq!(orphan_check.issue_count, 1);
    assert!(orphan_check.recommendations.iter().all(|r| r.reversible));
}
