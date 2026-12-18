use serde::{Deserialize, Serialize};

use crate::universal_ids::{CanonicalGameId, StoreId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameDnaRelationType {
    SameGame,
    AlternativeEdition,
    Remaster,
    Remake,
    Sequel,
    Prequel,
    DlcOf,
    IncludedInBundle,
    SoundtrackOf,
    DemoOf,
    RequiresBaseGame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchConfidence {
    Confirmed,
    HighConfidence,
    PossibleMatch,
    Unknown,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchSignal {
    ExternalIdMatch,
    TitleExact,
    TitleNormalized,
    DeveloperMatch,
    PublisherMatch,
    ReleaseYearMatch,
    EditionMatch,
    PlatformOverlap,
    ProductTypeMatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDnaCandidate {
    pub store_id: StoreId,
    pub external_id: Option<String>,
    pub title: String,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_year: Option<i32>,
    pub edition: Option<String>,
    pub platform: Option<String>,
    pub product_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDnaMatchVerdict {
    pub confidence: MatchConfidence,
    pub signals: Vec<MatchSignal>,
    /// Store-independent identity never implies cross-store license compatibility.
    pub cross_store_license_compatible: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ManualOverrideAction {
    Confirm,
    Reject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverrideUndoToken {
    pub previous_confidence: MatchConfidence,
    pub previous_manual_flag: bool,
    pub previous_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDnaEdge {
    pub canonical_game_id: CanonicalGameId,
    pub target_product_id: String,
    pub relation_type: GameDnaRelationType,
    pub confidence: MatchConfidence,
    pub is_manual_override: bool,
    pub override_note: Option<String>,
}

impl GameDnaEdge {
    #[must_use]
    pub fn new(
        canonical_game_id: CanonicalGameId,
        target_product_id: impl Into<String>,
        relation_type: GameDnaRelationType,
        confidence: MatchConfidence,
    ) -> Self {
        Self {
            canonical_game_id,
            target_product_id: target_product_id.into(),
            relation_type,
            confidence,
            is_manual_override: false,
            override_note: None,
        }
    }

    pub fn apply_manual_override(
        &mut self,
        action: ManualOverrideAction,
        note: impl Into<String>,
    ) -> OverrideUndoToken {
        let token = OverrideUndoToken {
            previous_confidence: self.confidence,
            previous_manual_flag: self.is_manual_override,
            previous_note: self.override_note.clone(),
        };
        self.confidence = match action {
            ManualOverrideAction::Confirm => MatchConfidence::Confirmed,
            ManualOverrideAction::Reject => MatchConfidence::Rejected,
        };
        self.is_manual_override = true;
        self.override_note = Some(note.into());
        token
    }

    pub fn undo_override(&mut self, token: &OverrideUndoToken) {
        self.confidence = token.previous_confidence;
        self.is_manual_override = token.previous_manual_flag;
        self.override_note.clone_from(&token.previous_note);
    }
}

/// Normalizes a game title for deterministic candidate comparison while stripping
/// edition markers and punctuation noise.
#[must_use]
pub fn normalize_title(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    let stripped = lower
        .replace("game of the year edition", "")
        .replace("definitive edition", "")
        .replace("standard edition", "")
        .replace("complete edition", "")
        .replace("ultimate edition", "")
        .replace("deluxe edition", "");
    stripped
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalized_opt(val: Option<&str>) -> Option<String> {
    val.map(|s| {
        s.trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
    .filter(|s| !s.is_empty())
}

fn collect_metadata_signals(
    left: &GameDnaCandidate,
    right: &GameDnaCandidate,
    signals: &mut Vec<MatchSignal>,
) -> (u8, bool) {
    let mut metadata_corroboration = 0u8;
    let mut metadata_conflict = false;

    if let (Some(dl), Some(dr)) = (
        normalized_opt(left.developer.as_deref()),
        normalized_opt(right.developer.as_deref()),
    ) {
        if dl == dr {
            signals.push(MatchSignal::DeveloperMatch);
            metadata_corroboration += 1;
        } else {
            metadata_conflict = true;
        }
    }

    if let (Some(pl), Some(pr)) = (
        normalized_opt(left.publisher.as_deref()),
        normalized_opt(right.publisher.as_deref()),
    ) {
        if pl == pr {
            signals.push(MatchSignal::PublisherMatch);
            metadata_corroboration += 1;
        } else {
            metadata_conflict = true;
        }
    }

    if let (Some(yl), Some(yr)) = (left.release_year, right.release_year) {
        if yl == yr {
            signals.push(MatchSignal::ReleaseYearMatch);
            metadata_corroboration += 1;
        } else if (yl - yr).abs() > 1 {
            metadata_conflict = true;
        }
    }

    for (l_opt, r_opt, signal) in [
        (
            left.edition.as_deref(),
            right.edition.as_deref(),
            MatchSignal::EditionMatch,
        ),
        (
            left.platform.as_deref(),
            right.platform.as_deref(),
            MatchSignal::PlatformOverlap,
        ),
        (
            left.product_type.as_deref(),
            right.product_type.as_deref(),
            MatchSignal::ProductTypeMatch,
        ),
    ] {
        if let (Some(lv), Some(rv)) = (normalized_opt(l_opt), normalized_opt(r_opt)) {
            if lv == rv {
                signals.push(signal);
            }
        }
    }

    (metadata_corroboration, metadata_conflict)
}

/// Evaluates whether two store products represent the same canonical game.
///
/// A matching title alone can never reach `Confirmed` or `HighConfidence`: it
/// requires corroboration from an authorized external ID or multiple metadata signals.
#[must_use]
pub fn evaluate_game_match(
    left: &GameDnaCandidate,
    right: &GameDnaCandidate,
) -> GameDnaMatchVerdict {
    let mut signals = Vec::new();
    let cross_store_license_compatible = left.store_id == right.store_id;

    if let (Some(ext_l), Some(ext_r)) = (&left.external_id, &right.external_id) {
        if !ext_l.trim().is_empty() && ext_l.eq_ignore_ascii_case(ext_r) {
            signals.push(MatchSignal::ExternalIdMatch);
        }
    }

    let exact_title = left.title.trim().eq_ignore_ascii_case(right.title.trim());
    let norm_l = normalize_title(&left.title);
    let norm_r = normalize_title(&right.title);
    let title_matches = !norm_l.is_empty() && norm_l == norm_r;
    if exact_title {
        signals.push(MatchSignal::TitleExact);
    } else if title_matches {
        signals.push(MatchSignal::TitleNormalized);
    }

    let (metadata_corroboration, metadata_conflict) =
        collect_metadata_signals(left, right, &mut signals);

    if signals.contains(&MatchSignal::ExternalIdMatch) && title_matches && !metadata_conflict {
        return GameDnaMatchVerdict {
            confidence: MatchConfidence::Confirmed,
            signals,
            cross_store_license_compatible,
            reason: "Authorized external ID and title match without metadata conflicts".to_string(),
        };
    }

    if title_matches && metadata_corroboration >= 2 && !metadata_conflict {
        return GameDnaMatchVerdict {
            confidence: MatchConfidence::HighConfidence,
            signals,
            cross_store_license_compatible,
            reason:
                "Normalized title corroborated by multiple developer, publisher, or release signals"
                    .to_string(),
        };
    }

    if title_matches {
        return GameDnaMatchVerdict {
            confidence: MatchConfidence::PossibleMatch,
            signals,
            cross_store_license_compatible,
            reason: if metadata_conflict {
                "Title matches, but developer, publisher, or release year conflicts; manual confirmation required".to_string()
            } else {
                "Title matches without sufficient corroborating signals; never auto-merged"
                    .to_string()
            },
        };
    }

    GameDnaMatchVerdict {
        confidence: MatchConfidence::Unknown,
        signals,
        cross_store_license_compatible,
        reason: "Insufficient shared identity signals".to_string(),
    }
}
