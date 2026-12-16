use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

const MENU_OPEN: &str = "tray_open";
const MENU_SCAN: &str = "tray_scan";
const MENU_TOGGLE_PAUSE: &str = "tray_toggle_pause";
const MENU_QUIT: &str = "tray_quit";

pub fn setup_system_tray(app: &AppHandle) {
    let Ok(open_item) =
        MenuItem::with_id(app, MENU_OPEN, "Open SteamFreeVault", true, None::<&str>)
    else {
        return;
    };
    let Ok(scan_item) = MenuItem::with_id(app, MENU_SCAN, "Scan Now", true, None::<&str>) else {
        return;
    };
    let Ok(pause_item) = MenuItem::with_id(
        app,
        MENU_TOGGLE_PAUSE,
        "Pause / Resume Background Scans",
        true,
        None::<&str>,
    ) else {
        return;
    };
    let Ok(quit_item) = MenuItem::with_id(app, MENU_QUIT, "Quit", true, None::<&str>) else {
        return;
    };

    let Ok(menu) = Menu::with_items(app, &[&open_item, &scan_item, &pause_item, &quit_item]) else {
        return;
    };

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("SteamFreeVault - Never miss a free game.");

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let result = builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_OPEN => show_main_window(app),
            MENU_SCAN => trigger_tray_scan(app.clone()),
            MENU_TOGGLE_PAUSE => toggle_scheduler_pause(app),
            MENU_QUIT => {
                let state = app.state::<AppState>();
                let _ = state.cancel_tx.send(true);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app);

    if let Err(err) = result {
        tracing::warn!("system tray unavailable on this desktop session: {err}");
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn toggle_scheduler_pause(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(mut sched) = state.store.load_scheduler_state() {
        sched.is_paused = !sched.is_paused;
        let _ = state.store.save_scheduler_state(&sched);
    }
}

fn trigger_tray_scan(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let Ok(_lock) = sfv_scheduler::ScanLock::try_acquire(&state.paths.scan_lock_path) else {
            return;
        };
        if let (Ok(settings), Ok(registry)) = (state.store.load_settings(), state.build_registry())
        {
            let _ = registry
                .run_scan(&state.store, &settings.region_code, true, None)
                .await;
        }
    });
}
