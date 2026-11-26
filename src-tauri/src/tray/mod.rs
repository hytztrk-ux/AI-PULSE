use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::core::error::{AppError, AppResult};
use crate::core::state::AppState;
use crate::settings::{Language, SnapCorner, WidgetViewMode};
use crate::widget;

const TRAY_ID: &str = "ai-pulse-tray";

pub fn build_tray_menu(app: &AppHandle, lang: Language) -> AppResult<Menu<tauri::Wry>> {
    let is_tr = lang == Language::Tr;

    let open_dash = MenuItemBuilder::with_id(
        "tray_open_dashboard",
        if is_tr { "Kontrol panelini aç" } else { "Open dashboard" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let toggle_widget = MenuItemBuilder::with_id(
        "tray_toggle_widget",
        if is_tr {
            "Masaüstü widget'ını göster/gizle"
        } else {
            "Show/hide desktop widget"
        },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let sync_all = MenuItemBuilder::with_id(
        "tray_sync_all",
        if is_tr {
            "Tüm hesapları senkronize et"
        } else {
            "Sync all accounts"
        },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let add_account = MenuItemBuilder::with_id(
        "tray_add_account",
        if is_tr { "Hesap ekle" } else { "Add account" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let open_settings = MenuItemBuilder::with_id(
        "tray_open_settings",
        if is_tr { "Ayarlar" } else { "Settings" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let quit = MenuItemBuilder::with_id(
        "tray_quit",
        if is_tr { "Uygulamadan çık" } else { "Quit AI Pulse" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    MenuBuilder::new(app)
        .item(&open_dash)
        .item(&toggle_widget)
        .separator()
        .item(&sync_all)
        .item(&add_account)
        .separator()
        .item(&open_settings)
        .item(&quit)
        .build()
        .map_err(|e| AppError::Window(e.to_string()))
}

pub fn setup_tray(app: &AppHandle, lang: Language) -> AppResult<()> {
    let menu = build_tray_menu(app, lang)?;
    let icon_bytes = include_bytes!("../../icons/tray.png");
    let icon = Image::from_bytes(icon_bytes).map_err(|e| AppError::Window(e.to_string()))?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("AI Pulse")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let _ = open_or_recreate_main_window(app, None);
            }
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            handle_menu_event(app, id);
        })
        .build(app)
        .map_err(|e| AppError::Window(e.to_string()))?;

    Ok(())
}

pub fn refresh_tray_language(app: &AppHandle, lang: Language) -> AppResult<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let menu = build_tray_menu(app, lang)?;
        tray.set_menu(Some(menu))
            .map_err(|e| AppError::Window(e.to_string()))?;
    }
    Ok(())
}

pub fn open_or_recreate_main_window(app: &AppHandle, route: Option<&str>) -> AppResult<()> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        win.show().map_err(|e| AppError::Window(e.to_string()))?;
        win.set_focus().map_err(|e| AppError::Window(e.to_string()))?;
        if let Some(r) = route {
            let _ = app.emit("aipulse://navigate", r);
        }
        return Ok(());
    }

    let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("AI Pulse")
        .inner_size(1140.0, 740.0)
        .min_inner_size(920.0, 620.0)
        .center()
        .decorations(true)
        .visible(true)
        .build()
        .map_err(|e| AppError::Window(e.to_string()))?;

    let _ = win.set_focus();
    if let Some(r) = route {
        let app_clone = app.clone();
        let route_owned = r.to_string();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(260)).await;
            let _ = app_clone.emit("aipulse://navigate", route_owned);
        });
    }
    Ok(())
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        "tray_open_dashboard" | "widget_open_dashboard" => {
            let _ = open_or_recreate_main_window(app, Some("overview"));
        }
        "tray_add_account" => {
            let _ = open_or_recreate_main_window(app, Some("add_account"));
        }
        "tray_open_settings" => {
            let _ = open_or_recreate_main_window(app, Some("settings"));
        }
        "tray_sync_all" => {
            crate::sync::sync_all_background(app.clone());
        }
        "tray_toggle_widget" => {
            mutate_widget_settings(app, |w| w.visible = !w.visible);
        }
        "widget_hide" => {
            mutate_widget_settings(app, |w| w.visible = false);
        }
        "widget_mode_pill" => {
            mutate_widget_settings(app, |w| w.view_mode = WidgetViewMode::Pill);
        }
        "widget_mode_compact" => {
            mutate_widget_settings(app, |w| w.view_mode = WidgetViewMode::Compact);
        }
        "widget_mode_expanded" => {
            mutate_widget_settings(app, |w| w.view_mode = WidgetViewMode::Expanded);
        }
        "widget_toggle_pin" => {
            mutate_widget_settings(app, |w| w.is_pinned = !w.is_pinned);
        }
        "widget_toggle_top" => {
            mutate_widget_settings(app, |w| w.always_on_top = !w.always_on_top);
        }
        "widget_toggle_click_through" => {
            mutate_widget_settings(app, |w| w.click_through = !w.click_through);
        }
        "widget_snap_tl" | "widget_snap_tr" | "widget_snap_bl" | "widget_snap_br" => {
            let corner = match id {
                "widget_snap_tl" => SnapCorner::TopLeft,
                "widget_snap_tr" => SnapCorner::TopRight,
                "widget_snap_bl" => SnapCorner::BottomLeft,
                _ => SnapCorner::BottomRight,
            };
            snap_widget_from_menu(app, corner);
        }
        "tray_quit" => {
            app.exit(0);
        }
        _ => {}
    }
}

fn mutate_widget_settings<F>(app: &AppHandle, mutator: F)
where
    F: FnOnce(&mut crate::settings::WidgetSettings) + Send + 'static,
{
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app_handle.state::<AppState>();
        let updated = {
            let mut guard = state.settings.lock().await;
            mutator(&mut guard.widget);
            guard.clone()
        };
        let _ = state.db.save_settings(&updated);
        let _ = widget::apply_widget_settings(&app_handle, &updated.widget);
        let _ = app_handle.emit("aipulse://state-changed", "settings");
    });
}

fn snap_widget_from_menu(app: &AppHandle, corner: SnapCorner) {
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(win) = app_handle.get_webview_window("widget") {
            let _ = widget::snap_to_corner_on_primary(&win, corner);
            let pos = win.outer_position().ok();
            let monitor_name = win.current_monitor().ok().flatten().and_then(|m| m.name().cloned());
            let state = app_handle.state::<AppState>();
            let updated = {
                let mut guard = state.settings.lock().await;
                guard.widget.snap_corner = corner;
                guard.widget.position_x = pos.map(|p| p.x);
                guard.widget.position_y = pos.map(|p| p.y);
                guard.widget.monitor_name = monitor_name;
                guard.clone()
            };
            let _ = state.db.save_settings(&updated);
            let _ = app_handle.emit("aipulse://state-changed", "settings");
        }
    });
}
