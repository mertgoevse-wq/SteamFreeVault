use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use chrono::{Duration, NaiveTime, Utc};
use sfv_core::{
    AppSettings, NotificationCategory, Offer, OfferCategory, OfferStatus, OwnershipStatus,
    RegionalAvailability, VerificationStatus,
};
use sfv_providers::{GamerPowerProvider, ProviderRegistry};
use sfv_scheduler::{
    compute_error_backoff, is_in_quiet_hours, should_run_missed_interval,
    validate_interval_minutes, NotificationDispatcher, NotificationEvent, NotificationPriority,
    ScanLock, SchedulerConfig, SchedulerError, SchedulerRunner, ALL_NOTIFICATION_CATEGORIES,
    SUPPORTED_INTERVAL_MINUTES,
};
use sfv_storage::VaultStore;
use tokio::sync::watch;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn make_offer(id: &str, app_id: u32, cat: OfferCategory, expires_in_hours: i64) -> Offer {
    let now = Utc::now();
    Offer {
        id: id.to_string(),
        steam_app_id: Some(app_id),
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("Offer {id}"),
        description: "Free game promotion".to_string(),
        publisher: None,
        developer: None,
        content_type: "game".to_string(),
        category: cat,
        original_price_cents: Some(1499),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(expires_in_hours)),
        store_url: format!("https://store.steampowered.com/app/{app_id}/"),
        image_url: None,
        source_provider: "gamerpower".to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::NotOwned,
        required_base_app_id: None,
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    }
}

#[test]
fn scan_lock_prevents_concurrent_acquisition_until_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let lock_path = tmp.path().join("scan.lock");

    let first = ScanLock::try_acquire(&lock_path).unwrap();
    let second = ScanLock::try_acquire(&lock_path);
    assert!(matches!(second, Err(SchedulerError::LockHeld(_))));

    drop(first);

    let reacquired = ScanLock::try_acquire(&lock_path);
    assert!(reacquired.is_ok());
}

#[test]
fn quiet_hours_supports_cross_midnight_and_same_day_windows() {
    let cross_midnight = AppSettings {
        quiet_hours_enabled: true,
        quiet_hours_start: "23:00".to_string(),
        quiet_hours_end: "08:00".to_string(),
        ..Default::default()
    };
    assert!(
        is_in_quiet_hours(&cross_midnight, NaiveTime::from_hms_opt(23, 30, 0).unwrap()).unwrap()
    );
    assert!(
        is_in_quiet_hours(&cross_midnight, NaiveTime::from_hms_opt(3, 15, 0).unwrap()).unwrap()
    );
    assert!(
        !is_in_quiet_hours(&cross_midnight, NaiveTime::from_hms_opt(8, 0, 0).unwrap()).unwrap()
    );
    assert!(
        !is_in_quiet_hours(&cross_midnight, NaiveTime::from_hms_opt(15, 0, 0).unwrap()).unwrap()
    );

    let same_day = AppSettings {
        quiet_hours_enabled: true,
        quiet_hours_start: "09:00".to_string(),
        quiet_hours_end: "17:00".to_string(),
        ..Default::default()
    };
    assert!(is_in_quiet_hours(&same_day, NaiveTime::from_hms_opt(12, 0, 0).unwrap()).unwrap());
    assert!(!is_in_quiet_hours(&same_day, NaiveTime::from_hms_opt(20, 0, 0).unwrap()).unwrap());
}

