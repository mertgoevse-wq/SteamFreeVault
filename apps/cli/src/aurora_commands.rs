use std::collections::{HashMap, HashSet};

use chrono::Utc;
use serde::Serialize;
use sfv_claims::{ClaimSentinelInput, OwnershipCheckState};
use sfv_core::bundles::{compare_bundles, BundleInput, BundleItemInput};
use sfv_core::dlc::{
    evaluate_dlc_guardian, DlcGuardianVerdict, DlcOfferContext, EditionTier, OwnedBaseGame,
};
use sfv_core::duplicates::{
    detect_duplicates, CandidateOfferCheck, DuplicateReport, OwnedGameRecord,
};
use sfv_core::hardware::HardwareProfile;
use sfv_core::paths::AppPaths;
use sfv_core::playnext::{
    pick_random_playnext, recommend_playnext, BacklogCandidate, BacklogStatus, PlayMood,
    PlayNextQuery, PlayNextRecommendation, SessionLength,
};
use sfv_core::vault_doctor::{run_vault_doctor, VaultHealthSnapshot};
use sfv_core::{
    AccountId, BundleId, CanonicalGameId, ClaimMode, LicenseType, Offer, OfferCategory,
    OfferStatus, OwnershipStatus, PriceStatus, ProductId, RegionalAvailability, StoreId,
    VerificationStatus,
};
use sfv_storage::{
    AuroraProfile, BacklogEntryRecord, CanonicalGameRecord, OfferFilter, StoreAccountRecord,
    VaultStore,
};

use crate::cli::{
    AccountsArgs, BacklogArgs, DiscoverArgs, DlcArgs, DuplicatesArgs, HardwareArgs, LibraryArgs,
    ScanArgs, WishlistArgs,
};
use crate::commands::{handle_scan, CliError};
use crate::output::print_json;

#[derive(Debug, Serialize)]
struct DiscoverDryRunOutput {
    dry_run: bool,
    provider_filter: Option<String>,
    cached_offer_count: usize,
    registered_providers: usize,
}

#[derive(Debug, Serialize)]
struct LibraryOutput {
    canonical_games: Vec<CanonicalGameRecord>,
    total_canonical: usize,
}

#[derive(Debug, Serialize)]
struct AccountsOutput {
    profiles: Vec<AuroraProfile>,
    accounts: Vec<StoreAccountRecord>,
}

#[derive(Debug, Serialize)]
struct OfferDuplicateEntry {
    offer_id: String,
    title: String,
    report: DuplicateReport,
}

#[derive(Debug, Serialize)]
struct DlcInspectionEntry {
    offer_id: String,
    title: String,
    verdict: DlcGuardianVerdict,
}

#[derive(Debug, Serialize)]
struct HardwareOutput {
    active: HardwareProfile,
    stored_profiles: Vec<HardwareProfile>,
    saved: bool,
}

#[derive(Debug, Serialize)]
struct BacklogPlayNextOutput {
    profile_id: String,
    recommendations: Vec<PlayNextRecommendation>,
    seeded_pick: Option<PlayNextRecommendation>,
}

pub async fn handle_discover(
    paths: &AppPaths,
    args: &DiscoverArgs,
    json: bool,
) -> Result<(), CliError> {
    if args.dry_run {
        let store = VaultStore::open(&paths.db_path)?;
        let offers = store.list_offers(&OfferFilter::default())?;
        let providers = store.list_providers()?;
        let out = DiscoverDryRunOutput {
            dry_run: true,
            provider_filter: args.provider.clone(),
            cached_offer_count: offers.len(),
            registered_providers: providers.len(),
        };
        if json {
            print_json(&out)?;
        } else {
            println!(
                "Discover dry-run: cached_offers={} registered_providers={}",
                out.cached_offer_count, out.registered_providers
            );
        }
        return Ok(());
    }

    let scan_args = ScanArgs {
        provider: args.provider.clone(),
        notify: args.notify,
    };
    handle_scan(paths, &scan_args, json).await
}

