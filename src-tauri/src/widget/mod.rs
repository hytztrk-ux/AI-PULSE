use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow};

use crate::core::error::{AppError, AppResult};
use crate::settings::{Language, SnapCorner, WidgetSettings, WidgetViewMode};

pub fn configure_widget_window_native(window: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        if let Ok(hwnd) = window.hwnd() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED,
                SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW,
            };
            unsafe {
                let handle = hwnd.0 as _;
                let ex_style = GetWindowLongPtrW(handle, GWL_EXSTYLE);
                let desired = ex_style | (WS_EX_NOACTIVATE as isize) | (WS_EX_TOOLWINDOW as isize);
                if desired != ex_style {
                    SetWindowLongPtrW(handle, GWL_EXSTYLE, desired);
                    SetWindowPos(
                        handle,
                        std::ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
            }
        }
    }
}

pub fn apply_widget_settings(app: &AppHandle, settings: &WidgetSettings) -> AppResult<()> {
    let Some(win) = app.get_webview_window("widget") else {
        eprintln!("[AI Pulse] WARNING: widget window not found");
        return Ok(());
    };

    configure_widget_window_native(&win);

    win.set_always_on_top(settings.always_on_top)
        .map_err(|e| AppError::Window(e.to_string()))?;
    win.set_skip_taskbar(settings.skip_taskbar)
        .map_err(|e| AppError::Window(e.to_string()))?;
    win.set_ignore_cursor_events(settings.click_through)
        .map_err(|e| AppError::Window(e.to_string()))?;

    restore_or_snap_position(&win, settings)?;

    if settings.visible {
        win.show().map_err(|e| AppError::Window(e.to_string()))?;
        #[cfg(target_os = "windows")]
        if let Ok(hwnd) = win.hwnd() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
            unsafe {
                ShowWindow(hwnd.0 as _, SW_SHOWNOACTIVATE);
            }
        }
    } else {
        win.hide().map_err(|e| AppError::Window(e.to_string()))?;
    }

    Ok(())
}

pub fn restore_or_snap_position(win: &WebviewWindow, settings: &WidgetSettings) -> AppResult<()> {
    let monitors = win
        .available_monitors()
        .map_err(|e| AppError::Window(e.to_string()))?;
    if monitors.is_empty() {
        return Ok(());
    }

    let size = win
        .outer_size()
        .map_err(|e| AppError::Window(e.to_string()))?;
    let win_w = if size.width > 0 { size.width as i32 } else { 340 };
    let win_h = if size.height > 0 { size.height as i32 } else { 44 };

    if let (Some(x), Some(y)) = (settings.position_x, settings.position_y) {
        // Verify saved coordinate is still inside an active monitor work area
        for mon in &monitors {
            let area = mon.work_area();
            let min_x = area.position.x;
            let min_y = area.position.y;
            let max_x = area.position.x + area.size.width as i32;
            let max_y = area.position.y + area.size.height as i32;
            if x >= min_x - 20 && x <= max_x - 20 && y >= min_y - 20 && y <= max_y - 20 {
                let clamped_x = x.clamp(min_x, (max_x - win_w).max(min_x));
                let clamped_y = y.clamp(min_y, (max_y - win_h).max(min_y));
                eprintln!("[AI Pulse] widget restored to ({clamped_x}, {clamped_y})");
                let _ = win.set_position(PhysicalPosition::new(clamped_x, clamped_y));
                return Ok(());
            }
        }
    }

    snap_to_corner_on_primary(win, settings.snap_corner)
}

pub fn snap_to_corner_on_primary(win: &WebviewWindow, corner: SnapCorner) -> AppResult<()> {
    let monitor = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| win.primary_monitor().ok().flatten());
    let Some(mon) = monitor else {
        return Ok(());
    };

    let area = mon.work_area();
    let scale = mon.scale_factor();
    let margin = (14.0 * scale).round() as i32;
    let size = win
        .outer_size()
        .map_err(|e| AppError::Window(e.to_string()))?;
    let w = if size.width > 0 { size.width as i32 } else { (340.0 * scale).round() as i32 };
    let h = if size.height > 0 { size.height as i32 } else { (44.0 * scale).round() as i32 };

    let left = area.position.x + margin;
    let top = area.position.y + margin;
    let right = (area.position.x + area.size.width as i32 - w - margin).max(left);
    let bottom = (area.position.y + area.size.height as i32 - h - margin).max(top);

    let (x, y) = match corner {
        SnapCorner::TopLeft => (left, top),
        SnapCorner::TopRight => (right, top),
        SnapCorner::BottomLeft => (left, bottom),
        SnapCorner::BottomRight => (right, bottom),
    };

    eprintln!("[AI Pulse] widget snapped to {:?} at ({x}, {y}) [size={w}x{h}]", corner);
    win.set_position(PhysicalPosition::new(x, y))
        .map_err(|e| AppError::Window(e.to_string()))?;
    Ok(())
}

