use serde::{Deserialize, Serialize};

use crate::CanonicalGameId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BacklogStatus {
    #[default]
    Unplayed,
    Playing,
    Paused,
    Completed,
    Abandoned,
    Replaying,
    Wishlist,
}

impl BacklogStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unplayed => "unplayed",
            Self::Playing => "playing",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Abandoned => "abandoned",
            Self::Replaying => "replaying",
            Self::Wishlist => "wishlist",
        }
    }

    #[must_use]
    pub fn parse_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "playing" => Self::Playing,
            "paused" => Self::Paused,
            "completed" => Self::Completed,
            "abandoned" => Self::Abandoned,
            "replaying" => Self::Replaying,
            "wishlist" => Self::Wishlist,
            _ => Self::Unplayed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SessionLength {
    #[serde(rename = "15m")]
    Min15,
    #[serde(rename = "30m")]
    Min30,
    #[serde(rename = "1h")]
    Hour1,
    #[serde(rename = "2h")]
    Hour2,
    #[serde(rename = "more")]
    More,
}

impl SessionLength {
    #[must_use]
    pub const fn max_minutes(self) -> Option<u32> {
        match self {
            Self::Min15 => Some(15),
            Self::Min30 => Some(30),
            Self::Hour1 => Some(60),
            Self::Hour2 => Some(120),
            Self::More => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayMood {
    Relaxing,
    Challenging,
    Story,
    Multiplayer,
    Creative,
    Action,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogCandidate {
    pub canonical_game_id: CanonicalGameId,
    pub title: String,
    pub status: BacklogStatus,
    pub owned: bool,
    pub priority: i32,
    pub estimated_session_mins: Option<u32>,
    pub estimated_remaining_mins: Option<u32>,
    pub moods: Vec<PlayMood>,
    pub hardware_compatible: Option<bool>,
    pub progress_pct: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayNextQuery {
    pub session: Option<SessionLength>,
    pub mood: Option<PlayMood>,
    pub include_unowned: bool,
    pub require_hardware_compatible: bool,
    pub limit: usize,
}

impl Default for PlayNextQuery {
    fn default() -> Self {
        Self {
            session: None,
            mood: None,
            include_unowned: false,
            require_hardware_compatible: false,
            limit: 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayNextRecommendation {
    pub canonical_game_id: CanonicalGameId,
    pub title: String,
    pub owned: bool,
    pub ownership_notice: Option<String>,
    pub score: u32,
    pub reasons: Vec<String>,
}

fn score_candidate(
    candidate: &BacklogCandidate,
    query: &PlayNextQuery,
) -> Option<PlayNextRecommendation> {
    if !candidate.owned && !query.include_unowned {
        return None;
    }
    if matches!(
        candidate.status,
        BacklogStatus::Completed | BacklogStatus::Abandoned
    ) {
        return None;
    }
    if query.require_hardware_compatible && candidate.hardware_compatible == Some(false) {
        return None;
    }

    let mut score: u32 = 20;
    let mut reasons = Vec::new();

    match candidate.status {
        BacklogStatus::Playing => {
            score += 25;
            reasons.push("Already in progress (Playing)".to_string());
        }
        BacklogStatus::Paused => {
            score += 18;
            reasons.push("Paused playthrough ready to resume".to_string());
        }
        BacklogStatus::Unplayed => {
            score += 15;
            reasons.push("Unplayed title in backlog".to_string());
        }
        BacklogStatus::Replaying => {
            score += 12;
            reasons.push("Marked for replay".to_string());
        }
        BacklogStatus::Wishlist => {
            score += 5;
            reasons.push("Wishlist item (not owned)".to_string());
        }
        BacklogStatus::Completed | BacklogStatus::Abandoned => return None,
    }

    if candidate.priority > 0 {
        let boost = u32::try_from(candidate.priority.min(30)).unwrap_or(0);
        score += boost;
        reasons.push(format!("User priority boost (+{boost})"));
    }

    if let Some(session_len) = query.session {
        if let Some(limit_mins) = session_len.max_minutes() {
            match candidate.estimated_session_mins {
                Some(mins) if mins <= limit_mins => {
                    score += 20;
                    reasons.push(format!("Fits {limit_mins}-minute session (~{mins}m)"));
                }
                Some(_) => return None,
                None => {
                    reasons.push(
                        "Session length not recorded; included without time bonus".to_string(),
                    );
                }
            }
        }
    }

    if let Some(mood) = query.mood {
        if candidate.moods.contains(&mood) {
            score += 20;
            reasons.push(format!("Matches requested mood ({mood:?})"));
        }
    }

    if candidate.hardware_compatible == Some(true) {
        score += 10;
        reasons.push("Verified compatible with active hardware profile".to_string());
    }

    let ownership_notice = if candidate.owned {
        None
    } else {
        Some("Not currently owned in synced libraries (wishlist/non-owned).".to_string())
    };

    Some(PlayNextRecommendation {
        canonical_game_id: candidate.canonical_game_id.clone(),
        title: candidate.title.clone(),
        owned: candidate.owned,
        ownership_notice,
        score,
        reasons,
    })
}

/// Returns explainable `PlayNext` recommendations sorted deterministically by ownership,
/// score descending, and canonical game ID.
#[must_use]
pub fn recommend_playnext(
    candidates: &[BacklogCandidate],
    query: &PlayNextQuery,
) -> Vec<PlayNextRecommendation> {
    let mut recs: Vec<PlayNextRecommendation> = candidates
        .iter()
        .filter_map(|c| score_candidate(c, query))
        .collect();

    recs.sort_by(|a, b| {
        b.owned
            .cmp(&a.owned)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.canonical_game_id.cmp(&b.canonical_game_id))
    });

    let max_items = query.limit.max(1);
    recs.truncate(max_items);
    recs
}

/// Deterministic seeded picker over eligible `PlayNext` recommendations (`SplitMix64`).
#[must_use]
pub fn pick_random_playnext(
    candidates: &[BacklogCandidate],
    query: &PlayNextQuery,
    seed: u64,
) -> Option<PlayNextRecommendation> {
    let mut pool = recommend_playnext(candidates, query);
    if pool.is_empty() {
        return None;
    }
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    let idx = usize::try_from(z % (pool.len() as u64)).unwrap_or(0);
    Some(pool.swap_remove(idx))
}
