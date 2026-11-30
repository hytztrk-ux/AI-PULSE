use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{Mutex, Semaphore};

use crate::core::error::{AppError, AppResult};
use crate::core::logging::redact_secrets;
use crate::core::state::AppState;
use crate::db::models::SyncStateRecord;
use crate::notifications::evaluate_account_notifications;
use crate::providers::{AdapterError, AdapterSyncContext, AuthMethod};

pub fn compute_backoff_seconds(consecutive_failures: u32, retry_after_hint: Option<u64>) -> i64 {
    let exp = if consecutive_failures <= 1 {
        30
    } else {
        let shift = (consecutive_failures - 1).min(6);
        30i64.saturating_mul(1i64 << shift).min(1800)
    };
    let hint = retry_after_hint.unwrap_or(0).min(3600) as i64;
    exp.max(hint)
}

pub struct SyncEngine {
    pub http: reqwest::Client,
    provider_locks: Mutex<HashMap<String, Arc<Semaphore>>>,
    pub is_syncing: AtomicBool,
}

impl Default for SyncEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncEngine {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("AI-Pulse/0.1.0")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            http,
            provider_locks: Mutex::new(HashMap::new()),
            is_syncing: AtomicBool::new(false),
        }
    }

    async fn provider_semaphore(&self, provider_id: &str) -> Arc<Semaphore> {
        let mut map = self.provider_locks.lock().await;
        map.entry(provider_id.to_string())
            .or_insert_with(|| Arc::new(Semaphore::new(1)))
            .clone()
    }

    pub async fn sync_account(
        &self,
        app: Option<&AppHandle>,
        state: &AppState,
        account_id: &str,
        force: bool,
    ) -> AppResult<()> {
        let account = state
            .db
            .get_account(account_id)?
            .ok_or_else(|| AppError::NotFound(format!("Account {account_id}")))?;

        if !account.is_enabled {
            return Ok(());
        }

        let now = Utc::now().timestamp();
        if !force {
            if let Ok(Some(st)) = state.db.get_sync_state(&account.id) {
                if let Some(retry_at) = st.next_retry_at {
                    if now < retry_at {
                        return Ok(());
                    }
                }
            }
        }

        let Some(adapter) = state.registry.get(&account.provider_id) else {
            return Err(AppError::NotFound(format!(
                "Provider {}",
                account.provider_id
            )));
        };

        let settings = state.settings.lock().await.clone();
        if account.auth_method == AuthMethod::Manual {
            // Manual accounts keep user-entered buckets and evaluate threshold alerts cleanly
            let cur_buckets = state.db.get_quotas_for_account(&account.id)?;
            evaluate_account_notifications(
                app,
                &state.db,
                &account,
                &cur_buckets,
                &cur_buckets,
                &account.connection_status,
                "manual_only",
                settings.language,
            );
            state.db.update_account_sync_status(
                &account.id,
                "manual_only",
                now,
                None,
                None,
            )?;
            return Ok(());
        }

        let sem = self.provider_semaphore(&account.provider_id).await;
        let _permit = sem
            .acquire()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let secret = if let Some(cref) = &account.credential_ref {
            state.credentials.read_secret(cref)?
        } else {
            None
        };

        let prev_buckets = state.db.get_quotas_for_account(&account.id)?;
        let prev_status = account.connection_status.clone();
        let started = Instant::now();

        let ctx = AdapterSyncContext {
            account: account.clone(),
            secret,
            cli_local_opt_in: settings.cli_local_opt_in,
            http: self.http.clone(),
        };

        match adapter.sync(&ctx).await {
            Ok(out) => {
                let elapsed_ms = started.elapsed().as_millis() as i64;
                let mut updated_buckets = Vec::new();
                for b in &out.buckets {
                    if let Ok(saved) = state.db.upsert_quota_bucket(&account.id, b) {
                        updated_buckets.push(saved);
                    }
                }
                for rec in &out.spend_records {
                    let _ = state.db.record_api_spend(rec);
                }

                let verified_at = if out.connection_status == "connected" {
                    Some(now)
                } else {
                    None
                };

                state.db.update_account_sync_status(
                    &account.id,
                    &out.connection_status,
                    now,
                    verified_at,
                    out.message.as_deref().map(redact_secrets).as_deref(),
                )?;
                state.db.upsert_sync_state(&SyncStateRecord {
                    account_id: account.id.clone(),
                    consecutive_failures: 0,
                    next_retry_at: None,
                    last_duration_ms: Some(elapsed_ms),
                    last_http_status: out.http_status.map(i64::from),
                    last_message: out.message.map(|m| redact_secrets(&m)),
                })?;

                let eval_buckets = if updated_buckets.is_empty() {
                    prev_buckets.clone()
                } else {
                    updated_buckets
                };
                evaluate_account_notifications(
                    app,
                    &state.db,
                    &account,
                    &prev_buckets,
                    &eval_buckets,
                    &prev_status,
                    &out.connection_status,
                    settings.language,
                );
            }
            Err(err) => {
                let elapsed_ms = started.elapsed().as_millis() as i64;
                let prev_failures = state
                    .db
                    .get_sync_state(&account.id)?
                    .map(|s| s.consecutive_failures)
                    .unwrap_or(0);
                let next_failures = prev_failures + 1;
                let retry_hint = match &err {
                    AdapterError::RateLimited(h, _) => *h,
                    _ => None,
                };
                let delay = compute_backoff_seconds(next_failures as u32, retry_hint);
                let safe_msg = err.safe_message();
                let new_status = match err {
                    AdapterError::AuthFailed(_, _) => "disconnected",
                    AdapterError::RateLimited(_, _) | AdapterError::Network(_) => "degraded",
                    AdapterError::Unavailable(_) => {
                        if prev_status == "connected" {
                            "degraded"
                        } else {
                            "disconnected"
                        }
                    }
                };

                // Preserve last verified buckets on offline/network errors (never wipe valid cached state)
                state.db.update_account_sync_status(
                    &account.id,
                    new_status,
                    now,
                    None,
                    Some(&safe_msg),
                )?;
                state.db.upsert_sync_state(&SyncStateRecord {
                    account_id: account.id.clone(),
                    consecutive_failures: next_failures,
                    next_retry_at: Some(now + delay),
                    last_duration_ms: Some(elapsed_ms),
                    last_http_status: err.http_status().map(i64::from),
                    last_message: Some(safe_msg),
                })?;

                evaluate_account_notifications(
                    app,
                    &state.db,
                    &account,
                    &prev_buckets,
                    &prev_buckets,
                    &prev_status,
                    new_status,
                    settings.language,
                );
            }
        }

        if let Some(handle) = app {
            let _ = handle.emit("aipulse://state-changed", "sync");
        }
        Ok(())
    }

    pub async fn sync_all(&self, app: Option<&AppHandle>, state: &AppState, force: bool) -> AppResult<()> {
        if self.is_syncing.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let accounts = state.db.list_accounts()?;
        for acc in accounts {
            if acc.is_enabled {
                let _ = self.sync_account(app, state, &acc.id, force).await;
            }
        }
        self.is_syncing.store(false, Ordering::SeqCst);
        if let Some(handle) = app {
            let _ = handle.emit("aipulse://state-changed", "sync_complete");
        }
        Ok(())
    }
}