pub fn handle_library(paths: &AppPaths, args: &LibraryArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let mut games = store.list_canonical_games()?;
    if let Some(q) = args.query.as_deref() {
        let lower = q.trim().to_ascii_lowercase();
        games.retain(|g| g.canonical_title.to_ascii_lowercase().contains(&lower));
    }
    let out = LibraryOutput {
        total_canonical: games.len(),
        canonical_games: games,
    };
    if json {
        print_json(&out)?;
    } else if out.canonical_games.is_empty() {
        println!("No canonical games stored in local library.");
    } else {
        println!("ID\tTITLE\tPLATFORMS\tLINUX_COMPAT");
        for g in &out.canonical_games {
            println!(
                "{}\t{}\t{}\t{}",
                g.id,
                g.canonical_title,
                g.platforms.join(","),
                g.linux_compat
            );
        }
    }
    Ok(())
}

pub fn handle_accounts(paths: &AppPaths, args: &AccountsArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let profiles = store.list_profiles()?;
    let accounts = store.list_store_accounts(args.profile_id.as_deref())?;
    let out = AccountsOutput { profiles, accounts };
    if json {
        print_json(&out)?;
    } else {
        println!("Profiles: {}", out.profiles.len());
        println!("ID\tSTORE\tACCOUNT\tAUTH_STATE\tPRIMARY");
        for acc in &out.accounts {
            println!(
                "{}\t{}\t{}\t{}\t{}",
                acc.id, acc.store_id, acc.account_name, acc.auth_state, acc.is_primary
            );
        }
    }
    Ok(())
}

pub fn handle_wishlist(paths: &AppPaths, args: &WishlistArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let profile_id = resolve_profile_id(&store, args.profile_id.as_deref())?;
    let entries = store.list_backlog_entries(&profile_id, Some("wishlist"))?;
    if json {
        print_json(&entries)?;
    } else if entries.is_empty() {
        println!("Wishlist is empty for profile '{profile_id}'.");
    } else {
        println!("GAME_ID\tPRIORITY\tSESSION_MINS\tNOTES");
        for item in &entries {
            println!(
                "{}\t{}\t{}\t{}",
                item.canonical_game_id,
                item.priority,
                item.preferred_session_mins.unwrap_or(0),
                item.notes
            );
        }
    }
    Ok(())
}

pub fn handle_duplicates(
    paths: &AppPaths,
    args: &DuplicatesArgs,
    json: bool,
) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let canonical = store.list_canonical_games()?;
    let owned_records: Vec<OwnedGameRecord> = canonical
        .iter()
        .map(|g| OwnedGameRecord {
            account_id: AccountId::new("local-vault"),
            store_id: StoreId::Steam,
            product_id: ProductId::new(&g.id),
            canonical_game_id: Some(CanonicalGameId::new(&g.id)),
            title: g.canonical_title.clone(),
            edition_tier: EditionTier::Standard,
            edition_name: None,
            license_type: LicenseType::Permanent,
            is_dlc: false,
            included_dlc_ids: Vec::new(),
            ownership_verified: true,
            developer: g.developer_id.clone(),
            publisher: g.publisher_id.clone(),
            release_year: g
                .release_date
                .as_deref()
                .and_then(|d| d.get(0..4))
                .and_then(|y| y.parse::<i32>().ok()),
            expires_at: None,
        })
        .collect();

    let offers = load_target_offers(&store, args.offer_id.as_deref())?;
    let results: Vec<OfferDuplicateEntry> = offers
        .iter()
        .map(|offer| {
            let candidate = CandidateOfferCheck {
                store_id: StoreId::Steam,
                account_id: Some(AccountId::new("local-vault")),
                product_id: ProductId::new(
                    offer
                        .steam_app_id
                        .map_or_else(|| offer.id.clone(), |id| id.to_string()),
                ),
                canonical_game_id: None,
                title: offer.title.clone(),
                edition_tier: EditionTier::Standard,
                edition_name: None,
                is_dlc: offer.category == OfferCategory::FreeDlc,
                bundle_item_titles: Vec::new(),
                developer: offer.developer.clone(),
                publisher: offer.publisher.clone(),
                release_year: None,
                library_ownership_known: !owned_records.is_empty(),
            };
            OfferDuplicateEntry {
                offer_id: offer.id.clone(),
                title: offer.title.clone(),
                report: detect_duplicates(&candidate, &owned_records),
            }
        })
        .collect();

    if json {
        print_json(&results)?;
    } else if results.is_empty() {
        println!("No offers available for duplicate analysis.");
    } else {
        println!("OFFER_ID\tSTATE\tTITLE\tRECOMMENDATION");
        for row in &results {
            println!(
                "{}\t{:?}\t{}\t{}",
                row.offer_id, row.report.state, row.title, row.report.recommendation
            );
        }
    }
    Ok(())
}

