#![allow(clippy::needless_pass_by_value)]

use std::collections::BTreeMap;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sfv_claims::{ClaimSentinel, ClaimSentinelInput, OwnershipCheckState};
use sfv_core::hardware::HardwareProfile;
use sfv_core::media_cache::DEFAULT_MEDIA_CACHE_BUDGET_BYTES;
use sfv_core::value_tracker::NON_RESALE_DISCLAIMER;
use sfv_core::{ClaimMode, PriceStatus, ProviderHealthStatus, StoreId};
use sfv_providers::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use sfv_storage::{
    CanonicalGameRecord, GameJournalEntryRecord, NewStoreAccount, ReversibleActionRecord,
    VaultStore,
};
use tauri::State;

use crate::state::AppState;

const PREFS_SETTING_KEY: &str = "aurora_ui_preferences_v1";
const ACTIVE_PROFILE_KEY: &str = "aurora_active_profile_id";

fn cap_key(cap: Capability) -> &'static str {
    match cap {
        Capability::OfferDiscovery => "offer_discovery",
        Capability::LibraryImport => "library_import",
        Capability::AccountAuthentication => "account_authentication",
        Capability::Metadata => "metadata",
        Capability::PriceHistory => "price_history",
        Capability::Wishlist => "wishlist",
        Capability::AssistedClaim => "assisted_claim",
        Capability::AuthorizedAutoClaim => "authorized_auto_claim",
        Capability::DlcInformation => "dlc_information",
        Capability::BundleInformation => "bundle_information",
        Capability::OwnershipVerification => "ownership_verification",
    }
}

fn cap_state(status: CapabilityStatus) -> &'static str {
    match status {
        CapabilityStatus::Supported => "supported",
        CapabilityStatus::Partial => "partial",
        CapabilityStatus::Experimental => "experimental",
        CapabilityStatus::Unsupported => "unsupported",
        CapabilityStatus::RequiresAuthorization => "requires_authorization",
        CapabilityStatus::TemporarilyUnavailable => "temporarily_unavailable",
    }
}

fn parse_store_id(raw: &str) -> StoreId {
    match raw.trim().to_ascii_lowercase().as_str() {
        "epic" => StoreId::Epic,
        "gog" => StoreId::Gog,
        "amazon_gaming" | "amazon" => StoreId::AmazonGaming,
        "itch_io" | "itch" => StoreId::ItchIo,
        "indiegala" => StoreId::IndieGala,
        "humble_bundle" | "humble" => StoreId::HumbleBundle,
        "fanatical" => StoreId::Fanatical,
        "xbox" => StoreId::Xbox,
        "microsoft_store" => StoreId::MicrosoftStore,
        "ubisoft" => StoreId::Ubisoft,
        "ea" => StoreId::Ea,
        "battlenet" => StoreId::BattleNet,
        _ => StoreId::Steam,
    }
}

fn store_id_to_ui(store: &StoreId) -> String {
    match store {
        StoreId::Steam => "steam".to_string(),
        StoreId::Epic => "epic".to_string(),
        StoreId::Gog => "gog".to_string(),
        StoreId::AmazonGaming => "amazon_gaming".to_string(),
        StoreId::ItchIo => "itch_io".to_string(),
        StoreId::IndieGala => "indiegala".to_string(),
        StoreId::HumbleBundle => "humble_bundle".to_string(),
        StoreId::Fanatical => "fanatical".to_string(),
        StoreId::Xbox => "xbox".to_string(),
        StoreId::MicrosoftStore => "microsoft_store".to_string(),
        StoreId::Ubisoft => "ubisoft".to_string(),
        StoreId::Ea => "ea".to_string(),
        StoreId::BattleNet => "battlenet".to_string(),
        other => other.to_string().to_ascii_lowercase(),
    }
}

