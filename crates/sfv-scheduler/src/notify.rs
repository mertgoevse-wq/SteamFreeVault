use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use sfv_core::{AppSettings, NotificationCategory, Offer, OfferCategory, OfferStatus};
use sfv_storage::VaultStore;

use crate::SchedulerError;

pub const ALL_NOTIFICATION_CATEGORIES: [NotificationCategory; 11] = [
    NotificationCategory::NewFreeGames,
    NotificationCategory::NewFreeDlcs,
    NotificationCategory::NewFreeToKeep,
    NotificationCategory::ExpiringSoon,
    NotificationCategory::ClaimSucceeded,
    NotificationCategory::ClaimFailed,
    NotificationCategory::SessionExpired,
    NotificationCategory::BaseGameMissing,
    NotificationCategory::ManualActionRequired,
    NotificationCategory::ProviderOutage,
    NotificationCategory::AppUpdateAvailable,
];

const BATCH_SUMMARY_THRESHOLD: usize = 3;
const URGENT_EXPIRY_HOURS: i64 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotificationPriority {
    Urgent,
    Normal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispatchedNotification {
    pub dedup_key: String,
    pub category: NotificationCategory,
    pub priority: NotificationPriority,
    pub title: String,
    pub body: String,
    pub offer_ids: Vec<String>,
    pub is_summary: bool,
}

pub type NotificationSink = Arc<dyn Fn(&DispatchedNotification) + Send + Sync>;

#[derive(Clone, Default)]
pub struct NotificationDispatcher {
    sink: Option<NotificationSink>,
}

impl std::fmt::Debug for NotificationDispatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationDispatcher")
            .field("has_sink", &self.sink.is_some())
            .finish_non_exhaustive()
    }
}

pub fn parse_hh_mm(raw: &str) -> Result<NaiveTime, SchedulerError> {
    NaiveTime::parse_from_str(raw.trim(), "%H:%M").map_err(|_| SchedulerError::InvalidQuietHours {
        start: raw.to_string(),
        end: String::new(),
    })
}

pub fn is_in_quiet_hours(
    settings: &AppSettings,
    local_time: NaiveTime,
) -> Result<bool, SchedulerError> {
    if !settings.quiet_hours_enabled {
        return Ok(false);
    }
    let start =
        NaiveTime::parse_from_str(settings.quiet_hours_start.trim(), "%H:%M").map_err(|_| {
            SchedulerError::InvalidQuietHours {
                start: settings.quiet_hours_start.clone(),
                end: settings.quiet_hours_end.clone(),
            }
        })?;
    let end =
        NaiveTime::parse_from_str(settings.quiet_hours_end.trim(), "%H:%M").map_err(|_| {
            SchedulerError::InvalidQuietHours {
                start: settings.quiet_hours_start.clone(),
                end: settings.quiet_hours_end.clone(),
            }
        })?;

    if start == end {
        return Ok(false);
    }
    if start < end {
        Ok(local_time >= start && local_time < end)
    } else {
        Ok(local_time >= start || local_time < end)
    }
}

struct CandidateOffer<'a> {
    offer: &'a Offer,
    category: NotificationCategory,
    priority: NotificationPriority,
    dedup_key: String,
}

#[derive(Debug, Clone, Copy)]
pub struct NotificationEvent<'a> {
    pub dedup_key: &'a str,
    pub category: NotificationCategory,
    pub title: &'a str,
    pub body: &'a str,
}

impl NotificationDispatcher {
    #[must_use]
    pub fn with_sink(sink: NotificationSink) -> Self {
        Self { sink: Some(sink) }
    }

    pub fn dispatch_offers(
        &self,
        store: &VaultStore,
        settings: &AppSettings,
        offers: &[Offer],
        now: DateTime<Utc>,
        local_time: NaiveTime,
    ) -> Result<Vec<DispatchedNotification>, SchedulerError> {
        let quiet_active = is_in_quiet_hours(settings, local_time)?;
        let mut urgent = Vec::new();
        let mut normal = Vec::new();

        for offer in offers {
            if !matches!(offer.status, OfferStatus::New | OfferStatus::Available) {
                continue;
            }
            if offer.category.is_excluded_by_default()
                && !settings.enabled_categories.contains(&offer.category)
            {
                continue;
            }
            let Some(candidate) = classify_notification(offer, settings, now) else {
                continue;
            };
            if store.has_notification_been_sent(&candidate.dedup_key)? {
                continue;
            }
            if quiet_active && candidate.priority != NotificationPriority::Urgent {
                continue;
            }
            if candidate.priority == NotificationPriority::Urgent {
                urgent.push(candidate);
            } else {
                normal.push(candidate);
            }
        }

        let mut dispatched = Vec::new();
        self.flush_bucket(
            store,
            &urgent,
            settings.notification_batching,
            NotificationPriority::Urgent,
            &mut dispatched,
        )?;
        self.flush_bucket(
            store,
            &normal,
            settings.notification_batching,
            NotificationPriority::Normal,
            &mut dispatched,
        )?;

        Ok(dispatched)
    }