pub fn handle_dlc(paths: &AppPaths, args: &DlcArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let settings = store.load_settings()?;
    let offers = load_target_offers(&store, args.offer_id.as_deref())?;
    let owned_dlcs: HashSet<String> = HashSet::new();
    let mut results = Vec::new();

    for offer in offers
        .into_iter()
        .filter(|o| o.category == OfferCategory::FreeDlc || args.offer_id.is_some())
    {
        let mut owned_bases = Vec::new();
        if let Some(base_id) = offer.required_base_app_id {
            if store.is_app_owned_cached(base_id)? {
                owned_bases.push(OwnedBaseGame {
                    store_id: StoreId::Steam,
                    account_id: AccountId::new("steam-primary"),
                    product_id: ProductId::new(base_id.to_string()),
                    edition_tier: EditionTier::Standard,
                    edition_name: None,
                    platforms: Vec::new(),
                    region: settings.region_code.clone(),
                    included_dlc_ids: Vec::new(),
                });
            }
        }
        let ctx = DlcOfferContext {
            offer_id: offer.id.clone(),
            store_id: StoreId::Steam,
            target_account_id: AccountId::new("steam-primary"),
            product_id: ProductId::new(
                offer
                    .steam_app_id
                    .map_or_else(|| offer.id.clone(), |id| id.to_string()),
            ),
            title: offer.title.clone(),
            required_base_product_id: offer.required_base_app_id.map(|id| id.to_string()),
            required_base_editions: Vec::new(),
            platforms: Vec::new(),
            region: settings.region_code.clone(),
            compatibility_confirmed: offer.verification_status == VerificationStatus::Verified,
            is_free_verified: offer.current_price_cents == Some(0)
                && offer.verification_status == VerificationStatus::Verified,
        };
        let verdict = evaluate_dlc_guardian(&ctx, &owned_bases, &owned_dlcs);
        results.push(DlcInspectionEntry {
            offer_id: offer.id,
            title: offer.title,
            verdict,
        });
    }

    if json {
        print_json(&results)?;
    } else if results.is_empty() {
        println!("No DLC offers stored for DLC Guardian analysis.");
    } else {
        println!("OFFER_ID\tSTATUS\tORPHAN\tTITLE");
        for row in &results {
            println!(
                "{}\t{:?}\t{}\t{}",
                row.offer_id, row.verdict.status, row.verdict.is_orphan, row.title
            );
        }
    }
    Ok(())
}

pub fn handle_bundles(paths: &AppPaths, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let profile = store.ensure_default_profile()?;
    let wishlist_ids: HashSet<String> = store
        .list_backlog_entries(&profile.id, Some("wishlist"))?
        .into_iter()
        .map(|e| e.canonical_game_id)
        .collect();
    let stored_bundles = store.list_bundles()?;
    let mut inputs = Vec::with_capacity(stored_bundles.len());

    for bundle in stored_bundles {
        let items = store.list_bundle_items(&bundle.id)?;
        let bundle_price = match (bundle.bundle_price_minor, bundle.currency.as_deref()) {
            (Some(minor), Some(curr)) => PriceStatus::known_minor(minor, curr, true),
            _ => PriceStatus::Unknown,
        };
        let item_inputs: Vec<BundleItemInput> = items
            .into_iter()
            .map(|it| {
                let individual_price = match (it.individual_price_minor, it.currency.as_deref()) {
                    (Some(minor), Some(curr)) => PriceStatus::known_minor(minor, curr, true),
                    _ => PriceStatus::Unknown,
                };
                let wishlisted = it
                    .canonical_game_id
                    .as_deref()
                    .is_some_and(|id| wishlist_ids.contains(id));
                BundleItemInput {
                    canonical_game_id: it.canonical_game_id.map(CanonicalGameId::new),
                    title: it.title,
                    item_kind: it.item_kind,
                    owned: false,
                    wishlisted,
                    individual_price,
                }
            })
            .collect();
        inputs.push(BundleInput {
            bundle_id: BundleId::new(bundle.id),
            title: bundle.title,
            store_id: parse_store_id(&bundle.store_id),
            bundle_price,
            items: item_inputs,
        });
    }

    let comparison = compare_bundles(&inputs);
    if json {
        print_json(&comparison)?;
    } else if comparison.entries.is_empty() {
        println!("No bundles recorded in local storage.");
    } else {
        println!("BUNDLE_ID\tSTORE\tMISSING/TOTAL\tEFF_MINOR\tSAVINGS_MINOR\tTITLE");
        for entry in &comparison.entries {
            println!(
                "{}\t{}\t{}/{}\t{:?}\t{:?}\t{}",
                entry.bundle_id,
                entry.store_id,
                entry.missing_count,
                entry.total_known_items,
                entry.effective_price_per_missing_minor,
                entry.verifiable_savings_minor,
                entry.title
            );
        }
    }
    Ok(())
}