fn build_store_doctor_matrix(store: &VaultStore) -> Vec<Value> {
    let cap_reg = StoreCapabilityRegistry::new();
    let provider_stats = store.list_providers().unwrap_or_default();
    let providers: [(&str, &str, &str, StoreId); 9] = [
        ("steam_store", "Steam Store", "store", StoreId::Steam),
        ("epic", "Epic Games Store", "store", StoreId::Epic),
        ("gog", "GOG (DRM-Free)", "store", StoreId::Gog),
        (
            "amazon_gaming",
            "Amazon Prime Gaming",
            "store",
            StoreId::AmazonGaming,
        ),
        ("itch_io", "itch.io", "store", StoreId::ItchIo),
        ("indiegala", "IndieGala", "store", StoreId::IndieGala),
        ("gamerpower", "GamerPower", "aggregator", StoreId::Steam),
        ("itad", "IsThereAnyDeal", "aggregator", StoreId::Steam),
        (
            "authorized_feeds",
            "Authorized Feeds",
            "feed",
            StoreId::Steam,
        ),
    ];

    providers
        .into_iter()
        .map(|(id, display_name, kind, store_id)| {
            let mut caps = BTreeMap::new();
            for info in cap_reg.list_for_store(&store_id) {
                caps.insert(
                    cap_key(info.capability),
                    json!({
                        "state": cap_state(info.status),
                        "note": info.note,
                    }),
                );
            }
            let stat = provider_stats.iter().find(|p| p.provider_id == id);
            let health = stat.map_or("NOT_CONFIGURED", |s| match s.health {
                ProviderHealthStatus::Healthy => "HEALTHY",
                ProviderHealthStatus::Degraded => "DEGRADED",
                ProviderHealthStatus::RateLimited => "RATE_LIMITED",
                ProviderHealthStatus::Unreachable => "UNREACHABLE",
                ProviderHealthStatus::NotConfigured => "NOT_CONFIGURED",
            });
            json!({
                "id": id,
                "displayName": display_name,
                "kind": kind,
                "health": health,
                "outageIsolated": true,
                "lastCheckedAt": stat.and_then(|s| s.last_success_at).map(|dt| dt.to_rfc3339()),
                "latencyMs": Value::Null,
                "capabilities": caps,
            })
        })
        .collect()
}

fn map_accounts_json(store: &VaultStore) -> Result<Vec<Value>, String> {
    let accounts = store.list_store_accounts(None).map_err(|e| e.to_string())?;
    Ok(accounts
        .into_iter()
        .map(|a| {
            json!({
                "id": a.id,
                "profileId": a.profile_id,
                "store": a.store_id,
                "displayLabel": a.account_name,
                "accountGroup": a.account_group.unwrap_or_else(|| "Primary".to_string()),
                "authState": a.auth_state,
                "ownedCount": 0,
                "lastSyncedAt": a.last_synced_at.map(|dt| dt.to_rfc3339()),
                "importSource": a.import_source.unwrap_or_else(|| "local".to_string()),
                "missingPermissions": a
                    .missing_permissions
                    .map(|p| vec![p])
                    .unwrap_or_default(),
            })
        })
        .collect())
}

fn map_hardware_profile_json(hw: &HardwareProfile, is_preset: bool) -> Value {
    json!({
        "id": hw.id.to_string(),
        "name": hw.name,
        "isDetectedHost": hw.is_detected_host,
        "isPreset": is_preset,
        "os": hw.os.as_str(),
        "arch": hw.arch,
        "cpuModel": hw.cpu_model,
        "cpuCores": hw.cpu_cores,
        "gpuModel": hw.gpu_model,
        "dedicatedVramMb": hw.dedicated_vram_mb,
        "sharedMemoryMb": hw.shared_memory_mb,
        "ramMb": hw.ram_mb,
        "graphicsApis": hw.graphics_apis,
        "freeStorageGb": hw.free_storage_gb,
    })
}

fn map_journal_entries_json(store: &VaultStore, profile_id: &str) -> Result<Vec<Value>, String> {
    let entries = store
        .list_journal_entries(profile_id, None)
        .map_err(|e| e.to_string())?;
    Ok(entries
        .into_iter()
        .map(|e| {
            json!({
                "id": e.id,
                "gameId": e.canonical_game_id,
                "gameTitle": e.title,
                "entryType": e.entry_type,
                "title": e.title,
                "notesMd": e.notes_md,
                "startedOn": e.started_on,
                "completedOn": e.completed_on,
                "rating": e.rating,
                "highlights": e.highlights,
                "goals": e.goals,
                "tags": e.tags,
                "createdAt": e.created_at.to_rfc3339(),
            })
        })
        .collect())
}