    pub fn dispatch_event(
        &self,
        store: &VaultStore,
        settings: &AppSettings,
        event: NotificationEvent<'_>,
        local_time: NaiveTime,
    ) -> Result<Option<DispatchedNotification>, SchedulerError> {
        if !settings.enabled_notifications.contains(&event.category) {
            return Ok(None);
        }
        if store.has_notification_been_sent(event.dedup_key)? {
            return Ok(None);
        }

        let priority = if matches!(event.category, NotificationCategory::ExpiringSoon) {
            NotificationPriority::Urgent
        } else {
            NotificationPriority::Normal
        };

        if is_in_quiet_hours(settings, local_time)? && priority != NotificationPriority::Urgent {
            return Ok(None);
        }

        let item = DispatchedNotification {
            dedup_key: event.dedup_key.to_string(),
            category: event.category,
            priority,
            title: event.title.to_string(),
            body: event.body.to_string(),
            offer_ids: Vec::new(),
            is_summary: false,
        };
        store.record_notification_sent(&item.dedup_key, event.category)?;
        self.emit(&item);
        Ok(Some(item))
    }

    fn flush_bucket(
        &self,
        store: &VaultStore,
        items: &[CandidateOffer<'_>],
        batching_enabled: bool,
        priority: NotificationPriority,
        out: &mut Vec<DispatchedNotification>,
    ) -> Result<(), SchedulerError> {
        if items.is_empty() {
            return Ok(());
        }

        if batching_enabled && items.len() >= BATCH_SUMMARY_THRESHOLD {
            let lead_category = items[0].category;
            let titles: Vec<&str> = items
                .iter()
                .take(3)
                .map(|c| c.offer.title.as_str())
                .collect();
            let offer_ids: Vec<String> = items.iter().map(|c| c.offer.id.clone()).collect();
            let summary_key = format!(
                "batch:{}:{}",
                category_slug(lead_category),
                offer_ids.join(",")
            );
            let notification = DispatchedNotification {
                dedup_key: summary_key,
                category: lead_category,
                priority,
                title: format!("{} free Steam offers available", items.len()),
                body: titles.join(", "),
                offer_ids,
                is_summary: true,
            };
            for c in items {
                store.record_notification_sent(&c.dedup_key, c.category)?;
            }
            self.emit(&notification);
            out.push(notification);
            return Ok(());
        }

        for c in items {
            let prefix = if priority == NotificationPriority::Urgent {
                "Expiring soon"
            } else {
                "Free on Steam"
            };
            let notification = DispatchedNotification {
                dedup_key: c.dedup_key.clone(),
                category: c.category,
                priority,
                title: format!("{prefix}: {}", c.offer.title),
                body: c.offer.store_url.clone(),
                offer_ids: vec![c.offer.id.clone()],
                is_summary: false,
            };
            store.record_notification_sent(&c.dedup_key, c.category)?;
            self.emit(&notification);
            out.push(notification);
        }
        Ok(())
    }

    fn emit(&self, notification: &DispatchedNotification) {
        if let Some(sink) = &self.sink {
            sink(notification);
        }
    }
}

fn classify_notification<'a>(
    offer: &'a Offer,
    settings: &AppSettings,
    now: DateTime<Utc>,
) -> Option<CandidateOffer<'a>> {
    let is_urgent = offer.expires_at.is_some_and(|exp| {
        let remaining = exp.signed_duration_since(now);
        remaining > Duration::zero() && remaining < Duration::hours(URGENT_EXPIRY_HOURS)
    });

    if is_urgent
        && settings
            .enabled_notifications
            .contains(&NotificationCategory::ExpiringSoon)
    {
        return Some(CandidateOffer {
            offer,
            category: NotificationCategory::ExpiringSoon,
            priority: NotificationPriority::Urgent,
            dedup_key: format!("offer:{}:expiring_soon", offer.id),
        });
    }

    let category = match offer.category {
        OfferCategory::FreeToKeep => NotificationCategory::NewFreeToKeep,
        OfferCategory::FreeDlc | OfferCategory::FreeExpansion => NotificationCategory::NewFreeDlcs,
        _ => NotificationCategory::NewFreeGames,
    };

    if !settings.enabled_notifications.contains(&category) {
        return None;
    }

    Some(CandidateOffer {
        offer,
        category,
        priority: if is_urgent {
            NotificationPriority::Urgent
        } else {
            NotificationPriority::Normal
        },
        dedup_key: format!("offer:{}:{}", offer.id, category_slug(category)),
    })
}

const fn category_slug(category: NotificationCategory) -> &'static str {
    match category {
        NotificationCategory::NewFreeGames => "new_free_games",
        NotificationCategory::NewFreeDlcs => "new_free_dlcs",
        NotificationCategory::NewFreeToKeep => "new_free_to_keep",
        NotificationCategory::ExpiringSoon => "expiring_soon",
        NotificationCategory::ClaimSucceeded => "claim_succeeded",
        NotificationCategory::ClaimFailed => "claim_failed",
        NotificationCategory::SessionExpired => "session_expired",
        NotificationCategory::BaseGameMissing => "base_game_missing",
        NotificationCategory::ManualActionRequired => "manual_action_required",
        NotificationCategory::ProviderOutage => "provider_outage",
        NotificationCategory::AppUpdateAvailable => "app_update_available",
    }
}