pub fn handle_hardware(paths: &AppPaths, args: &HardwareArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let active = match args.preset.as_deref() {
        Some("dell-latitude-5530" | "dell_latitude_5530") => {
            HardwareProfile::dell_latitude_5530_preset()
        }
        Some(other) => {
            return Err(CliError::Usage(format!(
                "unknown hardware preset '{other}' (supported: dell-latitude-5530)"
            )));
        }
        None => HardwareProfile::detect_local_host(),
    };

    let saved = if args.save && !args.dry_run {
        let profile = store.ensure_default_profile()?;
        store.upsert_hardware_profile(Some(&profile.id), &active)?;
        true
    } else {
        false
    };
    let stored_profiles = store.list_hardware_profiles(None)?;
    let out = HardwareOutput {
        active,
        stored_profiles,
        saved,
    };

    if json {
        print_json(&out)?;
    } else {
        println!("Hardware Profile: {}", out.active.name);
        println!(
            "OS/Arch: {}/{} | CPU: {} ({} cores)",
            out.active.os.as_str(),
            out.active.arch,
            out.active.cpu_model,
            out.active.cpu_cores
        );
        println!(
            "GPU: {} | Dedicated VRAM: {} MiB | Shared: {} MiB | RAM: {} MiB",
            out.active.gpu_model,
            out.active.dedicated_vram_mb,
            out.active.shared_memory_mb,
            out.active.ram_mb
        );
        println!(
            "Stored profiles: {} | Saved this run: {}",
            out.stored_profiles.len(),
            out.saved
        );
    }
    Ok(())
}

pub fn handle_backlog(paths: &AppPaths, args: &BacklogArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let profile_id = resolve_profile_id(&store, args.profile_id.as_deref())?;
    let entries = store.list_backlog_entries(&profile_id, None)?;

    if !args.playnext {
        if json {
            print_json(&entries)?;
        } else if entries.is_empty() {
            println!("No backlog entries found for profile '{profile_id}'.");
        } else {
            println!("GAME_ID\tSTATUS\tPRIORITY\tPROGRESS%\tSESSION_MINS");
            for item in &entries {
                println!(
                    "{}\t{}\t{}\t{}\t{}",
                    item.canonical_game_id,
                    item.play_status,
                    item.priority,
                    item.progress_pct,
                    item.preferred_session_mins.unwrap_or(0)
                );
            }
        }
        return Ok(());
    }

    let titles: HashMap<String, String> = store
        .list_canonical_games()?
        .into_iter()
        .map(|g| (g.id, g.canonical_title))
        .collect();
    let candidates: Vec<BacklogCandidate> = entries
        .iter()
        .map(|e| to_backlog_candidate(e, &titles))
        .collect();

    let query = PlayNextQuery {
        session: args.session.as_deref().map(parse_session).transpose()?,
        mood: args.mood.as_deref().map(parse_mood).transpose()?,
        include_unowned: args.include_unowned,
        require_hardware_compatible: false,
        limit: 10,
    };
    let recommendations = recommend_playnext(&candidates, &query);
    let seeded_pick = args
        .seed
        .and_then(|seed| pick_random_playnext(&candidates, &query, seed));
    let out = BacklogPlayNextOutput {
        profile_id,
        recommendations,
        seeded_pick,
    };

    if json {
        print_json(&out)?;
    } else if out.recommendations.is_empty() {
        println!("No matching PlayNext recommendations.");
    } else {
        println!("GAME_ID\tOWNED\tSCORE\tTITLE\tREASONS");
        for rec in &out.recommendations {
            println!(
                "{}\t{}\t{}\t{}\t{}",
                rec.canonical_game_id,
                rec.owned,
                rec.score,
                rec.title,
                rec.reasons.join("; ")
            );
        }
    }
    Ok(())
}