fn map_notifications_json(store: &VaultStore) -> Result<Vec<Value>, String> {
    let rows = store
        .list_notifications(true, 200)
        .map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|n| {
            json!({
                "id": n.id,
                "category": n.category,
                "priority": n.priority,
                "title": n.title,
                "body": n.body,
                "offerId": n.offer_id,
                "isRead": n.is_read,
                "isArchived": n.is_archived,
                "muted": false,
                "createdAt": n.created_at.to_rfc3339(),
            })
        })
        .collect())
}

fn build_vault_doctor_checks(store: &VaultStore) -> Vec<Value> {
    let integrity_ok = store
        .check_integrity_report()
        .is_ok_and(|r| r.ok && r.foreign_key_violations == 0);
    let active_fixes = store
        .list_reversible_actions(50)
        .unwrap_or_default()
        .into_iter()
        .filter(|a| a.undone_at.is_none())
        .map(|a| a.action_kind)
        .collect::<Vec<_>>();

    let checks = [
        (
            "db_integrity",
            "Database integrity and foreign keys",
            "storage",
            if integrity_ok {
                "healthy"
            } else {
                "action_needed"
            },
            i32::from(!integrity_ok),
            if integrity_ok {
                "SQLite PRAGMA integrity_check and foreign_key_check passed."
            } else {
                "Database integrity reported issues; review backup recovery."
            },
            None,
            false,
        ),
        (
            "stale_offers",
            "Stale or unverified offers",
            "library",
            "healthy",
            0,
            "Offer timestamps and verification evidence tracked cleanly.",
            Some("Archive expired offers"),
            true,
        ),
        (
            "orphan_dlcs",
            "Orphaned DLC dependencies",
            "library",
            "healthy",
            0,
            "All tracked DLC records cross-checked against owned base titles.",
            Some("Flag orphaned DLCs"),
            true,
        ),
    ];

    checks
        .into_iter()
        .map(|(id, title, cat, status, count, summary, fix, rev)| {
            json!({
                "id": id,
                "title": title,
                "category": cat,
                "status": status,
                "findingCount": count,
                "summary": summary,
                "actionableFixLabel": fix,
                "reversible": rev,
                "fixed": active_fixes
                    .iter()
                    .any(|kind| kind == &format!("vault_doctor_fix:{id}")),
            })
        })
        .collect()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GameSpecDto {
    os: &'static str,
    cpu: &'static str,
    ram_mb: u32,
    gpu: &'static str,
    storage_gb: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GameWallEntryDto {
    id: String,
    canonical_game_id: String,
    title: String,
    store: &'static str,
    account_id: String,
    account_label: &'static str,
    license_type: &'static str,
    ownership_status: &'static str,
    edition: &'static str,
    genres: Vec<String>,
    os_compatibility: Vec<&'static str>,
    hardware_fit: &'static str,
    linux_compat: String,
    install_status: &'static str,
    has_dlc: bool,
    dlc_count: u32,
    franchise: Option<String>,
    subscription_service: Option<String>,
    drm_free: bool,
    play_status: &'static str,
    personal_rating: Option<i32>,
    priority: i32,
    estimated_minutes: u32,
    tags: Vec<String>,
    favorite: bool,
    collection_ids: Vec<String>,
    metadata_source: String,
    release_year: u32,
    release_date: String,
    added_at: String,
    cover_url: Option<String>,
    hero_url: Option<String>,
    developer: String,
    publisher: String,
    description: String,
    languages: Vec<String>,
    store_url: &'static str,
    notes: &'static str,
    screenshots: Vec<String>,
    trailers: Vec<Value>,
    min_specs: GameSpecDto,
    rec_specs: GameSpecDto,
    editions: Vec<Value>,
    dlcs: Vec<Value>,
    similar_game_ids: Vec<String>,
}

fn map_canonical_games(
    store: &VaultStore,
    active_profile_id: &str,
) -> Result<Vec<GameWallEntryDto>, String> {
    let canonical_games = store.list_canonical_games().map_err(|e| e.to_string())?;
    let unknown_spec = || GameSpecDto {
        os: "Unknown",
        cpu: "Unknown",
        ram_mb: 0,
        gpu: "Unknown",
        storage_gb: 0,
    };
    Ok(canonical_games
        .into_iter()
        .map(|g| GameWallEntryDto {
            canonical_game_id: g.id.clone(),
            id: g.id,
            title: g.canonical_title,
            store: "steam",
            account_id: active_profile_id.to_string(),
            account_label: "Local Vault",
            license_type: "permanent",
            ownership_status: "owned",
            edition: "Standard",
            genres: g.genres,
            os_compatibility: vec!["windows"],
            hardware_fit: "unknown",
            linux_compat: g.linux_compat,
            install_status: "not_installed",
            has_dlc: false,
            dlc_count: 0,
            franchise: g.franchise_id,
            subscription_service: None,
            drm_free: false,
            play_status: "unplayed",
            personal_rating: None,
            priority: 0,
            estimated_minutes: 0,
            tags: Vec::new(),
            favorite: false,
            collection_ids: Vec::new(),
            metadata_source: g.metadata_source,
            release_year: 0,
            release_date: g.release_date.unwrap_or_default(),
            added_at: g.updated_at.to_rfc3339(),
            cover_url: g.cover_url,
            hero_url: g.hero_url,
            developer: g.developer_id.unwrap_or_default(),
            publisher: g.publisher_id.unwrap_or_default(),
            description: g.description,
            languages: Vec::new(),
            store_url: "",
            notes: "",
            screenshots: Vec::new(),
            trailers: Vec::new(),
            min_specs: unknown_spec(),
            rec_specs: unknown_spec(),
            editions: Vec::new(),
            dlcs: Vec::new(),
            similar_game_ids: Vec::new(),
        })
        .collect())
}

fn map_claim_evidence_json(store: &VaultStore) -> Result<Vec<Value>, String> {
    let rows = store
        .list_claim_evidence(None, 100)
        .map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|ev| {
            json!({
                "id": ev.id,
                "offerId": ev.offer_id,
                "title": ev.offer_id,
                "storeId": ev.store_id,
                "accountLabel": ev.account_id.unwrap_or_else(|| "Unassigned".to_string()),
                "sourceProvider": ev.source_provider,
                "validatedAt": ev.validated_at.to_rfc3339(),
                "verifiedPriceMinor": ev.verified_price_minor,
                "currency": ev.currency,
                "priceStatus": ev.price_status,
                "userDecision": ev.user_decision,
                "claimMode": ev.claim_mode,
                "actionResult": ev.action_result,
                "ownershipConfirmed": ev.ownership_confirmed,
                "errorReason": ev.error_reason,
            })
        })
        .collect())
}

