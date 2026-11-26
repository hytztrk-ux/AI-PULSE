use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::logging::redact_secrets;
use crate::core::state::AppState;
use crate::db::models::*;
use crate::providers::{AuthMethod, ProviderMetadata};
use crate::settings::{AppSettings, SnapCorner};
use crate::tray;
use crate::widget;

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapState {
    pub providers: Vec<ProviderMetadata>,
    pub groups: Vec<AccountGroup>,
    pub accounts: Vec<Account>,
    pub subscriptions: Vec<Subscription>,
    pub quota_buckets: Vec<QuotaBucket>,
    pub api_spend_records: Vec<ApiSpendRecord>,
    pub notification_rules: Vec<NotificationRule>,
    pub notification_history: Vec<NotificationHistoryItem>,
    pub sync_states: Vec<SyncStateRecord>,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessMemoryStats {
    pub working_set_mb: f64,
    pub private_mb: f64,
}

fn emit_state_changed(app: &AppHandle, scope: &str) {
    let _ = app.emit("aipulse://state-changed", scope);
}

#[tauri::command]
pub async fn get_bootstrap_state(state: State<'_, AppState>) -> AppResult<BootstrapState> {
    let settings = state.settings.lock().await.clone();
    Ok(BootstrapState {
        providers: state.registry.list_metadata(),
        groups: state.db.list_groups()?,
        accounts: state.db.list_accounts()?,
        subscriptions: state.db.list_subscriptions()?,
        quota_buckets: state.db.list_quota_buckets()?,
        api_spend_records: state.db.list_api_spend_records()?,
        notification_rules: state.db.list_notification_rules()?,
        notification_history: state.db.list_notification_history()?,
        sync_states: state.db.list_sync_states()?,
        settings,
    })
}

#[tauri::command]
pub async fn list_providers(state: State<'_, AppState>) -> AppResult<Vec<ProviderMetadata>> {
    Ok(state.registry.list_metadata())
}

#[tauri::command]
pub async fn list_accounts(state: State<'_, AppState>) -> AppResult<Vec<Account>> {
    state.db.list_accounts()
}

#[tauri::command]
pub async fn create_account(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateAccountInput,
) -> AppResult<Account> {
    let adapter = state
        .registry
        .get(&input.provider_id)
        .ok_or_else(|| AppError::Validation(format!("Unknown provider: {}", input.provider_id)))?;

    let has_secret = input
        .secret
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    adapter
        .validate_input(input.auth_method, has_secret, input.region.as_deref())
        .map_err(AppError::Validation)?;

    let account_id = Uuid::new_v4().to_string();
    let credential_ref = if has_secret {
        let cred_key = format!("account:{account_id}");
        if let Some(secret) = input.secret.as_deref() {
            state
                .credentials
                .store_secret(&cred_key, secret)
                .map_err(|e| AppError::Security(redact_secrets(&e.to_string())))?;
        }
        Some(cred_key)
    } else {
        None
    };

    let connection_status = if input.auth_method == AuthMethod::Manual {
        "manual_only"
    } else {
        "disconnected"
    };

    let account = state
        .db
        .insert_account(account_id.clone(), &input, credential_ref, connection_status)?;

    if let Some(sub) = &input.subscription {
        state.db.upsert_subscription(&account.id, sub)?;
    }
    if let Some(quota) = &input.initial_quota {
        state.db.upsert_quota_bucket(&account.id, quota)?;
    }

    emit_state_changed(&app, "accounts");
    Ok(account)
}

#[tauri::command]
pub async fn update_account(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateAccountInput,
) -> AppResult<Account> {
    if let Some(secret) = input.secret.as_deref() {
        if !secret.trim().is_empty() {
            let existing = state
                .db
                .get_account(&input.id)?
                .ok_or_else(|| AppError::NotFound(format!("Account {}", input.id)))?;
            let cred_key = existing
                .credential_ref
                .unwrap_or_else(|| format!("account:{}", input.id));
            state.credentials.store_secret(&cred_key, secret)?;
        }
    }
    let updated = state.db.update_account(&input)?;
    emit_state_changed(&app, "accounts");
    Ok(updated)
}

#[tauri::command]
pub async fn delete_account(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
) -> AppResult<()> {
    let cred_ref = state.db.delete_account(&account_id)?;
    if let Some(cref) = cred_ref {
        state.credentials.delete_secret(&cref)?;
    }
    emit_state_changed(&app, "accounts");
    Ok(())
}

#[tauri::command]
pub async fn reorder_accounts(
    app: AppHandle,
    state: State<'_, AppState>,
    ordered_ids: Vec<String>,
) -> AppResult<()> {
    state.db.reorder_accounts(&ordered_ids)?;
    emit_state_changed(&app, "accounts");
    Ok(())
}

#[tauri::command]
pub async fn list_groups(state: State<'_, AppState>) -> AppResult<Vec<AccountGroup>> {
    state.db.list_groups()
}

#[tauri::command]
pub async fn create_group(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> AppResult<AccountGroup> {
    let group = state.db.create_group(&name)?;
    emit_state_changed(&app, "groups");
    Ok(group)
}

#[tauri::command]
pub async fn delete_group(
    app: AppHandle,
    state: State<'_, AppState>,
    group_id: String,
) -> AppResult<()> {
    state.db.delete_group(&group_id)?;
    emit_state_changed(&app, "groups");
    Ok(())
}

#[tauri::command]
pub async fn upsert_subscription(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    input: UpsertSubscriptionInput,
) -> AppResult<Subscription> {
    let sub = state.db.upsert_subscription(&account_id, &input)?;
    emit_state_changed(&app, "subscriptions");
    Ok(sub)
}

#[tauri::command]
pub async fn upsert_quota_bucket(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    input: UpsertQuotaInput,
) -> AppResult<QuotaBucket> {
    let bucket = state.db.upsert_quota_bucket(&account_id, &input)?;
    emit_state_changed(&app, "quotas");
    Ok(bucket)
}

#[tauri::command]
pub async fn delete_quota_bucket(
    app: AppHandle,
    state: State<'_, AppState>,
    bucket_id: String,
) -> AppResult<()> {
    state.db.delete_quota_bucket(&bucket_id)?;
    emit_state_changed(&app, "quotas");
    Ok(())
}

#[tauri::command]
pub async fn list_usage_snapshots(
    state: State<'_, AppState>,
    since_epoch: i64,
) -> AppResult<Vec<UsageSnapshot>> {
    state.db.list_usage_snapshots(since_epoch)
}

#[tauri::command]
pub async fn list_api_spend(state: State<'_, AppState>) -> AppResult<Vec<ApiSpendRecord>> {
    state.db.list_api_spend_records()
}

#[tauri::command]
pub async fn record_api_spend(
    app: AppHandle,
    state: State<'_, AppState>,
    input: RecordApiSpendInput,
) -> AppResult<ApiSpendRecord> {
    let rec = state.db.record_api_spend(&input)?;
    emit_state_changed(&app, "api_spend");
    Ok(rec)
}

#[tauri::command]
pub async fn list_notification_rules(
    state: State<'_, AppState>,
) -> AppResult<Vec<NotificationRule>> {
    state.db.list_notification_rules()
}

#[tauri::command]
pub async fn update_notification_rule(
    app: AppHandle,
    state: State<'_, AppState>,
    rule_id: String,
    threshold_value: Option<f64>,
    is_enabled: bool,
) -> AppResult<()> {
    state
        .db
        .update_notification_rule(&rule_id, threshold_value, is_enabled)?;
    emit_state_changed(&app, "notifications");
    Ok(())
}

#[tauri::command]
pub async fn list_notification_history(
    state: State<'_, AppState>,
) -> AppResult<Vec<NotificationHistoryItem>> {
    state.db.list_notification_history()
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    Ok(state.settings.lock().await.clone())
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> AppResult<AppSettings> {
    let prev_lang;
    let prev_autostart;
    let clean = settings.sanitized();

    {
        let mut guard = state.settings.lock().await;
        prev_lang = guard.language;
        prev_autostart = guard.autostart;
        *guard = clean.clone();
    }

    state.db.save_settings(&clean)?;
    widget::apply_widget_settings(&app, &clean.widget)?;

    if clean.language != prev_lang {
        let _ = tray::refresh_tray_language(&app, clean.language);
    }

    if clean.autostart != prev_autostart {
        let autolaunch = app.autolaunch();
        let _ = if clean.autostart {
            autolaunch.enable()
        } else {
            autolaunch.disable()
        };
    }

    emit_state_changed(&app, "settings");
    Ok(clean)
}

#[tauri::command]
pub async fn export_settings_json(state: State<'_, AppState>) -> AppResult<String> {
    let settings = state.settings.lock().await;
    settings.export_safe_json()
}

#[tauri::command]
pub async fn import_settings_json(
    app: AppHandle,
    state: State<'_, AppState>,
    raw_json: String,
) -> AppResult<AppSettings> {
    let imported = AppSettings::import_safe_json(&raw_json)?;
    update_settings(app, state, imported).await
}

#[tauri::command]
pub async fn widget_save_position(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<AppSettings> {
    let Some(win) = app.get_webview_window("widget") else {
        return Ok(state.settings.lock().await.clone());
    };
    let pos = win
        .outer_position()
        .map_err(|e| AppError::Window(e.to_string()))?;
    let monitor_name = win
        .current_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());

    let updated = {
        let mut guard = state.settings.lock().await;
        guard.widget.position_x = Some(pos.x);
        guard.widget.position_y = Some(pos.y);
        guard.widget.monitor_name = monitor_name;
        guard.clone()
    };
    state.db.save_settings(&updated)?;
    emit_state_changed(&app, "settings");
    Ok(updated)
}

#[tauri::command]
pub async fn widget_snap(
    app: AppHandle,
    state: State<'_, AppState>,
    corner: SnapCorner,
) -> AppResult<AppSettings> {
    if let Some(win) = app.get_webview_window("widget") {
        widget::snap_to_corner_on_primary(&win, corner)?;
    }
    let pos = app
        .get_webview_window("widget")
        .and_then(|w| w.outer_position().ok());
    let monitor_name = app
        .get_webview_window("widget")
        .and_then(|w| w.current_monitor().ok().flatten())
        .and_then(|m| m.name().cloned());

    let updated = {
        let mut guard = state.settings.lock().await;
        guard.widget.snap_corner = corner;
        guard.widget.position_x = pos.map(|p| p.x);
        guard.widget.position_y = pos.map(|p| p.y);
        guard.widget.monitor_name = monitor_name;
        guard.clone()
    };
    state.db.save_settings(&updated)?;
    emit_state_changed(&app, "settings");
    Ok(updated)
}

#[tauri::command]
pub async fn widget_open_context_menu(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<()> {
    let Some(win) = app.get_webview_window("widget") else {
        return Ok(());
    };
    let settings = state.settings.lock().await.clone();
    widget::show_widget_context_menu(&app, &win, &settings.widget, settings.language)
}

#[tauri::command]
pub async fn open_dashboard_route(app: AppHandle, route: Option<String>) -> AppResult<()> {
    tray::open_or_recreate_main_window(&app, route.as_deref())
}

#[tauri::command]
pub async fn get_process_memory_mb() -> AppResult<ProcessMemoryStats> {
    #[cfg(target_os = "windows")]
    {
        use std::mem::size_of;
        use windows_sys::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        let mut pmc: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
        pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let ok = unsafe {
            GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut pmc as *mut _ as *mut _,
                pmc.cb,
            )
        };
        if ok != 0 {
            let mb = 1024.0 * 1024.0;
            return Ok(ProcessMemoryStats {
                working_set_mb: ((pmc.WorkingSetSize as f64 / mb) * 10.0).round() / 10.0,
                private_mb: ((pmc.PrivateUsage as f64 / mb) * 10.0).round() / 10.0,
            });
        }
    }
    Ok(ProcessMemoryStats {
        working_set_mb: 0.0,
        private_mb: 0.0,
    })
}

#[tauri::command]
pub async fn sync_all_accounts(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    state.sync.sync_all(Some(&app), &state, true).await
}

#[tauri::command]
pub async fn sync_account(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
) -> AppResult<()> {
    state
        .sync
        .sync_account(Some(&app), &state, &account_id, true)
        .await
}

#[tauri::command]
pub async fn list_sync_states(state: State<'_, AppState>) -> AppResult<Vec<SyncStateRecord>> {
    state.db.list_sync_states()
}

#[tauri::command]
pub async fn mark_notifications_read(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<()> {
    state.db.mark_all_notifications_read()?;
    emit_state_changed(&app, "notifications");
    Ok(())
}

#[tauri::command]
pub async fn get_claude_code_statusline_helper() -> AppResult<String> {
    Ok(crate::providers::adapters_mvp::claude_code_statusline_snippet())
}

#[tauri::command]
pub async fn check_for_updates(
    state: State<'_, AppState>,
    manifest_url: Option<String>,
) -> AppResult<crate::updater::UpdateCheckResult> {
    Ok(crate::updater::check_for_updates(&state.sync.http, manifest_url.as_deref()).await)
}

#[tauri::command]
pub async fn scan_local_environment(
    state: State<'_, AppState>,
) -> AppResult<Vec<crate::discovery::DiscoveredItem>> {
    let existing = state.db.list_accounts()?;
    Ok(crate::discovery::scan_local_environment(&existing))
}

#[tauri::command]
pub async fn list_quick_presets() -> AppResult<Vec<crate::discovery::QuickPreset>> {
    Ok(crate::discovery::list_quick_presets())
}

#[tauri::command]
pub async fn install_claude_code_hook_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<String> {
    let path = crate::discovery::install_claude_code_hook()?;
    let updated = {
        let mut guard = state.settings.lock().await;
        guard.cli_local_opt_in = true;
        guard.clone()
    };
    state.db.save_settings(&updated)?;
    emit_state_changed(&app, "settings");
    Ok(path)
}

#[tauri::command]
pub async fn open_provider_portal(provider_id: String) -> AppResult<String> {
    crate::discovery::open_official_portal(&provider_id)
}

#[tauri::command]
pub async fn launch_oauth2_authorize(
    provider_id: String,
    client_id: String,
) -> AppResult<String> {
    let state_token = Uuid::new_v4().to_string();
    let url = crate::discovery::build_oauth_authorize_url(&provider_id, &client_id, 49152, &state_token)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&url)
            .spawn()
            .map_err(|e| AppError::Io(e.to_string()))?;
    }
    Ok(url)
}

#[tauri::command]
pub async fn connect_discovered_items(
    app: AppHandle,
    state: State<'_, AppState>,
    item_ids: Vec<String>,
) -> AppResult<Vec<Account>> {
    let existing = state.db.list_accounts()?;
    let discovered = crate::discovery::scan_local_environment(&existing);
    let mut created = Vec::new();
    let mut enable_cli = false;

    for id in item_ids {
        let Some(item) = discovered.iter().find(|d| d.id == id) else {
            continue;
        };

        let mut secret_val: Option<String> = None;
        if let Some(var_name) = &item.env_var_name {
            if let Ok(val) = std::env::var(var_name) {
                if !val.trim().is_empty() {
                    secret_val = Some(val);
                }
            }
        }

        if item.recommended_auth == AuthMethod::CliLocal {
            enable_cli = true;
            if item.can_auto_install_hook {
                let _ = crate::discovery::install_claude_code_hook();
            }
        }

        let input = CreateAccountInput {
            provider_id: item.provider_id.clone(),
            display_name: item.display_name.clone(),
            account_identifier: Some(item.source_detail.clone()),
            account_mode: item.recommended_mode,
            auth_method: item.recommended_auth,
            secret: secret_val,
            region: None,
            group_id: None,
            show_in_widget: Some(true),
            config_json: Some("{}".into()),
            subscription: None,
            initial_quota: None,
        };

        if let Ok(acc) = create_account(app.clone(), state.clone(), input).await {
            created.push(acc);
        }
    }

    if enable_cli {
        let updated = {
            let mut guard = state.settings.lock().await;
            guard.cli_local_opt_in = true;
            guard.clone()
        };
        let _ = state.db.save_settings(&updated);
    }

    crate::sync::sync_all_background(app);
    Ok(created)
}

#[tauri::command]
pub async fn quick_connect_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    preset_id: String,
    preferred_auth: Option<AuthMethod>,
) -> AppResult<Account> {
    let presets = crate::discovery::list_quick_presets();
    let preset = presets
        .into_iter()
        .find(|p| p.id == preset_id)
        .ok_or_else(|| AppError::NotFound(format!("Preset {preset_id}")))?;

    let auth_method = preferred_auth
        .filter(|a| preset.auth_options.contains(a))
        .unwrap_or_else(|| preset.auth_options[0]);

    if auth_method == AuthMethod::CliLocal {
        let updated = {
            let mut guard = state.settings.lock().await;
            guard.cli_local_opt_in = true;
            guard.clone()
        };
        let _ = state.db.save_settings(&updated);
        if preset.provider_id == "claude_code" {
            let _ = crate::discovery::install_claude_code_hook();
        }
    }

    let initial_quota = if auth_method == AuthMethod::Manual {
        Some(UpsertQuotaInput {
            account_id: None,
            bucket_key: format!("{}_main", preset.default_window.as_str()),
            label: format!("{} Kota", preset.title),
            category: crate::quota::QuotaCategory::SubscriptionQuota,
            window_type: preset.default_window,
            model_id: None,
            unit: preset.default_unit,
            limit_value: Some(preset.default_limit),
            used_value: Some(0.0),
            remaining_value: Some(preset.default_limit),
            remaining_percent: Some(100.0),
            reset_at: None,
            data_status: crate::quota::DataStatus::Manual,
        })
    } else {
        None
    };

    let sub = if preset.price_amount > 0.0 {
        Some(UpsertSubscriptionInput {
            account_id: None,
            plan_name: preset.plan_name,
            billing_cycle: preset.billing_cycle,
            price_amount: preset.price_amount,
            currency: preset.currency,
            renewal_date: Some(chrono::Utc::now().timestamp() + 30 * 86400),
            auto_renew: true,
            notes: None,
        })
    } else {
        None
    };

    let acc = create_account(
        app.clone(),
        state,
        CreateAccountInput {
            provider_id: preset.provider_id,
            display_name: preset.title,
            account_identifier: None,
            account_mode: preset.account_mode,
            auth_method,
            secret: None,
            region: None,
            group_id: None,
            show_in_widget: Some(true),
            config_json: Some("{}".into()),
            subscription: sub,
            initial_quota,
        },
    )
    .await?;

    if auth_method == AuthMethod::CliLocal {
        crate::sync::sync_all_background(app);
    }

    Ok(acc)
}