pub fn handle_health(paths: &AppPaths, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let now = Utc::now();
    let integrity = store.check_integrity_report()?;
    let offers = store.list_offers(&OfferFilter {
        include_excluded_defaults: true,
        ..OfferFilter::default()
    })?;
    let providers = store.list_providers()?;
    let games = store.list_canonical_games()?;
    let media = store.list_media_cache_entries()?;
    let accounts = store.list_store_accounts(None)?;

    let orphaned_dlc_ids = offers
        .iter()
        .filter(|o| o.category == OfferCategory::FreeDlc && o.required_base_app_id.is_none())
        .map(|o| o.id.clone())
        .collect();
    let stale_offer_ids = offers
        .iter()
        .filter(|o| {
            o.status == OfferStatus::Available && o.expires_at.is_some_and(|exp| exp <= now)
        })
        .map(|o| o.id.clone())
        .collect();
    let failed_sync_sources = providers
        .iter()
        .filter(|p| p.error_count > 0)
        .map(|p| p.provider_id.clone())
        .collect();
    let incomplete_metadata_ids = games
        .iter()
        .filter(|g| g.developer_id.is_none() || g.publisher_id.is_none() || g.genres.is_empty())
        .map(|g| g.id.clone())
        .collect();
    let unreachable_media_keys = media
        .iter()
        .filter(|m| {
            !paths
                .data_dir
                .join("media_cache")
                .join(&m.local_rel_path)
                .exists()
        })
        .map(|m| m.cache_key.clone())
        .collect();
    let unknown_ownership_ids = accounts
        .iter()
        .filter(|a| !a.is_authenticated)
        .map(|a| a.id.clone())
        .collect();

    let snapshot = VaultHealthSnapshot {
        orphaned_dlc_ids,
        possible_duplicate_ids: Vec::new(),
        expired_license_ids: Vec::new(),
        edition_mismatch_ids: Vec::new(),
        failed_sync_sources,
        incomplete_metadata_ids,
        stale_offer_ids,
        unreachable_media_keys,
        unknown_ownership_ids,
        broken_db_reference_ids: integrity.foreign_key_details,
        incomplete_series_ids: Vec::new(),
    };
    let report = run_vault_doctor(&snapshot, now);

    if json {
        print_json(&report)?;
    } else {
        println!(
            "Vault Doctor: checks={} checks_with_issues={} total_issues={}",
            report.checks.len(),
            report.checks_with_issues,
            report.total_issues
        );
        for check in &report.checks {
            println!(
                "{:?}\t{:?}\tissues={}\t{}",
                check.kind, check.severity, check.issue_count, check.summary
            );
        }
    }
    Ok(())
}

/// Builds a Claim Sentinel input from a stored `Offer` and regional settings so the CLI
/// never bypasses Claim Sentinel preflight before simulation.
pub fn build_sentinel_input_for_offer(
    store: &VaultStore,
    offer: &Offer,
    user_region: &str,
    mode: ClaimMode,
) -> Result<ClaimSentinelInput, CliError> {
    let price_status = match (offer.current_price_cents, offer.currency.as_deref()) {
        (Some(cents), Some(curr)) => PriceStatus::known_minor(
            cents,
            curr,
            offer.verification_status == VerificationStatus::Verified,
        ),
        _ => PriceStatus::Unknown,
    };

    let offer_region = match &offer.regional_availability {
        RegionalAvailability::Global => "GLOBAL".to_string(),
        RegionalAvailability::Restricted(regions) => {
            if regions
                .iter()
                .any(|r| r.trim().eq_ignore_ascii_case(user_region))
            {
                user_region.to_string()
            } else {
                regions.first().cloned().unwrap_or_default()
            }
        }
        RegionalAvailability::UnavailableInRegion(_) => "BLOCKED".to_string(),
        RegionalAvailability::Unknown => String::new(),
    };

    let ownership_state = match offer.ownership_status {
        OwnershipStatus::Owned => OwnershipCheckState::AlreadyOwned,
        OwnershipStatus::NotOwned => OwnershipCheckState::NotOwned,
        OwnershipStatus::Unknown => OwnershipCheckState::Unknown,
    };

    let is_dlc = offer.category == OfferCategory::FreeDlc;
    let required_base_game_owned = if is_dlc {
        match offer.required_base_app_id {
            Some(base_id) => Some(store.is_app_owned_cached(base_id)?),
            None => Some(false),
        }
    } else {
        None
    };

    let product_id = offer
        .steam_app_id
        .map_or_else(|| offer.id.clone(), |id| id.to_string());

    Ok(ClaimSentinelInput {
        offer_id: offer.id.clone(),
        store_id: StoreId::Steam,
        expected_store_id: StoreId::Steam,
        account_id: None,
        expected_account_id: None,
        product_id: product_id.clone(),
        expected_product_id: product_id,
        edition: None,
        expected_edition: None,
        claim_mode: mode,
        price_status,
        offer_region,
        user_region: user_region.to_string(),
        starts_at: offer.starts_at,
        expires_at: offer.expires_at,
        now: Utc::now(),
        ownership_state,
        is_dlc,
        dlc_compatible: if is_dlc {
            Some(offer.verification_status == VerificationStatus::Verified)
        } else {
            None
        },
        required_base_game_owned,
        has_hidden_costs: Some(false),
        required_membership: None,
        held_memberships: Vec::new(),
        store_url: offer.store_url.clone(),
        source_provider: offer.source_provider.clone(),
        user_decision: "cli_dry_run".to_string(),
        next_check_at: None,
    })
}

