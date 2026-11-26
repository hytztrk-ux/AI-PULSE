pub mod commands;
pub mod core;
pub mod db;
pub mod discovery;
pub mod notifications;
pub mod providers;
pub mod quota;
pub mod security;
pub mod settings;
pub mod sync;
pub mod tray;
pub mod updater;
pub mod widget;

use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use crate::core::logging::init_logging;
use crate::core::state::AppState;
use crate::db::Database;
use crate::security::credentials::CredentialStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_logging();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            eprintln!("[AI Pulse] setup starting...");
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data directory");
            let db_path = data_dir.join("ai_pulse.db");
            let db = Database::open(&db_path).expect("Failed to initialize SQLite database");
            eprintln!("[AI Pulse] database initialized at {}", db_path.display());

            let credentials = CredentialStore::new();
            let state = AppState::new(db, credentials, data_dir);

            let initial_settings = state.settings.blocking_lock().clone();
            app.manage(state);

            tray::setup_tray(app.handle(), initial_settings.language)?;
            eprintln!("[AI Pulse] tray initialized");

            widget::apply_widget_settings(app.handle(), &initial_settings.widget)?;
            eprintln!("[AI Pulse] widget settings applied (visible={})", initial_settings.widget.visible);

            // Register global shortcuts resiliently (non-fatal if another app claims one)
            register_shortcuts(app.handle(), &initial_settings);
            sync::start_background_scheduler(app.handle().clone());

            if let Some(main_win) = app.get_webview_window("main") {
                let _ = main_win.unminimize();
                let _ = main_win.show();
                let _ = main_win.set_focus();
                #[cfg(target_os = "windows")]
                if let Ok(hwnd) = main_win.hwnd() {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        SetForegroundWindow, ShowWindow, SW_SHOWNORMAL,
                    };
                    unsafe {
                        let handle = hwnd.0 as _;
                        ShowWindow(handle, SW_SHOWNORMAL);
                        SetForegroundWindow(handle);
                    }
                    eprintln!("[AI Pulse] main window shown via Win32 SW_SHOWNORMAL (hwnd={:?})", hwnd.0);
                }
            } else {
                eprintln!("[AI Pulse] WARNING: main window handle not found in setup");
            }

            eprintln!("[AI Pulse] setup finished");
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let app = window.app_handle().clone();
                    let state = app.state::<AppState>();
                    let settings = state.settings.blocking_lock().clone();
                    if settings.minimize_to_tray {
                        api.prevent_close();
                        if settings.release_memory_on_close {
                            // Destroy main WebView2 instance to keep idle RAM well below 100 MB
                            let _ = window.destroy();
                        } else {
                            let _ = window.hide();
                        }
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_state,
            commands::list_providers,
            commands::list_accounts,
            commands::create_account,
            commands::update_account,
            commands::delete_account,
            commands::reorder_accounts,
            commands::list_groups,
            commands::create_group,
            commands::delete_group,
            commands::upsert_subscription,
            commands::upsert_quota_bucket,
            commands::delete_quota_bucket,
            commands::list_usage_snapshots,
            commands::list_api_spend,
            commands::record_api_spend,
            commands::list_notification_rules,
            commands::update_notification_rule,
            commands::list_notification_history,
            commands::get_settings,
            commands::update_settings,
            commands::export_settings_json,
            commands::import_settings_json,
            commands::widget_save_position,
            commands::widget_snap,
            commands::widget_open_context_menu,
            commands::open_dashboard_route,
            commands::get_process_memory_mb,
            commands::sync_all_accounts,
            commands::sync_account,
            commands::list_sync_states,
            commands::mark_notifications_read,
            commands::get_claude_code_statusline_helper,
            commands::check_for_updates,
            commands::scan_local_environment,
            commands::list_quick_presets,
            commands::connect_discovered_items,
            commands::quick_connect_preset,
            commands::install_claude_code_hook_cmd,
            commands::open_provider_portal,
            commands::launch_oauth2_authorize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Pulse");
}

fn register_shortcuts(app: &tauri::AppHandle, settings: &settings::AppSettings) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

    let gs = app.global_shortcut();
    let toggle_widget_str = settings.toggle_widget_shortcut.clone();
    let toggle_ghost_str = settings.toggle_click_through_shortcut.clone();

    let _ = gs.on_shortcut(toggle_widget_str.as_str(), |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            tray::handle_menu_event(app, "tray_toggle_widget");
        }
    });

    let _ = gs.on_shortcut(toggle_ghost_str.as_str(), |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_clone.state::<AppState>();
                let updated = {
                    let mut guard = state.settings.lock().await;
                    guard.widget.click_through = !guard.widget.click_through;
                    guard.clone()
                };
                let _ = state.db.save_settings(&updated);
                let _ = widget::apply_widget_settings(&app_clone, &updated.widget);
                let _ = app_clone.emit("aipulse://state-changed", "settings");
            });
        }
    });
}