pub fn show_widget_context_menu(
    app: &AppHandle,
    win: &WebviewWindow,
    settings: &WidgetSettings,
    lang: Language,
) -> AppResult<()> {
    use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};

    let is_tr = lang == Language::Tr;

    let view_pill = CheckMenuItemBuilder::with_id(
        "widget_mode_pill",
        if is_tr { "Kapsül Görünüm" } else { "Pill View" },
    )
    .checked(settings.view_mode == WidgetViewMode::Pill)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let view_compact = CheckMenuItemBuilder::with_id(
        "widget_mode_compact",
        if is_tr { "Kompakt Görünüm" } else { "Compact View" },
    )
    .checked(settings.view_mode == WidgetViewMode::Compact)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let view_expanded = CheckMenuItemBuilder::with_id(
        "widget_mode_expanded",
        if is_tr { "Genişletilmiş Görünüm" } else { "Expanded View" },
    )
    .checked(settings.view_mode == WidgetViewMode::Expanded)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let pin_item = CheckMenuItemBuilder::with_id(
        "widget_toggle_pin",
        if is_tr { "Ekrana Pinle (Konumu Kilitle)" } else { "Pin Position (Lock)" },
    )
    .checked(settings.is_pinned)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let top_item = CheckMenuItemBuilder::with_id(
        "widget_toggle_top",
        if is_tr { "Her Zaman Üstte" } else { "Always on Top" },
    )
    .checked(settings.always_on_top)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let click_through = CheckMenuItemBuilder::with_id(
        "widget_toggle_click_through",
        if is_tr { "Tıklama Geçişi (Ghost)" } else { "Click-Through (Ghost Mode)" },
    )
    .checked(settings.click_through)
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let snap_menu = SubmenuBuilder::with_id(
        app,
        "widget_snap_sub",
        if is_tr { "Köşeye Hizala" } else { "Snap to Corner" },
    )
    .item(
        &MenuItemBuilder::with_id("widget_snap_tl", if is_tr { "Sol Üst" } else { "Top Left" })
            .build(app)
            .map_err(|e| AppError::Window(e.to_string()))?,
    )
    .item(
        &MenuItemBuilder::with_id("widget_snap_tr", if is_tr { "Sağ Üst" } else { "Top Right" })
            .build(app)
            .map_err(|e| AppError::Window(e.to_string()))?,
    )
    .item(
        &MenuItemBuilder::with_id("widget_snap_bl", if is_tr { "Sol Alt" } else { "Bottom Left" })
            .build(app)
            .map_err(|e| AppError::Window(e.to_string()))?,
    )
    .item(
        &MenuItemBuilder::with_id("widget_snap_br", if is_tr { "Sağ Alt" } else { "Bottom Right" })
            .build(app)
            .map_err(|e| AppError::Window(e.to_string()))?,
    )
    .build()
    .map_err(|e| AppError::Window(e.to_string()))?;

    let open_dash = MenuItemBuilder::with_id(
        "widget_open_dashboard",
        if is_tr { "Kontrol Panelini Aç" } else { "Open Dashboard" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let hide_widget = MenuItemBuilder::with_id(
        "widget_hide",
        if is_tr { "Widget'ı Gizle" } else { "Hide Widget" },
    )
    .build(app)
    .map_err(|e| AppError::Window(e.to_string()))?;

    let menu = MenuBuilder::new(app)
        .item(&view_pill)
        .item(&view_compact)
        .item(&view_expanded)
        .separator()
        .item(&pin_item)
        .item(&top_item)
        .item(&click_through)
        .item(&snap_menu)
        .separator()
        .item(&open_dash)
        .item(&hide_widget)
        .build()
        .map_err(|e| AppError::Window(e.to_string()))?;

    win.popup_menu(&menu)
        .map_err(|e| AppError::Window(e.to_string()))?;
    Ok(())
}
