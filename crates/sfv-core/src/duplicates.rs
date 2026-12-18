use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::dlc::EditionTier;
use crate::gamedna::{evaluate_game_match, normalize_title, GameDnaCandidate, MatchConfidence};
use crate::{AccountId, CanonicalGameId, LicenseType, ProductId, StoreId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateWarningState {
    AlreadyOwned,
    EquivalentEditionOwned,
    BetterEditionOwned,
    TemporaryAccessOnly,
    PossibleDuplicate,
    NoKnownDuplicate,
    OwnershipUnknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedGameRecord {
    pub account_id: AccountId,
    pub store_id: StoreId,
    pub product_id: ProductId,
    pub canonical_game_id: Option<CanonicalGameId>,
    pub title: String,
    pub edition_tier: EditionTier,
    pub edition_name: Option<String>,
    pub license_type: LicenseType,
    pub is_dlc: bool,
    pub included_dlc_ids: Vec<String>,
    pub ownership_verified: bool,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_year: Option<i32>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateOfferCheck {
    pub store_id: StoreId,
    pub account_id: Option<AccountId>,
    pub product_id: ProductId,
    pub canonical_game_id: Option<CanonicalGameId>,
    pub title: String,
    pub edition_tier: EditionTier,
    pub edition_name: Option<String>,
    pub is_dlc: bool,
    pub bundle_item_titles: Vec<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_year: Option<i32>,
    pub library_ownership_known: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateMatchDetail {
    pub account_id: AccountId,
    pub store_id: StoreId,
    pub product_id: ProductId,
    pub title: String,
    pub edition_tier: EditionTier,
    pub license_type: LicenseType,
    pub match_confidence: MatchConfidence,
    pub is_same_store: bool,
    pub is_same_account: bool,
    pub includes_candidate_dlc: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateReport {
    pub state: DuplicateWarningState,
    pub matches: Vec<DuplicateMatchDetail>,
    pub owned_bundle_overlap_count: usize,
    pub recommendation: String,
}

const fn is_temporary_license(license: LicenseType) -> bool {
    matches!(
        license,
        LicenseType::Temporary | LicenseType::Subscription | LicenseType::CloudGaming
    )
}

fn build_match_detail(
    owned: &OwnedGameRecord,
    confidence: MatchConfidence,
    is_same_store: bool,
    is_same_account: bool,
    includes_candidate_dlc: bool,
    reason: String,
) -> DuplicateMatchDetail {
    DuplicateMatchDetail {
        account_id: owned.account_id.clone(),
        store_id: owned.store_id.clone(),
        product_id: owned.product_id.clone(),
        title: owned.title.clone(),
        edition_tier: owned.edition_tier,
        license_type: owned.license_type,
        match_confidence: confidence,
        is_same_store,
        is_same_account,
        includes_candidate_dlc,
        reason,
    }
}

fn match_record(
    candidate: &CandidateOfferCheck,
    owned: &OwnedGameRecord,
) -> Option<DuplicateMatchDetail> {
    let same_store = candidate.store_id == owned.store_id;
    let same_account = candidate
        .account_id
        .as_ref()
        .is_some_and(|acc| acc == &owned.account_id);

    if candidate.is_dlc
        && owned
            .included_dlc_ids
            .iter()
            .any(|id| id == candidate.product_id.as_str())
    {
        return Some(build_match_detail(
            owned,
            MatchConfidence::Confirmed,
            same_store,
            same_account,
            true,
            format!("DLC is already included in owned edition '{}'", owned.title),
        ));
    }

    if same_store && candidate.product_id == owned.product_id {
        return Some(build_match_detail(
            owned,
            MatchConfidence::Confirmed,
            true,
            same_account,
            false,
            "Exact same store product ID match".to_string(),
        ));
    }

    if let (Some(c_canon), Some(o_canon)) = (&candidate.canonical_game_id, &owned.canonical_game_id)
    {
        if c_canon == o_canon && candidate.is_dlc == owned.is_dlc {
            return Some(build_match_detail(
                owned,
                MatchConfidence::Confirmed,
                same_store,
                same_account,
                false,
                "Confirmed canonical GameDNA identity match".to_string(),
            ));
        }
    }

    if candidate.is_dlc != owned.is_dlc {
        return None;
    }

    let kind = if candidate.is_dlc { "dlc" } else { "game" }.to_string();
    let left = GameDnaCandidate {
        store_id: candidate.store_id.clone(),
        external_id: None,
        title: candidate.title.clone(),
        developer: candidate.developer.clone(),
        publisher: candidate.publisher.clone(),
        release_year: candidate.release_year,
        edition: candidate.edition_name.clone(),
        platform: None,
        product_type: Some(kind.clone()),
    };
    let right = GameDnaCandidate {
        store_id: owned.store_id.clone(),
        external_id: None,
        title: owned.title.clone(),
        developer: owned.developer.clone(),
        publisher: owned.publisher.clone(),
        release_year: owned.release_year,
        edition: owned.edition_name.clone(),
        platform: None,
        product_type: Some(kind),
    };

    let verdict = evaluate_game_match(&left, &right);
    match verdict.confidence {
        MatchConfidence::Confirmed
        | MatchConfidence::HighConfidence
        | MatchConfidence::PossibleMatch => Some(build_match_detail(
            owned,
            verdict.confidence,
            same_store,
            same_account,
            false,
            verdict.reason,
        )),
        MatchConfidence::Unknown | MatchConfidence::Rejected => None,
    }
}

fn count_bundle_overlap(bundle_titles: &[String], owned_library: &[OwnedGameRecord]) -> usize {
    if bundle_titles.is_empty() {
        return 0;
    }
    let owned_norms: Vec<String> = owned_library
        .iter()
        .map(|o| normalize_title(&o.title))
        .filter(|s| !s.is_empty())
        .collect();

    bundle_titles
        .iter()
        .filter(|item| {
            let norm = normalize_title(item);
            !norm.is_empty() && owned_norms.iter().any(|o| o == &norm)
        })
        .count()
}

fn classify_matches(
    candidate: &CandidateOfferCheck,
    matches: &[DuplicateMatchDetail],
) -> (DuplicateWarningState, String) {
    let strong_matches: Vec<&DuplicateMatchDetail> = matches
        .iter()
        .filter(|m| {
            matches!(
                m.match_confidence,
                MatchConfidence::Confirmed | MatchConfidence::HighConfidence
            )
        })
        .collect();

    if strong_matches.is_empty() {
        return (
            DuplicateWarningState::PossibleDuplicate,
            "Title matches an item in your library without full metadata corroboration; verify before claiming.".to_string(),
        );
    }

    let permanent_matches: Vec<&DuplicateMatchDetail> = strong_matches
        .iter()
        .copied()
        .filter(|m| !is_temporary_license(m.license_type))
        .collect();

    if permanent_matches.is_empty() {
        return (
            DuplicateWarningState::TemporaryAccessOnly,
            "You only hold temporary or subscription access; claiming a permanent copy is still useful.".to_string(),
        );
    }

    if let Some(better) = permanent_matches.iter().find(|m| {
        m.includes_candidate_dlc
            || match (m.edition_tier.rank(), candidate.edition_tier.rank()) {
                (Some(owned_r), Some(cand_r)) => owned_r > cand_r,
                _ => false,
            }
    }) {
        return (
            DuplicateWarningState::BetterEditionOwned,
            format!(
                "You already own a higher edition ('{}' on {}, account '{}').",
                better.title, better.store_id, better.account_id
            ),
        );
    }

    if let Some(exact) = permanent_matches
        .iter()
        .find(|m| m.is_same_store && m.is_same_account && m.product_id == candidate.product_id)
    {
        return (
            DuplicateWarningState::AlreadyOwned,
            format!(
                "Already owned on {} (account '{}').",
                exact.store_id, exact.account_id
            ),
        );
    }

    if let Some(first) = permanent_matches.first() {
        return (
            DuplicateWarningState::EquivalentEditionOwned,
            format!(
                "Equivalent edition already owned on {} (account '{}'); cross-store licenses remain separate.",
                first.store_id, first.account_id
            ),
        );
    }

    (
        DuplicateWarningState::PossibleDuplicate,
        "Review matching library entries before claiming.".to_string(),
    )
}

/// Evaluates whether a candidate offer duplicates an owned game, edition, DLC, or bundle item.
#[must_use]
pub fn detect_duplicates(
    candidate: &CandidateOfferCheck,
    owned_library: &[OwnedGameRecord],
) -> DuplicateReport {
    let matches: Vec<DuplicateMatchDetail> = owned_library
        .iter()
        .filter_map(|owned| match_record(candidate, owned))
        .collect();

    let owned_bundle_overlap_count =
        count_bundle_overlap(&candidate.bundle_item_titles, owned_library);

    if matches.is_empty() {
        let (state, recommendation) = if candidate.library_ownership_known {
            (
                DuplicateWarningState::NoKnownDuplicate,
                "No duplicate detected across synced library records.".to_string(),
            )
        } else {
            (
                DuplicateWarningState::OwnershipUnknown,
                "Library ownership is not synced for this store; verify manually before claiming."
                    .to_string(),
            )
        };
        return DuplicateReport {
            state,
            matches,
            owned_bundle_overlap_count,
            recommendation,
        };
    }

    let (state, recommendation) = classify_matches(candidate, &matches);
    DuplicateReport {
        state,
        matches,
        owned_bundle_overlap_count,
        recommendation,
    }
}
