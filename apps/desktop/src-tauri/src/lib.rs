use std::sync::Arc;

use sfv_scheduler::{NotificationDispatcher, NotificationSink, SchedulerConfig, SchedulerRunner};
use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_notification::NotificationExt;

mod aurora_commands;
mod commands;
mod state;
mod tray;
mod updater;

use state::AppState;

fn spawn_background_scheduler(app: &tauri::AppHandle, state: &AppState) {
    let Ok(registry) = state.build_registry() else {
        return;
    };
    let settings = state.store.load_settings().unwrap_or_default();
    let app_handle = app.clone();
    let sink: NotificationSink = Arc::new(move |note| {
        if let Err(err) = app_handle
            .notification()
            .builder()
            .title(&note.title)
            .body(&note.body)
            .show()
        {
            tracing::warn!("native desktop notification failed: {err}");
        }
    });

    let runner = SchedulerRunner::new(
        state.store.clone(),
        Arc::new(registry),
        state.paths.scan_lock_path.clone(),
        NotificationDispatcher::with_sink(sink),
        SchedulerConfig {
            interval_minutes: settings.scan_interval_minutes,
            ..SchedulerConfig::default()
        },
    );
    let cancel_rx = state.cancel_tx.subscribe();
    tauri::async_runtime::spawn(async move {
        if let Err(err) = runner.run(cancel_rx).await {
            tracing::warn!("background scheduler exited with error: {err}");
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let Ok(app_state) = AppState::initialize() else {
        return;
    };

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(app_state)
        .setup(|app| {
            let handle = app.handle();
            tray::setup_system_tray(handle);
            let state = app.state::<AppState>();
            spawn_background_scheduler(handle, &state);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let keep_running = state
                    .store
                    .load_settings()
                    .map_or(true, |s| s.background_mode_enabled);
                if keep_running {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    let _ = state.cancel_tx.send(true);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard_summary,
            commands::list_offers,
            commands::run_manual_scan,
            commands::get_claim_queue,
            commands::enqueue_claims,
            commands::pause_claim_queue,
            commands::resume_claim_queue,
            commands::advance_assisted_claim,
            commands::verify_assisted_claim,
            commands::list_library,
            commands::list_history,
            commands::get_statistics,
            commands::list_providers,
            commands::toggle_provider,
            commands::test_provider,
            commands::save_provider_api_key,
            commands::get_auth_capabilities,
            commands::start_steam_openid_login,
            commands::sync_steam_library,
            commands::disconnect_steam,
            commands::purge_all_auth_data,
            commands::get_settings,
            commands::update_settings,
            commands::export_data,
            commands::create_backup,
            commands::restore_backup,
            commands::check_db_integrity,
            commands::open_verified_url,
            commands::check_for_updates,
            commands::reset_application,
            commands::complete_onboarding,
            aurora_commands::get_aurora_snapshot,
            aurora_commands::clear_media_cache,
            aurora_commands::switch_vault_profile,
            aurora_commands::upsert_store_account,
            aurora_commands::remove_store_account,
            aurora_commands::import_manual_library_json,
            aurora_commands::apply_vault_doctor_fix,
            aurora_commands::save_journal_entry,
            aurora_commands::run_claim_sentinel_dry_run,
            aurora_commands::recheck_store_provider,
            aurora_commands::update_notification_state,
            aurora_commands::save_aurora_preferences,
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        tracing::error!("tauri desktop application error: {err}");
    }
}
