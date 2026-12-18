use std::collections::{BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::{AccountId, ProductId, StoreId, UniversalOffer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DlcCompatibilityState {
    Compatible,
    AlreadyOwned,
    BaseGameRequired,
    FreeDlcAvailable,
    UnknownCompatibility,
    VerificationRequired,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum EditionTier {
    #[default]
    Standard,
    Deluxe,
    Complete,
    Ultimate,
    Unknown,
}

impl EditionTier {
    /// Returns a comparable rank for known tiers (`Standard < Deluxe < Complete < Ultimate`).
    #[must_use]
    pub const fn rank(self) -> Option<u8> {
        match self {
            Self::Standard => Some(1),
            Self::Deluxe => Some(2),
            Self::Complete => Some(3),
            Self::Ultimate => Some(4),
            Self::Unknown => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Deluxe => "deluxe",
            Self::Complete => "complete",
            Self::Ultimate => "ultimate",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DlcCheckStatus {
    Compatible,
    AlreadyOwned,
    BaseGameMissing,
    StoreMismatch,
    AccountMismatch,
    EditionIncompatible,
    PlatformMismatch,
    RegionMismatch,
    OrphanDlc,
    UnconfirmedCompatibility,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedBaseGame {
    pub store_id: StoreId,
    pub account_id: AccountId,
    pub product_id: ProductId,
    pub edition_tier: EditionTier,
    pub edition_name: Option<String>,
    pub platforms: Vec<String>,
    pub region: String,
    pub included_dlc_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DlcOfferContext {
    pub offer_id: String,
    pub store_id: StoreId,
    pub target_account_id: AccountId,
    pub product_id: ProductId,
    pub title: String,
    pub required_base_product_id: Option<String>,
    pub required_base_editions: Vec<EditionTier>,
    pub platforms: Vec<String>,
    pub region: String,
    pub compatibility_confirmed: bool,
    pub is_free_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DlcGuardianVerdict {
    pub status: DlcCheckStatus,
    pub legacy_state: DlcCompatibilityState,
    pub is_orphan: bool,
    pub blocking_reasons: Vec<String>,
    pub recommendation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedDlcEntry {
    pub store_id: StoreId,
    pub account_id: AccountId,
    pub product_id: ProductId,
    pub title: String,
    pub required_base_product_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrphanDlcFinding {
    pub dlc_product_id: ProductId,
    pub store_id: StoreId,
    pub account_id: AccountId,
    pub title: String,
    pub missing_base_product_id: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimPriorityItem {
    pub offer_id: String,
    pub product_id: String,
    pub store_id: StoreId,
    pub is_dlc: bool,
    pub required_base_product_id: Option<String>,
    pub is_free_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditionInfo {
    pub edition_name: String,
    pub tier: EditionTier,
    pub verified_included_items: Vec<String>,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditionDelta {
    pub edition_name: String,
    pub tier: EditionTier,
    pub additional_verified_items: Vec<String>,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditionComparison {
    pub editions: Vec<EditionInfo>,
    pub shared_verified_items: Vec<String>,
    pub verifiable_deltas: Vec<EditionDelta>,
    pub unverified_editions: Vec<String>,
}

#[must_use]
pub fn evaluate_dlc_compatibility<S: std::hash::BuildHasher>(
    offer: &UniversalOffer,
    owned_product_ids: &HashSet<String, S>,
    required_base_product_id: Option<&str>,
) -> DlcCompatibilityState {
    if owned_product_ids.contains(&offer.product_id.to_string()) {
        return DlcCompatibilityState::AlreadyOwned;
    }

    if let Some(base_id) = required_base_product_id {
        if !owned_product_ids.contains(base_id) {
            return DlcCompatibilityState::BaseGameRequired;
        }
    }

    DlcCompatibilityState::Compatible
}

fn regions_compatible(dlc_region: &str, base_region: &str) -> bool {
    let dr = dlc_region.trim().to_ascii_uppercase();
    let br = base_region.trim().to_ascii_uppercase();
    dr.is_empty() || br.is_empty() || dr == "GLOBAL" || br == "GLOBAL" || dr == br
}

fn platforms_overlap(dlc_platforms: &[String], base_platforms: &[String]) -> bool {
    if dlc_platforms.is_empty() || base_platforms.is_empty() {
        return true;
    }
    dlc_platforms.iter().any(|dp| {
        let dl = dp.trim().to_ascii_lowercase();
        base_platforms
            .iter()
            .any(|bp| bp.trim().to_ascii_lowercase() == dl)
    })
}

fn edition_compatible(required: &[EditionTier], owned_tier: EditionTier) -> bool {
    if required.is_empty() {
        return true;
    }
    if required.contains(&owned_tier) {
        return true;
    }
    let Some(owned_rank) = owned_tier.rank() else {
        return false;
    };
    required
        .iter()
        .filter_map(|r| r.rank())
        .any(|min_rank| owned_rank >= min_rank)
}

fn verdict(
    status: DlcCheckStatus,
    legacy_state: DlcCompatibilityState,
    is_orphan: bool,
    blocking_reasons: Vec<String>,
    recommendation: impl Into<String>,
) -> DlcGuardianVerdict {
    DlcGuardianVerdict {
        status,
        legacy_state,
        is_orphan,
        blocking_reasons,
        recommendation: recommendation.into(),
    }
}

/// DLC Guardian 2.0: verifies same-store, same-account, edition, platform, region,
/// ownership, orphan status, and confirmation guard before marking a DLC compatible.
#[must_use]
pub fn evaluate_dlc_guardian<S: std::hash::BuildHasher>(
    dlc: &DlcOfferContext,
    owned_bases: &[OwnedBaseGame],
    owned_dlc_ids: &HashSet<String, S>,
) -> DlcGuardianVerdict {
    let dlc_id = dlc.product_id.as_str();
    let included_in_owned_edition = owned_bases.iter().any(|b| {
        b.store_id == dlc.store_id
            && b.account_id == dlc.target_account_id
            && b.included_dlc_ids.iter().any(|id| id == dlc_id)
    });
    if owned_dlc_ids.contains(dlc_id) || included_in_owned_edition {
        return verdict(
            DlcCheckStatus::AlreadyOwned,
            DlcCompatibilityState::AlreadyOwned,
            false,
            vec![
                "DLC is already owned or included in an owned edition on this account".to_string(),
            ],
            "Skip claiming; this DLC is already owned on the target account.",
        );
    }

    if !dlc.compatibility_confirmed {
        return verdict(
            DlcCheckStatus::UnconfirmedCompatibility,
            DlcCompatibilityState::VerificationRequired,
            false,
            vec!["Storefront DLC compatibility metadata is not yet confirmed".to_string()],
            "Verify base game and store compatibility before claiming this DLC.",
        );
    }

    let Some(required_base) = dlc
        .required_base_product_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return verdict(
            DlcCheckStatus::OrphanDlc,
            DlcCompatibilityState::UnknownCompatibility,
            true,
            vec!["DLC does not declare a required base game product ID".to_string()],
            "Confirm which base game this DLC belongs to before claiming.",
        );
    };

    let matching_by_product: Vec<&OwnedBaseGame> = owned_bases
        .iter()
        .filter(|b| b.product_id.as_str() == required_base)
        .collect();

    if matching_by_product.is_empty() {
        return verdict(
            DlcCheckStatus::BaseGameMissing,
            DlcCompatibilityState::BaseGameRequired,
            true,
            vec![format!("Required base game '{required_base}' is not owned")],
            "Acquire or verify the required base game before claiming this DLC.",
        );
    }

    evaluate_base_game_constraints(dlc, &matching_by_product)
}

fn evaluate_base_game_constraints(
    dlc: &DlcOfferContext,
    matching_bases: &[&OwnedBaseGame],
) -> DlcGuardianVerdict {
    let same_store: Vec<&OwnedBaseGame> = matching_bases
        .iter()
        .copied()
        .filter(|b| b.store_id == dlc.store_id)
        .collect();
    if same_store.is_empty() {
        return verdict(
            DlcCheckStatus::StoreMismatch,
            DlcCompatibilityState::BaseGameRequired,
            false,
            vec![format!(
                "Base game is owned on another store, not on {}",
                dlc.store_id
            )],
            "DLC licenses do not transfer across stores; claim only on the store owning the base game.",
        );
    }

    let same_account: Vec<&OwnedBaseGame> = same_store
        .into_iter()
        .filter(|b| b.account_id == dlc.target_account_id)
        .collect();
    if same_account.is_empty() {
        return verdict(
            DlcCheckStatus::AccountMismatch,
            DlcCompatibilityState::BaseGameRequired,
            false,
            vec![format!(
                "Base game is owned on a different {} account than '{}'",
                dlc.store_id, dlc.target_account_id
            )],
            "Switch to the account that owns the base game before claiming this DLC.",
        );
    }

    let edition_ok: Vec<&OwnedBaseGame> = same_account
        .into_iter()
        .filter(|b| edition_compatible(&dlc.required_base_editions, b.edition_tier))
        .collect();
    if edition_ok.is_empty() {
        return verdict(
            DlcCheckStatus::EditionIncompatible,
            DlcCompatibilityState::UnknownCompatibility,
            false,
            vec!["Owned base game edition does not satisfy DLC edition requirements".to_string()],
            "Check edition compatibility on the storefront before claiming.",
        );
    }

    let platform_ok: Vec<&OwnedBaseGame> = edition_ok
        .into_iter()
        .filter(|b| platforms_overlap(&dlc.platforms, &b.platforms))
        .collect();
    if platform_ok.is_empty() {
        return verdict(
            DlcCheckStatus::PlatformMismatch,
            DlcCompatibilityState::UnknownCompatibility,
            false,
            vec!["DLC platforms do not overlap with owned base game platforms".to_string()],
            "Verify OS/platform support for this DLC.",
        );
    }

    if !platform_ok
        .iter()
        .any(|b| regions_compatible(&dlc.region, &b.region))
    {
        return verdict(
            DlcCheckStatus::RegionMismatch,
            DlcCompatibilityState::UnknownCompatibility,
            false,
            vec![format!(
                "DLC region '{}' does not match owned base game region",
                dlc.region
            )],
            "Verify regional compatibility on the storefront before claiming.",
        );
    }

    let legacy_state = if dlc.is_free_verified {
        DlcCompatibilityState::FreeDlcAvailable
    } else {
        DlcCompatibilityState::Compatible
    };
    verdict(
        DlcCheckStatus::Compatible,
        legacy_state,
        false,
        Vec::new(),
        "Compatible with owned base game on the same store and account.",
    )
}

/// Finds owned DLCs that have no matching owned base game on the same store and account.
#[must_use]
pub fn detect_orphan_dlcs(
    owned_dlcs: &[OwnedDlcEntry],
    owned_bases: &[OwnedBaseGame],
) -> Vec<OrphanDlcFinding> {
    let mut findings = Vec::new();
    for dlc in owned_dlcs {
        let Some(base_id) = dlc
            .required_base_product_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            findings.push(OrphanDlcFinding {
                dlc_product_id: dlc.product_id.clone(),
                store_id: dlc.store_id.clone(),
                account_id: dlc.account_id.clone(),
                title: dlc.title.clone(),
                missing_base_product_id: None,
                reason: "DLC has no recorded base game product reference".to_string(),
            });
            continue;
        };

        let has_matching_base = owned_bases.iter().any(|b| {
            b.store_id == dlc.store_id
                && b.account_id == dlc.account_id
                && b.product_id.as_str() == base_id
        });
        if !has_matching_base {
            findings.push(OrphanDlcFinding {
                dlc_product_id: dlc.product_id.clone(),
                store_id: dlc.store_id.clone(),
                account_id: dlc.account_id.clone(),
                title: dlc.title.clone(),
                missing_base_product_id: Some(base_id.to_string()),
                reason: format!(
                    "Base game '{base_id}' is not owned on {} account '{}'",
                    dlc.store_id, dlc.account_id
                ),
            });
        }
    }
    findings
}

/// Orders claimable items so free base games always precede their dependent free DLCs.
#[must_use]
pub fn prioritize_base_and_dlc_claims(items: &[ClaimPriorityItem]) -> Vec<ClaimPriorityItem> {
    let mut ordered = items.to_vec();
    ordered.sort_by(|a, b| {
        let a_priority = u8::from(a.is_dlc);
        let b_priority = u8::from(b.is_dlc);
        a_priority
            .cmp(&b_priority)
            .then_with(|| b.is_free_verified.cmp(&a.is_free_verified))
            .then_with(|| a.offer_id.cmp(&b.offer_id))
    });
    ordered
}

/// Builds a factual comparison of editions showing only verified included items and deltas.
#[must_use]
pub fn compare_editions(editions: &[EditionInfo]) -> EditionComparison {
    let mut sorted = editions.to_vec();
    sorted.sort_by(|a, b| {
        a.tier
            .rank()
            .unwrap_or(u8::MAX)
            .cmp(&b.tier.rank().unwrap_or(u8::MAX))
            .then_with(|| a.edition_name.cmp(&b.edition_name))
    });

    let verified_sets: Vec<BTreeSet<String>> = sorted
        .iter()
        .filter(|e| e.verified)
        .map(|e| {
            e.verified_included_items
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .collect();

    let shared_set: BTreeSet<String> = match verified_sets.split_first() {
        Some((first, rest)) => rest.iter().fold(first.clone(), |acc, set| {
            acc.intersection(set).cloned().collect()
        }),
        None => BTreeSet::new(),
    };

    let unverified_editions = sorted
        .iter()
        .filter(|e| !e.verified)
        .map(|e| e.edition_name.clone())
        .collect();

    let verifiable_deltas = sorted
        .iter()
        .map(|edition| {
            let additional_verified_items = if edition.verified {
                edition
                    .verified_included_items
                    .iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && !shared_set.contains(s))
                    .collect()
            } else {
                Vec::new()
            };
            EditionDelta {
                edition_name: edition.edition_name.clone(),
                tier: edition.tier,
                additional_verified_items,
                verified: edition.verified,
            }
        })
        .collect();

    EditionComparison {
        editions: sorted,
        shared_verified_items: shared_set.into_iter().collect(),
        verifiable_deltas,
        unverified_editions,
    }
}
