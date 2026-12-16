use crate::domain::{Offer, OfferCategory, VerificationStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassificationInput<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub instructions: &'a str,
    pub content_type: &'a str,
    pub provider_type_hint: &'a str,
    pub is_permanently_free_base: bool,
    pub original_price_cents: Option<u64>,
    pub current_price_cents: Option<u64>,
    pub discount_percent: Option<u8>,
    pub is_steam_direct_url: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassificationOutcome {
    pub category: OfferCategory,
    pub verification: VerificationStatus,
}

/// Classifies an offer from storefront metadata and provider signals.
/// Ambiguous licenses never pass as verified `FreeToKeep`.
#[must_use]
pub fn classify_offer(input: &ClassificationInput<'_>) -> ClassificationOutcome {
    let combined = format!(
        "{} {} {} {} {}",
        input.title,
        input.description,
        input.instructions,
        input.content_type,
        input.provider_type_hint
    )
    .to_ascii_lowercase();

    if let Some(excluded) = classify_excluded(&combined, input.content_type) {
        return excluded;
    }

    if let Some(current) = input.current_price_cents {
        if current > 0 {
            let fallback_cat = if input.content_type.eq_ignore_ascii_case("dlc") {
                OfferCategory::FreeDlc
            } else {
                OfferCategory::FreeToKeep
            };
            return ClassificationOutcome {
                category: fallback_cat,
                verification: VerificationStatus::PriceMismatch,
            };
        }
    }

    classify_claim_candidate(&combined, input)
}

fn classify_excluded(combined: &str, content_type: &str) -> Option<ClassificationOutcome> {
    if combined.contains("free weekend") || combined.contains("gratis-wochenende") {
        return Some(ClassificationOutcome {
            category: OfferCategory::FreeWeekend,
            verification: VerificationStatus::Verified,
        });
    }
    if combined.contains("playtest") || content_type.eq_ignore_ascii_case("playtest") {
        return Some(ClassificationOutcome {
            category: OfferCategory::Playtest,
            verification: VerificationStatus::Verified,
        });
    }
    if content_type.eq_ignore_ascii_case("demo") || contains_word(combined, "demo") {
        return Some(ClassificationOutcome {
            category: OfferCategory::Demo,
            verification: VerificationStatus::Verified,
        });
    }
    if combined.contains("for a limited time only, play")
        || combined.contains("temporary license")
        || combined.contains("trial access")
    {
        return Some(ClassificationOutcome {
            category: OfferCategory::TemporaryLicense,
            verification: VerificationStatus::Verified,
        });
    }
    None
}

fn classify_claim_candidate(
    combined: &str,
    input: &ClassificationInput<'_>,
) -> ClassificationOutcome {
    if !input.is_steam_direct_url
        && (combined.contains("key")
            || combined.contains("gleam")
            || combined.contains("alienware")
            || combined.contains("fanatical")
            || combined.contains("humble"))
    {
        return ClassificationOutcome {
            category: OfferCategory::ExternalKeyGiveaway,
            verification: VerificationStatus::Unverified,
        };
    }

    if input.content_type.eq_ignore_ascii_case("music")
        || input.content_type.eq_ignore_ascii_case("soundtrack")
        || contains_word(combined, "soundtrack")
        || contains_word(combined, "ost")
    {
        return ClassificationOutcome {
            category: OfferCategory::FreeSoundtrack,
            verification: price_verification(input),
        };
    }

    if input.content_type.eq_ignore_ascii_case("bundle") || contains_word(combined, "bundle") {
        return ClassificationOutcome {
            category: OfferCategory::FreeBundle,
            verification: price_verification(input),
        };
    }

    if contains_word(combined, "expansion") {
        return ClassificationOutcome {
            category: OfferCategory::FreeExpansion,
            verification: price_verification(input),
        };
    }

    if combined.contains("in-game")
        || combined.contains("in game")
        || input.provider_type_hint.eq_ignore_ascii_case("loot")
    {
        let category =
            if input.content_type.eq_ignore_ascii_case("dlc") || contains_word(combined, "dlc") {
                OfferCategory::FreeDlc
            } else {
                OfferCategory::FreeInGameContent
            };
        return ClassificationOutcome {
            category,
            verification: price_verification(input),
        };
    }

    if input.content_type.eq_ignore_ascii_case("dlc")
        || input.provider_type_hint.eq_ignore_ascii_case("dlc")
        || contains_word(combined, "dlc")
    {
        return ClassificationOutcome {
            category: OfferCategory::FreeDlc,
            verification: price_verification(input),
        };
    }

    if input.is_permanently_free_base && input.original_price_cents.unwrap_or(0) == 0 {
        return ClassificationOutcome {
            category: OfferCategory::FreeToPlay,
            verification: VerificationStatus::Verified,
        };
    }

    if input.current_price_cents == Some(0)
        && (input.discount_percent == Some(100) || input.original_price_cents.unwrap_or(0) > 0)
    {
        return ClassificationOutcome {
            category: OfferCategory::FreeToKeep,
            verification: VerificationStatus::Verified,
        };
    }

    ClassificationOutcome {
        category: OfferCategory::FreeToKeep,
        verification: VerificationStatus::AmbiguousLicense,
    }
}

fn price_verification(input: &ClassificationInput<'_>) -> VerificationStatus {
    match input.current_price_cents {
        Some(0) => VerificationStatus::Verified,
        Some(_) => VerificationStatus::PriceMismatch,
        None => VerificationStatus::Unverified,
    }
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    haystack
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word == needle)
}