fn resolve_profile_id(store: &VaultStore, requested: Option<&str>) -> Result<String, CliError> {
    if let Some(id) = requested {
        return Ok(id.to_string());
    }
    Ok(store.ensure_default_profile()?.id)
}

fn load_target_offers(store: &VaultStore, offer_id: Option<&str>) -> Result<Vec<Offer>, CliError> {
    if let Some(id) = offer_id {
        return Ok(vec![store.get_offer(id)?]);
    }
    Ok(store.list_offers(&OfferFilter::default())?)
}

fn to_backlog_candidate(
    entry: &BacklogEntryRecord,
    titles: &HashMap<String, String>,
) -> BacklogCandidate {
    let status = BacklogStatus::parse_str(&entry.play_status);
    let moods: Vec<PlayMood> = entry
        .tags
        .iter()
        .filter_map(|t| parse_mood(t).ok())
        .collect();
    BacklogCandidate {
        canonical_game_id: CanonicalGameId::new(&entry.canonical_game_id),
        title: titles
            .get(&entry.canonical_game_id)
            .cloned()
            .unwrap_or_else(|| entry.canonical_game_id.clone()),
        status,
        owned: status != BacklogStatus::Wishlist,
        priority: entry.priority,
        estimated_session_mins: entry
            .preferred_session_mins
            .and_then(|v| u32::try_from(v).ok()),
        estimated_remaining_mins: entry
            .estimated_remaining_mins
            .and_then(|v| u32::try_from(v).ok()),
        moods,
        hardware_compatible: None,
        progress_pct: u8::try_from(entry.progress_pct.clamp(0, 100)).unwrap_or(0),
    }
}

fn parse_session(raw: &str) -> Result<SessionLength, CliError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "15m" => Ok(SessionLength::Min15),
        "30m" => Ok(SessionLength::Min30),
        "1h" => Ok(SessionLength::Hour1),
        "2h" => Ok(SessionLength::Hour2),
        "more" => Ok(SessionLength::More),
        other => Err(CliError::Usage(format!(
            "invalid session '{other}' (expected: 15m, 30m, 1h, 2h, more)"
        ))),
    }
}

fn parse_mood(raw: &str) -> Result<PlayMood, CliError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "relaxing" => Ok(PlayMood::Relaxing),
        "challenging" => Ok(PlayMood::Challenging),
        "story" => Ok(PlayMood::Story),
        "multiplayer" => Ok(PlayMood::Multiplayer),
        "creative" => Ok(PlayMood::Creative),
        "action" => Ok(PlayMood::Action),
        other => Err(CliError::Usage(format!(
            "invalid mood '{other}' (expected: relaxing, challenging, story, multiplayer, creative, action)"
        ))),
    }
}

fn parse_store_id(raw: &str) -> StoreId {
    serde_json::from_str(&format!("\"{raw}\"")).unwrap_or_else(|_| StoreId::Other(raw.to_string()))
}