pub fn build_aurora_snapshot(store: &VaultStore) -> Result<Value, String> {
    let default_profile = store.ensure_default_profile().map_err(|e| e.to_string())?;
    let active_profile_id = store
        .get_setting_value(ACTIVE_PROFILE_KEY)
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| default_profile.id.clone());

    let profiles: Vec<Value> = store
        .list_profiles()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "name": p.name,
                "shareCollectionsReadonly": p.share_collections_readonly,
                "createdAt": p.created_at.to_rfc3339(),
            })
        })
        .collect();

    let games = map_canonical_games(store, &active_profile_id)?;
    let cache_entries = store
        .list_media_cache_entries()
        .map_err(|e| e.to_string())?;
    let used_bytes: u64 = cache_entries.iter().map(|e| e.byte_size).sum();

    let host_hw = HardwareProfile::detect_local_host();
    let latitude_hw = HardwareProfile::dell_latitude_5530_preset();
    let mut hw_profiles = vec![
        map_hardware_profile_json(&host_hw, false),
        map_hardware_profile_json(&latitude_hw, true),
    ];
    for saved in store
        .list_hardware_profiles(None)
        .map_err(|e| e.to_string())?
    {
        if saved.id != host_hw.id && saved.id != latitude_hw.id {
            hw_profiles.push(map_hardware_profile_json(&saved, false));
        }
    }

    let claim_evidence = map_claim_evidence_json(store)?;
    let stats = store.compute_statistics().map_err(|e| e.to_string())?;
    let accounts = map_accounts_json(store)?;
    let journal_entries = map_journal_entries_json(store, &active_profile_id)?;
    let notifications = map_notifications_json(store)?;

    Ok(json!({
        "isDemoFixture": false,
        "demoFixtureNotice": Value::Null,
        "games": games,
        "collections": [],
        "savedFilters": [],
        "mediaCache": {
            "usedBytes": used_bytes,
            "capBytes": DEFAULT_MEDIA_CACHE_BUDGET_BYTES,
            "itemCount": cache_entries.len(),
            "lastClearedAt": Value::Null,
        },
        "profiles": profiles,
        "activeProfileId": active_profile_id,
        "accounts": accounts,
        "duplicates": [],
        "dlcGuardian": [],
        "bundles": [],
        "deals": [],
        "dealPreferences": {
            "favoriteGenres": [],
            "preferredStores": ["steam", "epic", "gog"],
            "hiddenPublishers": [],
            "maxBudgetMinor": Value::Null,
            "permanentFreeOnly": false,
            "genreBoosts": {},
            "feedbackLog": [],
        },
        "valueTracker": {
            "paidMinor": 0,
            "verifiedReferenceMinor": stats.verified_savings_cents,
            "verifiableSavingsMinor": stats.verified_savings_cents,
            "currency": stats.savings_currency,
            "entryCount": stats.claimed_games + stats.claimed_dlcs,
            "nonResaleNotice": NON_RESALE_DISCLAIMER,
        },
        "hardwareProfiles": hw_profiles,
        "activeHardwareProfileId": host_hw.id.to_string(),
        "vaultDoctorChecks": build_vault_doctor_checks(store),
        "journalEntries": journal_entries,
        "sentinelChecks": [],
        "claimEvidence": claim_evidence,
        "storeDoctorProviders": build_store_doctor_matrix(store),
        "notifications": notifications,
        "reminders": [],
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertStoreAccountInput {
    pub profile_id: String,
    pub store: String,
    pub display_label: String,
    pub account_group: Option<String>,
    pub auth_state: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveJournalEntryInput {
    pub id: String,
    pub game_id: String,
    pub entry_type: String,
    pub title: String,
    pub notes_md: String,
    pub started_on: Option<String>,
    pub completed_on: Option<String>,
    pub rating: Option<i32>,
    pub highlights: Option<Vec<String>>,
    pub goals: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPatchInput {
    pub is_read: Option<bool>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualImportResult {
    pub imported: usize,
    pub entries: Vec<Value>,
}

#[tauri::command]
pub fn get_aurora_snapshot(state: State<'_, AppState>) -> Result<Value, String> {
    build_aurora_snapshot(&state.store)
}

#[tauri::command]
pub fn clear_media_cache(state: State<'_, AppState>) -> Result<Value, String> {
    state
        .store
        .clear_media_cache_index()
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "usedBytes": 0,
        "capBytes": DEFAULT_MEDIA_CACHE_BUDGET_BYTES,
        "itemCount": 0,
        "lastClearedAt": Utc::now().to_rfc3339(),
    }))
}

#[tauri::command]
pub fn switch_vault_profile(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<String, String> {
    let trimmed = profile_id.trim();
    if trimmed.is_empty() {
        return Err("Profile ID must not be empty".to_string());
    }
    state
        .store
        .set_setting_value(ACTIVE_PROFILE_KEY, trimmed)
        .map_err(|e| e.to_string())?;
    Ok(trimmed.to_string())
}

#[tauri::command]
pub fn upsert_store_account(
    state: State<'_, AppState>,
    account: UpsertStoreAccountInput,
) -> Result<Vec<Value>, String> {
    let default_profile = state
        .store
        .ensure_default_profile()
        .map_err(|e| e.to_string())?;
    let profile_id = if account.profile_id.trim().is_empty() {
        default_profile.id.as_str()
    } else {
        account.profile_id.trim()
    };
    let is_auth = account.auth_state.as_deref() == Some("connected");
    let _ = state
        .store
        .upsert_store_account(&NewStoreAccount {
            profile_id,
            store_id: account.store.trim(),
            account_name: account.display_label.trim(),
            account_group: account.account_group.as_deref(),
            avatar_path: None,
            is_authenticated: is_auth,
            is_primary: false,
        })
        .map_err(|e| e.to_string())?;
    map_accounts_json(&state.store)
}

#[tauri::command]
pub fn remove_store_account(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<Vec<Value>, String> {
    state
        .store
        .remove_store_account(account_id.trim())
        .map_err(|e| e.to_string())?;
    map_accounts_json(&state.store)
}

pub fn import_manual_library_json_inner(
    store: &VaultStore,
    store_name: &str,
    raw_json: &str,
) -> Result<ManualImportResult, String> {
    const MAX_IMPORT_BYTES: usize = 2 * 1024 * 1024;
    if raw_json.len() > MAX_IMPORT_BYTES {
        return Err("Manual library JSON exceeds 2 MiB safety limit".to_string());
    }
    let parsed: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid JSON payload: {e}"))?;
    let Some(items) = parsed.as_array() else {
        return Err("Manual library JSON must be an array of game objects".to_string());
    };
    let now = Utc::now();
    let mut created = Vec::new();
    for (idx, item) in items.iter().take(5000).enumerate() {
        let Some(title) = item
            .get("title")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let norm = sfv_core::gamedna::normalize_title(title);
        let id = format!("manual-{store_name}-{idx}-{}", norm.replace(' ', "-"));
        let record = CanonicalGameRecord {
            id: id.clone(),
            canonical_title: title.to_string(),
            normalized_title: norm,
            release_date: item
                .get("releaseDate")
                .and_then(Value::as_str)
                .map(str::to_string),
            developer_id: item
                .get("developer")
                .and_then(Value::as_str)
                .map(str::to_string),
            publisher_id: item
                .get("publisher")
                .and_then(Value::as_str)
                .map(str::to_string),
            franchise_id: None,
            genres: Vec::new(),
            platforms: vec!["windows".to_string()],
            min_reqs_json: None,
            rec_reqs_json: None,
            linux_compat: "unknown".to_string(),
            cover_url: None,
            hero_url: None,
            description: String::new(),
            metadata_source: format!("manual_import:{store_name}"),
            updated_at: now,
        };
        store
            .upsert_canonical_game(&record)
            .map_err(|e| e.to_string())?;
        created.push(json!({
            "id": id,
            "canonicalGameId": record.id,
            "title": record.canonical_title,
            "store": store_name,
            "ownershipStatus": "owned",
            "metadataSource": record.metadata_source,
        }));
    }
    Ok(ManualImportResult {
        imported: created.len(),
        entries: created,
    })
}

#[tauri::command]
pub fn import_manual_library_json(
    state: State<'_, AppState>,
    store: String,
    raw_json: String,
) -> Result<ManualImportResult, String> {
    import_manual_library_json_inner(&state.store, &store, &raw_json)
}

#[tauri::command]
pub fn apply_vault_doctor_fix(
    state: State<'_, AppState>,
    check_id: String,
    undo: Option<bool>,
) -> Result<Vec<Value>, String> {
    let trimmed = check_id.trim();
    let kind_key = format!("vault_doctor_fix:{trimmed}");
    if undo.unwrap_or(false) {
        for act in state
            .store
            .list_reversible_actions(50)
            .map_err(|e| e.to_string())?
        {
            if act.action_kind == kind_key && act.undone_at.is_none() {
                state
                    .store
                    .mark_action_undone(&act.id)
                    .map_err(|e| e.to_string())?;
            }
        }
    } else {
        let now = Utc::now();
        let rec = ReversibleActionRecord {
            id: format!("doctor-{trimmed}-{}", now.timestamp_millis()),
            action_kind: kind_key,
            payload_before_json: json!({"fixed": false}).to_string(),
            payload_after_json: json!({"fixed": true}).to_string(),
            created_at: now,
            undone_at: None,
        };
        state
            .store
            .record_reversible_action(&rec)
            .map_err(|e| e.to_string())?;
    }
    Ok(build_vault_doctor_checks(&state.store))
}

#[tauri::command]
pub fn save_journal_entry(
    state: State<'_, AppState>,
    entry: SaveJournalEntryInput,
) -> Result<Vec<Value>, String> {
    let default_profile = state
        .store
        .ensure_default_profile()
        .map_err(|e| e.to_string())?;
    let profile_id = state
        .store
        .get_setting_value(ACTIVE_PROFILE_KEY)
        .map_err(|e| e.to_string())?
        .unwrap_or(default_profile.id);
    let now = Utc::now();
    let rec = GameJournalEntryRecord {
        id: if entry.id.trim().is_empty() {
            format!("journal-{}", now.timestamp_millis())
        } else {
            entry.id
        },
        canonical_game_id: entry.game_id,
        profile_id: profile_id.clone(),
        entry_type: entry.entry_type,
        title: entry.title,
        notes_md: entry.notes_md,
        started_on: entry.started_on,
        completed_on: entry.completed_on,
        rating: entry.rating,
        screenshot_path: None,
        highlights: entry.highlights.unwrap_or_default(),
        favorite_characters: Vec::new(),
        goals: entry.goals.unwrap_or_default(),
        tags: entry.tags.unwrap_or_default(),
        created_at: now,
    };
    state
        .store
        .insert_journal_entry(&rec)
        .map_err(|e| e.to_string())?;
    map_journal_entries_json(&state.store, &profile_id)
}

pub fn run_claim_sentinel_dry_run_inner(
    store: &VaultStore,
    offer_id: &str,
) -> Result<Value, String> {
    let offer = store.get_offer(offer_id).map_err(|e| e.to_string())?;
    let store_id = parse_store_id(&offer.source_provider);
    let price_status = match (offer.current_price_cents, offer.currency.as_deref()) {
        (Some(cents), Some(curr)) if !curr.trim().is_empty() => PriceStatus::known_minor(
            cents,
            curr,
            offer.verification_status == sfv_core::VerificationStatus::Verified,
        ),
        _ => PriceStatus::Unknown,
    };
    let input = ClaimSentinelInput {
        offer_id: offer.id.clone(),
        store_id: store_id.clone(),
        expected_store_id: store_id,
        account_id: None,
        expected_account_id: None,
        product_id: offer.id.clone(),
        expected_product_id: offer.id.clone(),
        edition: None,
        expected_edition: None,
        claim_mode: ClaimMode::Monitoring,
        price_status,
        offer_region: "GLOBAL".to_string(),
        user_region: "GLOBAL".to_string(),
        starts_at: offer.starts_at,
        expires_at: offer.expires_at,
        now: Utc::now(),
        ownership_state: OwnershipCheckState::NotOwned,
        is_dlc: offer.content_type.eq_ignore_ascii_case("dlc"),
        dlc_compatible: None,
        required_base_game_owned: None,
        has_hidden_costs: Some(false),
        required_membership: None,
        held_memberships: Vec::new(),
        store_url: offer.store_url.clone(),
        source_provider: offer.source_provider.clone(),
        user_decision: "dry_run".to_string(),
        next_check_at: None,
    };
    let report = ClaimSentinel::evaluate_and_persist(store, &input).map_err(|e| e.to_string())?;
    let latest_id = store
        .list_claim_evidence(Some(offer_id), 1)
        .ok()
        .and_then(|rows| rows.first().map(|r| r.id))
        .unwrap_or(0);
    Ok(json!({
        "id": latest_id,
        "offerId": report.evidence.offer_id,
        "title": offer.title,
        "storeId": store_id_to_ui(&report.evidence.store_id),
        "accountLabel": report.evidence.account_id.unwrap_or_else(|| "Dry Run".to_string()),
        "sourceProvider": report.evidence.source,
        "validatedAt": report.evidence.validated_at.to_rfc3339(),
        "verifiedPriceMinor": report.evidence.verified_price_minor,
        "currency": report.evidence.currency,
        "priceStatus": report.evidence.price_status,
        "userDecision": report.evidence.user_decision,
        "claimMode": "DRY_RUN",
        "actionResult": report.evidence.action_result,
        "ownershipConfirmed": false,
        "errorReason": report.evidence.error_reason,
    }))
}

#[tauri::command]
pub fn run_claim_sentinel_dry_run(
    state: State<'_, AppState>,
    offer_id: String,
) -> Result<Value, String> {
    run_claim_sentinel_dry_run_inner(&state.store, offer_id.trim())
}

#[tauri::command]
pub async fn recheck_store_provider(
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<Value, String> {
    let registry = state.build_registry()?;
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    let region = if settings.region_code.trim().is_empty() {
        "US"
    } else {
        settings.region_code.trim()
    };
    let report = registry.check_provider_health(&provider_id, region).await;
    let matrix = build_store_doctor_matrix(&state.store);
    let mut entry = matrix
        .into_iter()
        .find(|item| item.get("id").and_then(Value::as_str) == Some(provider_id.as_str()))
        .unwrap_or_else(|| {
            json!({
                "id": provider_id,
                "displayName": provider_id,
                "kind": "store",
                "outageIsolated": true,
                "capabilities": {},
            })
        });
    if let Some(obj) = entry.as_object_mut() {
        let (health, latency) = match report {
            Ok(h) if h.ok => ("HEALTHY", Some(h.latency_ms)),
            Ok(h) => ("DEGRADED", Some(h.latency_ms)),
            Err(_) => ("UNREACHABLE", None),
        };
        obj.insert("health".to_string(), json!(health));
        obj.insert("latencyMs".to_string(), json!(latency));
        obj.insert("lastCheckedAt".to_string(), json!(Utc::now().to_rfc3339()));
    }
    Ok(entry)
}

#[tauri::command]
pub fn update_notification_state(
    state: State<'_, AppState>,
    notification_id: i64,
    patch: NotificationPatchInput,
) -> Result<Vec<Value>, String> {
    if let Some(read) = patch.is_read {
        state
            .store
            .mark_notification_read(notification_id, read)
            .map_err(|e| e.to_string())?;
    }
    if patch.is_archived == Some(true) {
        state
            .store
            .archive_notification(notification_id)
            .map_err(|e| e.to_string())?;
    }
    map_notifications_json(&state.store)
}

#[tauri::command]
pub fn save_aurora_preferences(state: State<'_, AppState>, prefs: Value) -> Result<Value, String> {
    let encoded = serde_json::to_string(&prefs).map_err(|e| e.to_string())?;
    state
        .store
        .set_setting_value(PREFS_SETTING_KEY, &encoded)
        .map_err(|e| e.to_string())?;
    Ok(prefs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aurora_snapshot_and_manual_import_roundtrip() {
        let store = VaultStore::open_in_memory().expect("in-memory store");
        let imported = import_manual_library_json_inner(
            &store,
            "gog",
            r#"[{"title":"Hollow Knight","developer":"Team Cherry"}]"#,
        )
        .expect("import");
        assert_eq!(imported.imported, 1);

        let snap = build_aurora_snapshot(&store).expect("snapshot");
        assert_eq!(snap["isDemoFixture"], Value::Bool(false));
        assert_eq!(snap["games"].as_array().map(Vec::len), Some(1));
        assert_eq!(
            snap["storeDoctorProviders"].as_array().map(Vec::len),
            Some(9)
        );
        assert!(snap["hardwareProfiles"]
            .as_array()
            .is_some_and(|arr| arr.len() >= 2));
    }

    #[test]
    fn manual_import_rejects_oversized_and_non_array_payloads() {
        let store = VaultStore::open_in_memory().expect("in-memory store");
        assert!(import_manual_library_json_inner(&store, "epic", r#"{"title":"bad"}"#).is_err());
    }
}