pub fn sort_offers_by_priority(offers: &mut [Offer]) {
    offers.sort_by(|a, b| {
        a.category
            .priority_rank()
            .cmp(&b.category.priority_rank())
            .then_with(|| a.expires_at.cmp(&b.expires_at))
            .then_with(|| a.title.cmp(&b.title))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_free_weekend_and_excludes_from_permanent_claims() {
        let out = classify_offer(&ClassificationInput {
            title: "Example Shooter Free Weekend",
            description: "Play free this weekend only on Steam.",
            instructions: "",
            content_type: "game",
            provider_type_hint: "game",
            is_permanently_free_base: false,
            original_price_cents: Some(2999),
            current_price_cents: Some(0),
            discount_percent: Some(100),
            is_steam_direct_url: true,
        });
        assert_eq!(out.category, OfferCategory::FreeWeekend);
        assert!(out.category.is_excluded_by_default());
    }

    #[test]
    fn classifies_free_to_keep_at_highest_priority() {
        let out = classify_offer(&ClassificationInput {
            title: "Archival Strategy",
            description: "100% off for 48 hours, keep forever.",
            instructions: "",
            content_type: "game",
            provider_type_hint: "game",
            is_permanently_free_base: false,
            original_price_cents: Some(1999),
            current_price_cents: Some(0),
            discount_percent: Some(100),
            is_steam_direct_url: true,
        });
        assert_eq!(out.category, OfferCategory::FreeToKeep);
        assert_eq!(out.verification, VerificationStatus::Verified);
        assert_eq!(out.category.priority_rank(), 1);
    }

    #[test]
    fn rejects_one_cent_price_as_price_mismatch() {
        let out = classify_offer(&ClassificationInput {
            title: "Almost Free Game",
            description: "Discounted game",
            instructions: "",
            content_type: "game",
            provider_type_hint: "game",
            is_permanently_free_base: false,
            original_price_cents: Some(999),
            current_price_cents: Some(1),
            discount_percent: Some(99),
            is_steam_direct_url: true,
        });
        assert_eq!(out.verification, VerificationStatus::PriceMismatch);
    }

    #[test]
    fn classifies_free_to_play_separately_from_free_to_keep() {
        let out = classify_offer(&ClassificationInput {
            title: "Arena Tactical",
            description: "Free to play online arena.",
            instructions: "",
            content_type: "game",
            provider_type_hint: "game",
            is_permanently_free_base: true,
            original_price_cents: Some(0),
            current_price_cents: Some(0),
            discount_percent: Some(0),
            is_steam_direct_url: true,
        });
        assert_eq!(out.category, OfferCategory::FreeToPlay);
        assert_eq!(out.verification, VerificationStatus::Verified);
    }

    #[test]
    fn marks_unknown_price_as_ambiguous_license() {
        let out = classify_offer(&ClassificationInput {
            title: "Unverified Promotion",
            description: "Unknown storefront metadata.",
            instructions: "",
            content_type: "game",
            provider_type_hint: "game",
            is_permanently_free_base: false,
            original_price_cents: None,
            current_price_cents: None,
            discount_percent: None,
            is_steam_direct_url: true,
        });
        assert_eq!(out.verification, VerificationStatus::AmbiguousLicense);
    }
}