#[test]
fn notification_dispatcher_filters_categories_batches_prioritizes_urgent_and_dedups() {
    assert_eq!(ALL_NOTIFICATION_CATEGORIES.len(), 11);
    let store = VaultStore::open_in_memory().unwrap();
    let dispatcher = NotificationDispatcher::default();
    let now = Utc::now();
    let daytime = NaiveTime::from_hms_opt(14, 0, 0).unwrap();

    // Batch >= 3 normal offers into 1 summary notification, and dedup on repeat.
    let offers_batch = vec![
        make_offer("o-1", 101, OfferCategory::FreeToKeep, 48),
        make_offer("o-2", 102, OfferCategory::FreeToKeep, 48),
        make_offer("o-3", 103, OfferCategory::FreeToKeep, 48),
    ];
    let settings = AppSettings::default();
    let first_dispatch = dispatcher
        .dispatch_offers(&store, &settings, &offers_batch, now, daytime)
        .unwrap();
    assert_eq!(first_dispatch.len(), 1);
    assert!(first_dispatch[0].is_summary);
    assert_eq!(first_dispatch[0].offer_ids.len(), 3);

    let repeat_dispatch = dispatcher
        .dispatch_offers(&store, &settings, &offers_batch, now, daytime)
        .unwrap();
    assert_eq!(repeat_dispatch.len(), 0);

    // Urgent expiry (<6h) prioritizes ahead of normal and bypasses quiet hours.
    let quiet_settings = AppSettings {
        quiet_hours_enabled: true,
        quiet_hours_start: "23:00".to_string(),
        quiet_hours_end: "08:00".to_string(),
        notification_batching: false,
        ..Default::default()
    };
    let midnight = NaiveTime::from_hms_opt(1, 0, 0).unwrap();
    let mixed = vec![
        make_offer("normal-night", 201, OfferCategory::FreeToKeep, 48),
        make_offer("urgent-night", 202, OfferCategory::FreeToKeep, 2),
    ];
    let night_dispatch = dispatcher
        .dispatch_offers(&store, &quiet_settings, &mixed, now, midnight)
        .unwrap();
    assert_eq!(night_dispatch.len(), 1);
    assert_eq!(
        night_dispatch[0].offer_ids,
        vec!["urgent-night".to_string()]
    );
    assert_eq!(night_dispatch[0].priority, NotificationPriority::Urgent);

    // Category filter toggle disables notification cleanly for all 11 categories.
    for cat in ALL_NOTIFICATION_CATEGORIES {
        let mut filtered_settings = AppSettings::default();
        filtered_settings
            .enabled_notifications
            .retain(|c| *c != cat);
        let dedup_key = format!("evt-{cat:?}");
        let res = dispatcher
            .dispatch_event(
                &store,
                &filtered_settings,
                NotificationEvent {
                    dedup_key: &dedup_key,
                    category: cat,
                    title: "Title",
                    body: "Body",
                },
                daytime,
            )
            .unwrap();
        assert!(res.is_none(), "disabled category {cat:?} must not dispatch");
    }

    let enabled_evt = dispatcher
        .dispatch_event(
            &store,
            &settings,
            NotificationEvent {
                dedup_key: "evt-enabled-1",
                category: NotificationCategory::ClaimSucceeded,
                title: "Claimed",
                body: "Verified",
            },
            daytime,
        )
        .unwrap();
    assert!(enabled_evt.is_some());
    assert!(dispatcher
        .dispatch_event(
            &store,
            &settings,
            NotificationEvent {
                dedup_key: "evt-enabled-1",
                category: NotificationCategory::ClaimSucceeded,
                title: "Claimed",
                body: "Verified",
            },
            daytime,
        )
        .unwrap()
        .is_none());
}

#[test]
fn interval_validation_standby_catchup_and_exponential_backoff() {
    for valid in SUPPORTED_INTERVAL_MINUTES {
        assert_eq!(validate_interval_minutes(valid).unwrap(), valid);
    }
    assert!(matches!(
        validate_interval_minutes(45),
        Err(SchedulerError::InvalidInterval(45))
    ));

    let now = Utc::now();
    assert!(should_run_missed_interval(None, now, 120));
    assert!(should_run_missed_interval(
        Some(now - Duration::minutes(120)),
        now,
        120
    ));
    assert!(!should_run_missed_interval(
        Some(now - Duration::minutes(119)),
        now,
        120
    ));
    assert!(!should_run_missed_interval(
        Some(now + Duration::minutes(5)),
        now,
        120
    ));

    assert_eq!(compute_error_backoff(0, 30, 1800).as_secs(), 0);
    assert_eq!(compute_error_backoff(1, 30, 1800).as_secs(), 30);
    assert_eq!(compute_error_backoff(2, 30, 1800).as_secs(), 60);
    assert_eq!(compute_error_backoff(3, 30, 1800).as_secs(), 120);
    assert_eq!(compute_error_backoff(10, 30, 1800).as_secs(), 1800);
}

#[tokio::test]
async fn runner_catches_up_missed_interval_and_cancels_cleanly() {
    let server = MockServer::start().await;
    let fixture = include_str!("../../../tests/fixtures/gamerpower_steam.json");
    Mock::given(method("GET"))
        .and(path("/giveaways"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture))
        .mount(&server)
        .await;

    let tmp = tempfile::tempdir().unwrap();
    let store = VaultStore::open(&tmp.path().join("vault.db")).unwrap();
    let lock_path = tmp.path().join("scan.lock");

    let gp = Arc::new(GamerPowerProvider::new(Some(server.uri())).unwrap());
    let registry = Arc::new(ProviderRegistry::new(vec![gp], None));

    let sent_count = Arc::new(AtomicUsize::new(0));
    let sent_clone = sent_count.clone();
    let dispatcher = NotificationDispatcher::with_sink(Arc::new(move |_| {
        sent_clone.fetch_add(1, Ordering::SeqCst);
    }));

    let config = SchedulerConfig {
        interval_minutes: 15,
        max_jitter_secs: 0,
        error_backoff_base_secs: 1,
        error_backoff_max_secs: 8,
        standby_poll_secs: 1,
        verify_with_steam_store: false,
        notify_on_scan: true,
    };

    let runner = SchedulerRunner::new(store.clone(), registry, lock_path, dispatcher, config);
    let (cancel_tx, cancel_rx) = watch::channel(false);

    let handle = tokio::spawn(async move { runner.run(cancel_rx).await });

    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let state = store.load_scheduler_state().unwrap();
            if state.last_scan_at.is_some() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
    })
    .await
    .unwrap();

    cancel_tx.send(true).unwrap();
    handle.await.unwrap().unwrap();
    assert!(sent_count.load(Ordering::SeqCst) >= 1);
}
