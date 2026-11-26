use serde::{Deserialize, Serialize};

use crate::core::error::AppResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Tr,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetViewMode {
    Pill,
    Compact,
    Expanded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetSettings {
    pub visible: bool,
    pub view_mode: WidgetViewMode,
    pub always_on_top: bool,
    pub is_pinned: bool,
    pub click_through: bool,
    pub opacity: f64,
    pub auto_fade_on_hover: bool,
    pub skip_taskbar: bool,
    pub snap_corner: SnapCorner,
    pub position_x: Option<i32>,
    pub position_y: Option<i32>,
    pub monitor_name: Option<String>,
}

impl Default for WidgetSettings {
    fn default() -> Self {
        Self {
            visible: true,
            view_mode: WidgetViewMode::Pill,
            always_on_top: true,
            is_pinned: false,
            click_through: false,
            opacity: 0.92,
            auto_fade_on_hover: false,
            skip_taskbar: true,
            snap_corner: SnapCorner::TopRight,
            position_x: None,
            position_y: None,
            monitor_name: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub language: Language,
    /// 0 = manual, otherwise minutes: 1, 5, 10, 15, 30
    pub sync_interval_minutes: u32,
    pub minimize_to_tray: bool,
    pub release_memory_on_close: bool,
    pub autostart: bool,
    pub cli_local_opt_in: bool,
    pub telemetry_enabled: bool,
    pub toggle_widget_shortcut: String,
    pub toggle_click_through_shortcut: String,
    pub widget: WidgetSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            language: Language::Tr,
            sync_interval_minutes: 5,
            minimize_to_tray: true,
            release_memory_on_close: true,
            autostart: false,
            cli_local_opt_in: false,
            telemetry_enabled: false,
            toggle_widget_shortcut: "Ctrl+Shift+Space".into(),
            toggle_click_through_shortcut: "Ctrl+Shift+P".into(),
            widget: WidgetSettings::default(),
        }
    }
}

impl AppSettings {
    pub fn sanitized(mut self) -> Self {
        self.widget.opacity = self.widget.opacity.clamp(0.35, 1.0);
        if !matches!(self.sync_interval_minutes, 0 | 1 | 5 | 10 | 15 | 30) {
            self.sync_interval_minutes = 5;
        }
        self
    }

    pub fn export_safe_json(&self) -> AppResult<String> {
        // AppSettings by design holds zero credentials or tokens.
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn import_safe_json(raw: &str) -> AppResult<Self> {
        let parsed: Self = serde_json::from_str(raw)?;
        Ok(parsed.sanitized())
    }
}

#[cfg(test)]
mod tests {
    use super::AppSettings;

    #[test]
    fn settings_export_import_roundtrip_has_no_secrets() {
        let mut s = AppSettings::default();
        s.sync_interval_minutes = 15;
        s.widget.is_pinned = true;
        s.widget.opacity = 1.5; // should clamp to 1.0
        let clean = s.sanitized();
        let json = clean.export_safe_json().expect("export json");
        assert!(!json.contains("sk-"));
        assert!(!json.contains("password"));
        let imported = AppSettings::import_safe_json(&json).expect("import json");
        assert_eq!(imported.sync_interval_minutes, 15);
        assert!(imported.widget.is_pinned);
        assert_eq!(imported.widget.opacity, 1.0);
    }
}