pub fn sync_all_background(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let _ = state.sync.sync_all(Some(&app), &state, true).await;
    });
}

fn file_mtime_epoch(path: &std::path::Path) -> Option<u64> {
    std::fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

fn latest_dir_mtime_recursive(dir: &std::path::Path, depth: u8) -> Option<u64> {
    if !dir.exists() {
        return None;
    }
    let mut best = file_mtime_epoch(dir);
    if depth == 0 {
        return best;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return best;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(sub) = latest_dir_mtime_recursive(&p, depth - 1) {
                best = Some(best.map_or(sub, |b| b.max(sub)));
            }
        } else if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Some(m) = file_mtime_epoch(&p) {
                best = Some(best.map_or(m, |b| b.max(m)));
            }
        }
    }
    best
}

fn snapshot_cli_mtimes() -> (Option<u64>, Option<u64>) {
    let Some(home) = dirs::home_dir() else {
        return (None, None);
    };
    let claude = file_mtime_epoch(&home.join(".claude").join("ai-pulse-status.json"));
    let codex = latest_dir_mtime_recursive(&home.join(".codex").join("sessions"), 4);
    (claude, codex)
}

async fn sync_cli_provider_accounts(app: &AppHandle, state: &AppState, provider_id: &str) {
    if let Ok(accounts) = state.db.list_accounts() {
        for acc in accounts {
            if acc.is_enabled
                && acc.provider_id == provider_id
                && acc.auth_method == AuthMethod::CliLocal
            {
                let _ = state.sync.sync_account(Some(app), state, &acc.id, true).await;
            }
        }
    }
}

pub fn start_background_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let mut last_run = Instant::now();
        {
            let state = app.state::<AppState>();
            let interval_mins = { state.settings.lock().await.sync_interval_minutes };
            if interval_mins > 0 {
                let _ = state.sync.sync_all(Some(&app), &state, false).await;
                last_run = Instant::now();
            }
        }
        let (mut last_claude_mtime, mut last_codex_mtime) = snapshot_cli_mtimes();

        loop {
            tokio::time::sleep(Duration::from_secs(15)).await;
            let state = app.state::<AppState>();
            let settings = { state.settings.lock().await.clone() };
            let interval_mins = settings.sync_interval_minutes;

            if interval_mins > 0
                && last_run.elapsed() >= Duration::from_secs((interval_mins as u64) * 60)
            {
                last_run = Instant::now();
                let _ = state.sync.sync_all(Some(&app), &state, false).await;
                let (c, x) = snapshot_cli_mtimes();
                last_claude_mtime = c;
                last_codex_mtime = x;
                continue;
            }

            if settings.cli_local_opt_in {
                let (cur_claude, cur_codex) = snapshot_cli_mtimes();
                if cur_claude.is_some() && cur_claude != last_claude_mtime {
                    last_claude_mtime = cur_claude;
                    sync_cli_provider_accounts(&app, &state, "claude_code").await;
                }
                if cur_codex.is_some() && cur_codex != last_codex_mtime {
                    last_codex_mtime = cur_codex;
                    sync_cli_provider_accounts(&app, &state, "openai_codex").await;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::compute_backoff_seconds;
    use crate::core::logging::redact_secrets;
    use crate::db::models::CreateAccountInput;
    use crate::db::Database;
    use crate::providers::{AccountMode, AuthMethod};

    #[test]
    fn backoff_scales_exponentially_and_honors_retry_after() {
        assert_eq!(compute_backoff_seconds(1, None), 30);
        assert_eq!(compute_backoff_seconds(2, None), 60);
        assert_eq!(compute_backoff_seconds(3, None), 120);
        assert_eq!(compute_backoff_seconds(10, None), 1800);
        assert_eq!(compute_backoff_seconds(1, Some(180)), 180);
    }

    #[test]
    fn security_audit_zero_plaintext_secrets_in_db() {
        let db = Database::open_in_memory().expect("open db");
        let fake_secret = "sk-proj-supersecretkey1234567890";
        db.insert_account(
            "sec-1".into(),
            &CreateAccountInput {
                provider_id: "openrouter".into(),
                display_name: "OpenRouter Test".into(),
                account_identifier: None,
                account_mode: AccountMode::Api,
                auth_method: AuthMethod::ApiKey,
                secret: Some(fake_secret.into()),
                region: None,
                group_id: None,
                show_in_widget: Some(true),
                config_json: None,
                subscription: None,
                initial_quota: None,
            },
            Some("account:sec-1".into()),
            "disconnected",
        )
        .expect("insert");

        let redacted_err = redact_secrets(&format!("Failed auth with Bearer {fake_secret}"));
        assert!(!redacted_err.contains(fake_secret));
        let acc = db.get_account("sec-1").unwrap().unwrap();
        let serialized = serde_json::to_string(&acc).unwrap();
        assert!(!serialized.contains(fake_secret));
    }
}
