use chrono::Utc;
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::providers::{AccountMode, AuthMethod};
use crate::quota::{
    classify_health_level, compute_remaining_percent, DataStatus, QuotaCategory, QuotaUnit,
    WindowType,
};
use crate::settings::AppSettings;

use super::models::*;
use super::Database;

impl Database {
    pub fn list_groups(&self) -> AppResult<Vec<AccountGroup>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, sort_order, created_at FROM account_groups ORDER BY sort_order ASC, created_at ASC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(AccountGroup {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    sort_order: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn create_group(&self, name: &str) -> AppResult<AccountGroup> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("Group name cannot be empty".into()));
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            let max_order: i64 = conn.query_row(
                "SELECT COALESCE(MAX(sort_order), -1) FROM account_groups",
                [],
                |row| row.get(0),
            )?;
            let sort_order = max_order + 1;
            conn.execute(
                "INSERT INTO account_groups (id, name, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, trimmed, sort_order, now],
            )?;
            Ok(AccountGroup {
                id,
                name: trimmed.to_string(),
                sort_order,
                created_at: now,
            })
        })
    }

    pub fn delete_group(&self, id: &str) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM account_groups WHERE id = ?1", [id])?;
            Ok(())
        })
    }

    pub fn list_accounts(&self) -> AppResult<Vec<Account>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, provider_id, display_name, account_identifier, account_mode, auth_method,
                        credential_ref, region, group_id, sort_order, is_enabled, show_in_widget,
                        connection_status, last_sync_at, last_verified_at, last_error_code, config_json,
                        created_at, updated_at
                 FROM accounts
                 ORDER BY sort_order ASC, created_at ASC",
            )?;
            let rows = stmt.query_map([], map_account)?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn get_account(&self, id: &str) -> AppResult<Option<Account>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, provider_id, display_name, account_identifier, account_mode, auth_method,
                        credential_ref, region, group_id, sort_order, is_enabled, show_in_widget,
                        connection_status, last_sync_at, last_verified_at, last_error_code, config_json,
                        created_at, updated_at
                 FROM accounts WHERE id = ?1",
                [id],
                map_account,
            )
            .optional()
            .map_err(AppError::from)
        })
    }

    pub fn insert_account(
        &self,
        id: String,
        input: &CreateAccountInput,
        credential_ref: Option<String>,
        connection_status: &str,
    ) -> AppResult<Account> {
        let now = Utc::now().timestamp();
        let display_name = input.display_name.trim().to_string();
        if display_name.is_empty() {
            return Err(AppError::Validation("Display name cannot be empty".into()));
        }
        let show_in_widget = input.show_in_widget.unwrap_or(true);
        let config_json = input
            .config_json
            .clone()
            .unwrap_or_else(|| "{}".to_string());

        self.with_conn(|conn| {
            let max_order: i64 = conn.query_row(
                "SELECT COALESCE(MAX(sort_order), -1) FROM accounts",
                [],
                |row| row.get(0),
            )?;
            let sort_order = max_order + 1;
            conn.execute(
                "INSERT INTO accounts (
                    id, provider_id, display_name, account_identifier, account_mode, auth_method,
                    credential_ref, region, group_id, sort_order, is_enabled, show_in_widget,
                    connection_status, last_sync_at, last_verified_at, last_error_code, config_json,
                    created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11, ?12, NULL, NULL, NULL, ?13, ?14, ?14)",
                params![
                    id,
                    input.provider_id,
                    display_name,
                    input.account_identifier,
                    input.account_mode.as_str(),
                    input.auth_method.as_str(),
                    credential_ref,
                    input.region,
                    input.group_id,
                    sort_order,
                    if show_in_widget { 1 } else { 0 },
                    connection_status,
                    config_json,
                    now
                ],
            )?;

            Ok(Account {
                id,
                provider_id: input.provider_id.clone(),
                display_name,
                account_identifier: input.account_identifier.clone(),
                account_mode: input.account_mode,
                auth_method: input.auth_method,
                credential_ref,
                region: input.region.clone(),
                group_id: input.group_id.clone(),
                sort_order,
                is_enabled: true,
                show_in_widget,
                connection_status: connection_status.to_string(),
                last_sync_at: None,
                last_verified_at: None,
                last_error_code: None,
                config_json,
                created_at: now,
                updated_at: now,
            })
        })
    }

    pub fn update_account(&self, input: &UpdateAccountInput) -> AppResult<Account> {
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            let existing = conn
                .query_row(
                    "SELECT id, provider_id, display_name, account_identifier, account_mode, auth_method,
                            credential_ref, region, group_id, sort_order, is_enabled, show_in_widget,
                            connection_status, last_sync_at, last_verified_at, last_error_code, config_json,
                            created_at, updated_at
                     FROM accounts WHERE id = ?1",
                    [&input.id],
                    map_account,
                )
                .optional()?
                .ok_or_else(|| AppError::NotFound(format!("Account {}", input.id)))?;

            let display_name = input
                .display_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&existing.display_name)
                .to_string();
            let account_identifier = input
                .account_identifier
                .clone()
                .or(existing.account_identifier);
            let region = input.region.clone().or(existing.region);
            let group_id = match &input.group_id {
                Some(g) if g.is_empty() => None,
                Some(g) => Some(g.clone()),
                None => existing.group_id,
            };
            let is_enabled = input.is_enabled.unwrap_or(existing.is_enabled);
            let show_in_widget = input.show_in_widget.unwrap_or(existing.show_in_widget);

            conn.execute(
                "UPDATE accounts
                 SET display_name = ?1, account_identifier = ?2, region = ?3, group_id = ?4,
                     is_enabled = ?5, show_in_widget = ?6, updated_at = ?7
                 WHERE id = ?8",
                params![
                    display_name,
                    account_identifier,
                    region,
                    group_id,
                    if is_enabled { 1 } else { 0 },
                    if show_in_widget { 1 } else { 0 },
                    now,
                    input.id
                ],
            )?;

            conn.query_row(
                "SELECT id, provider_id, display_name, account_identifier, account_mode, auth_method,
                        credential_ref, region, group_id, sort_order, is_enabled, show_in_widget,
                        connection_status, last_sync_at, last_verified_at, last_error_code, config_json,
                        created_at, updated_at
                 FROM accounts WHERE id = ?1",
                [&input.id],
                map_account,
            )
            .map_err(AppError::from)
        })
    }

    pub fn reorder_accounts(&self, ordered_ids: &[String]) -> AppResult<()> {
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            for (idx, account_id) in ordered_ids.iter().enumerate() {
                tx.execute(
                    "UPDATE accounts SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
                    params![idx as i64, now, account_id],
                )?;
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn delete_account(&self, id: &str) -> AppResult<Option<String>> {
        self.with_conn(|conn| {
            let cred_ref: Option<String> = conn
                .query_row(
                    "SELECT credential_ref FROM accounts WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .optional()?
                .flatten();

            let affected = conn.execute("DELETE FROM accounts WHERE id = ?1", [id])?;
            if affected == 0 {
                return Err(AppError::NotFound(format!("Account {id}")));
            }
            Ok(cred_ref)
        })
    }

    pub fn list_subscriptions(&self) -> AppResult<Vec<Subscription>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, plan_name, billing_cycle, price_amount, currency, renewal_date, auto_renew, notes, updated_at
                 FROM subscriptions ORDER BY updated_at DESC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(Subscription {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    plan_name: row.get(2)?,
                    billing_cycle: row.get(3)?,
                    price_amount: row.get(4)?,
                    currency: row.get(5)?,
                    renewal_date: row.get(6)?,
                    auto_renew: row.get::<_, i64>(7)? != 0,
                    notes: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn upsert_subscription(&self, account_id: &str, input: &UpsertSubscriptionInput) -> AppResult<Subscription> {
        let now = Utc::now().timestamp();
        let id = Uuid::new_v4().to_string();
        let plan_name = input.plan_name.trim().to_string();
        if plan_name.is_empty() {
            return Err(AppError::Validation("Plan name cannot be empty".into()));
        }
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO subscriptions (id, account_id, plan_name, billing_cycle, price_amount, currency, renewal_date, auto_renew, notes, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(account_id) DO UPDATE SET
                    plan_name = excluded.plan_name,
                    billing_cycle = excluded.billing_cycle,
                    price_amount = excluded.price_amount,
                    currency = excluded.currency,
                    renewal_date = excluded.renewal_date,
                    auto_renew = excluded.auto_renew,
                    notes = excluded.notes,
                    updated_at = excluded.updated_at",
                params![
                    id,
                    account_id,
                    plan_name,
                    input.billing_cycle,
                    input.price_amount.max(0.0),
                    input.currency.trim().to_uppercase(),
                    input.renewal_date,
                    if input.auto_renew { 1 } else { 0 },
                    input.notes,
                    now
                ],
            )?;
            conn.query_row(
                "SELECT id, account_id, plan_name, billing_cycle, price_amount, currency, renewal_date, auto_renew, notes, updated_at
                 FROM subscriptions WHERE account_id = ?1",
                [account_id],
                |row| {
                    Ok(Subscription {
                        id: row.get(0)?,
                        account_id: row.get(1)?,
                        plan_name: row.get(2)?,
                        billing_cycle: row.get(3)?,
                        price_amount: row.get(4)?,
                        currency: row.get(5)?,
                        renewal_date: row.get(6)?,
                        auto_renew: row.get::<_, i64>(7)? != 0,
                        notes: row.get(8)?,
                        updated_at: row.get(9)?,
                    })
                },
            )
            .map_err(AppError::from)
        })
    }

    pub fn list_quota_buckets(&self) -> AppResult<Vec<QuotaBucket>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, bucket_key, label, category, window_type, model_id, unit,
                        limit_value, used_value, remaining_value, remaining_percent, reset_at, data_status, updated_at
                 FROM quota_buckets ORDER BY updated_at DESC",
            )?;
            let rows = stmt.query_map([], map_quota_bucket)?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn upsert_quota_bucket(&self, account_id: &str, input: &UpsertQuotaInput) -> AppResult<QuotaBucket> {
        let now = Utc::now().timestamp();
        let id = Uuid::new_v4().to_string();
        let remaining_percent = compute_remaining_percent(
            input.limit_value,
            input.used_value,
            input.remaining_value,
            input.remaining_percent,
        );
        let remaining_value = input.remaining_value.or_else(|| match (input.limit_value, input.used_value) {
            (Some(lim), Some(used)) if lim.is_finite() && used.is_finite() => Some((lim - used).max(0.0)),
            _ => None,
        });

        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO quota_buckets (
                    id, account_id, bucket_key, label, category, window_type, model_id, unit,
                    limit_value, used_value, remaining_value, remaining_percent, reset_at, data_status, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                ON CONFLICT(account_id, bucket_key) DO UPDATE SET
                    label = excluded.label,
                    category = excluded.category,
                    window_type = excluded.window_type,
                    model_id = excluded.model_id,
                    unit = excluded.unit,
                    limit_value = excluded.limit_value,
                    used_value = excluded.used_value,
                    remaining_value = excluded.remaining_value,
                    remaining_percent = excluded.remaining_percent,
                    reset_at = excluded.reset_at,
                    data_status = excluded.data_status,
                    updated_at = excluded.updated_at",
                params![
                    id,
                    account_id,
                    input.bucket_key,
                    input.label,
                    input.category.as_str(),
                    input.window_type.as_str(),
                    input.model_id,
                    input.unit.as_str(),
                    input.limit_value,
                    input.used_value,
                    remaining_value,
                    remaining_percent,
                    input.reset_at,
                    input.data_status.as_str(),
                    now
                ],
            )?;

            // Append point to usage_snapshots for history charts
            conn.execute(
                "INSERT INTO usage_snapshots (
                    account_id, bucket_key, category, model_id, unit, used_value, remaining_value, remaining_percent, data_status, recorded_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    account_id,
                    input.bucket_key,
                    input.category.as_str(),
                    input.model_id,
                    input.unit.as_str(),
                    input.used_value,
                    remaining_value,
                    remaining_percent,
                    input.data_status.as_str(),
                    now
                ],
            )?;

            conn.query_row(
                "SELECT id, account_id, bucket_key, label, category, window_type, model_id, unit,
                        limit_value, used_value, remaining_value, remaining_percent, reset_at, data_status, updated_at
                 FROM quota_buckets WHERE account_id = ?1 AND bucket_key = ?2",
                params![account_id, input.bucket_key],
                map_quota_bucket,
            )
            .map_err(AppError::from)
        })
    }

    pub fn delete_quota_bucket(&self, bucket_id: &str) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM quota_buckets WHERE id = ?1", [bucket_id])?;
            Ok(())
        })
    }

    pub fn list_usage_snapshots(&self, since_epoch: i64) -> AppResult<Vec<UsageSnapshot>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, bucket_key, category, model_id, unit, used_value, remaining_value, remaining_percent, data_status, recorded_at
                 FROM usage_snapshots
                 WHERE recorded_at >= ?1
                 ORDER BY recorded_at ASC",
            )?;
            let rows = stmt.query_map([since_epoch], |row| {
                Ok(UsageSnapshot {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    bucket_key: row.get(2)?,
                    category: row.get(3)?,
                    model_id: row.get(4)?,
                    unit: row.get(5)?,
                    used_value: row.get(6)?,
                    remaining_value: row.get(7)?,
                    remaining_percent: row.get(8)?,
                    data_status: row.get(9)?,
                    recorded_at: row.get(10)?,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn list_api_spend_records(&self) -> AppResult<Vec<ApiSpendRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, period_start, period_end, model_id, input_tokens, output_tokens, cached_tokens, request_count, spend_amount, balance_remaining, currency, data_status, recorded_at
                 FROM api_spend_records ORDER BY recorded_at DESC LIMIT 250",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(ApiSpendRecord {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    period_start: row.get(2)?,
                    period_end: row.get(3)?,
                    model_id: row.get(4)?,
                    input_tokens: row.get(5)?,
                    output_tokens: row.get(6)?,
                    cached_tokens: row.get(7)?,
                    request_count: row.get(8)?,
                    spend_amount: row.get(9)?,
                    balance_remaining: row.get(10)?,
                    currency: row.get(11)?,
                    data_status: row.get(12)?,
                    recorded_at: row.get(13)?,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn record_api_spend(&self, input: &RecordApiSpendInput) -> AppResult<ApiSpendRecord> {
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO api_spend_records (
                    account_id, period_start, period_end, model_id, input_tokens, output_tokens, cached_tokens,
                    request_count, spend_amount, balance_remaining, currency, data_status, recorded_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    input.account_id,
                    input.period_start,
                    input.period_end,
                    input.model_id,
                    input.input_tokens,
                    input.output_tokens,
                    input.cached_tokens,
                    input.request_count,
                    input.spend_amount,
                    input.balance_remaining,
                    input.currency.trim().to_uppercase(),
                    input.data_status.as_str(),
                    now
                ],
            )?;
            let id = conn.last_insert_rowid();
            Ok(ApiSpendRecord {
                id,
                account_id: input.account_id.clone(),
                period_start: input.period_start,
                period_end: input.period_end,
                model_id: input.model_id.clone(),
                input_tokens: input.input_tokens,
                output_tokens: input.output_tokens,
                cached_tokens: input.cached_tokens,
                request_count: input.request_count,
                spend_amount: input.spend_amount,
                balance_remaining: input.balance_remaining,
                currency: input.currency.trim().to_uppercase(),
                data_status: input.data_status.as_str().to_string(),
                recorded_at: now,
            })
        })
    }

    pub fn list_notification_rules(&self) -> AppResult<Vec<NotificationRule>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, event_type, threshold_value, is_enabled FROM notification_rules ORDER BY id ASC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(NotificationRule {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    event_type: row.get(2)?,
                    threshold_value: row.get(3)?,
                    is_enabled: row.get::<_, i64>(4)? != 0,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn update_notification_rule(
        &self,
        id: &str,
        threshold_value: Option<f64>,
        is_enabled: bool,
    ) -> AppResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute(
                "UPDATE notification_rules SET threshold_value = ?1, is_enabled = ?2 WHERE id = ?3",
                params![threshold_value, if is_enabled { 1 } else { 0 }, id],
            )?;
            if affected == 0 {
                return Err(AppError::NotFound(format!("Notification rule {id}")));
            }
            Ok(())
        })
    }

    pub fn list_notification_history(&self) -> AppResult<Vec<NotificationHistoryItem>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, event_type, dedup_key, title, body, is_read, sent_at
                 FROM notification_history ORDER BY sent_at DESC LIMIT 100",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(NotificationHistoryItem {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    event_type: row.get(2)?,
                    dedup_key: row.get(3)?,
                    title: row.get(4)?,
                    body: row.get(5)?,
                    is_read: row.get::<_, i64>(6)? != 0,
                    sent_at: row.get(7)?,
                })
            })?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn get_settings(&self) -> AppResult<AppSettings> {
        self.with_conn(|conn| {
            let json: Option<String> = conn
                .query_row(
                    "SELECT value_json FROM app_settings WHERE key = 'app_settings'",
                    [],
                    |row| row.get(0),
                )
                .optional()?;
            match json {
                Some(raw) => Ok(serde_json::from_str::<AppSettings>(&raw)?.sanitized()),
                None => Ok(AppSettings::default()),
            }
        })
    }

    pub fn save_settings(&self, settings: &AppSettings) -> AppResult<()> {
        let clean = settings.clone().sanitized();
        let json = serde_json::to_string(&clean)?;
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO app_settings (key, value_json, updated_at) VALUES ('app_settings', ?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
                params![json, now],
            )?;
            Ok(())
        })
    }

    pub fn get_sync_state(&self, account_id: &str) -> AppResult<Option<SyncStateRecord>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT account_id, consecutive_failures, next_retry_at, last_duration_ms, last_http_status, last_message
                 FROM sync_state WHERE account_id = ?1",
                [account_id],
                map_sync_state,
            )
            .optional()
            .map_err(AppError::from)
        })
    }

    pub fn list_sync_states(&self) -> AppResult<Vec<SyncStateRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT account_id, consecutive_failures, next_retry_at, last_duration_ms, last_http_status, last_message FROM sync_state",
            )?;
            let rows = stmt.query_map([], map_sync_state)?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn upsert_sync_state(&self, rec: &SyncStateRecord) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO sync_state (account_id, consecutive_failures, next_retry_at, last_duration_ms, last_http_status, last_message)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(account_id) DO UPDATE SET
                    consecutive_failures = excluded.consecutive_failures,
                    next_retry_at = excluded.next_retry_at,
                    last_duration_ms = excluded.last_duration_ms,
                    last_http_status = excluded.last_http_status,
                    last_message = excluded.last_message",
                params![
                    rec.account_id,
                    rec.consecutive_failures,
                    rec.next_retry_at,
                    rec.last_duration_ms,
                    rec.last_http_status,
                    rec.last_message
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_account_sync_status(
        &self,
        account_id: &str,
        connection_status: &str,
        last_sync_at: i64,
        last_verified_at: Option<i64>,
        last_error_code: Option<&str>,
    ) -> AppResult<()> {
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE accounts
                 SET connection_status = ?1,
                     last_sync_at = ?2,
                     last_verified_at = COALESCE(?3, last_verified_at),
                     last_error_code = ?4,
                     updated_at = ?5
                 WHERE id = ?6",
                params![
                    connection_status,
                    last_sync_at,
                    last_verified_at,
                    last_error_code,
                    now,
                    account_id
                ],
            )?;
            Ok(())
        })
    }

    pub fn get_quotas_for_account(&self, account_id: &str) -> AppResult<Vec<QuotaBucket>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, account_id, bucket_key, label, category, window_type, model_id, unit,
                        limit_value, used_value, remaining_value, remaining_percent, reset_at, data_status, updated_at
                 FROM quota_buckets WHERE account_id = ?1 ORDER BY updated_at DESC",
            )?;
            let rows = stmt.query_map([account_id], map_quota_bucket)?;
            let mut out = Vec::new();
            for item in rows {
                out.push(item?);
            }
            Ok(out)
        })
    }

    pub fn get_subscription_for_account(&self, account_id: &str) -> AppResult<Option<Subscription>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, account_id, plan_name, billing_cycle, price_amount, currency, renewal_date, auto_renew, notes, updated_at
                 FROM subscriptions WHERE account_id = ?1",
                [account_id],
                |row| {
                    Ok(Subscription {
                        id: row.get(0)?,
                        account_id: row.get(1)?,
                        plan_name: row.get(2)?,
                        billing_cycle: row.get(3)?,
                        price_amount: row.get(4)?,
                        currency: row.get(5)?,
                        renewal_date: row.get(6)?,
                        auto_renew: row.get::<_, i64>(7)? != 0,
                        notes: row.get(8)?,
                        updated_at: row.get(9)?,
                    })
                },
            )
            .optional()
            .map_err(AppError::from)
        })
    }

    /// Inserts notification only if `dedup_key` has never been emitted before.
    pub fn insert_notification_if_new(
        &self,
        account_id: &str,
        event_type: &str,
        dedup_key: &str,
        title: &str,
        body: &str,
    ) -> AppResult<bool> {
        let now = Utc::now().timestamp();
        self.with_conn(|conn| {
            let affected = conn.execute(
                "INSERT OR IGNORE INTO notification_history (account_id, event_type, dedup_key, title, body, is_read, sent_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                params![account_id, event_type, dedup_key, title, body, now],
            )?;
            Ok(affected > 0)
        })
    }

    pub fn mark_all_notifications_read(&self) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute("UPDATE notification_history SET is_read = 1 WHERE is_read = 0", [])?;
            Ok(())
        })
    }
}

fn map_sync_state(row: &Row<'_>) -> rusqlite::Result<SyncStateRecord> {
    Ok(SyncStateRecord {
        account_id: row.get(0)?,
        consecutive_failures: row.get(1)?,
        next_retry_at: row.get(2)?,
        last_duration_ms: row.get(3)?,
        last_http_status: row.get(4)?,
        last_message: row.get(5)?,
    })
}

fn map_account(row: &Row<'_>) -> rusqlite::Result<Account> {
    let mode_str: String = row.get(4)?;
    let auth_str: String = row.get(5)?;
    Ok(Account {
        id: row.get(0)?,
        provider_id: row.get(1)?,
        display_name: row.get(2)?,
        account_identifier: row.get(3)?,
        account_mode: AccountMode::parse(&mode_str),
        auth_method: AuthMethod::parse(&auth_str),
        credential_ref: row.get(6)?,
        region: row.get(7)?,
        group_id: row.get(8)?,
        sort_order: row.get(9)?,
        is_enabled: row.get::<_, i64>(10)? != 0,
        show_in_widget: row.get::<_, i64>(11)? != 0,
        connection_status: row.get(12)?,
        last_sync_at: row.get(13)?,
        last_verified_at: row.get(14)?,
        last_error_code: row.get(15)?,
        config_json: row.get(16)?,
        created_at: row.get(17)?,
        updated_at: row.get(18)?,
    })
}

fn map_quota_bucket(row: &Row<'_>) -> rusqlite::Result<QuotaBucket> {
    let cat_str: String = row.get(4)?;
    let win_str: String = row.get(5)?;
    let unit_str: String = row.get(7)?;
    let rem_pct: Option<f64> = row.get(11)?;
    let status_str: String = row.get(13)?;
    let data_status = DataStatus::parse(&status_str);
    Ok(QuotaBucket {
        id: row.get(0)?,
        account_id: row.get(1)?,
        bucket_key: row.get(2)?,
        label: row.get(3)?,
        category: QuotaCategory::parse(&cat_str),
        window_type: WindowType::parse(&win_str),
        model_id: row.get(6)?,
        unit: QuotaUnit::parse(&unit_str),
        limit_value: row.get(8)?,
        used_value: row.get(9)?,
        remaining_value: row.get(10)?,
        remaining_percent: rem_pct,
        health_level: classify_health_level(rem_pct, data_status),
        reset_at: row.get(12)?,
        data_status,
        updated_at: row.get(14)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quota::HealthLevel;

    #[test]
    fn migration_crud_and_cascade_delete_work() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let rules = db.list_notification_rules().expect("list rules");
        assert_eq!(rules.len(), 7);

        let group = db.create_group("Work").expect("create group");
        let acc = db
            .insert_account(
                "acc-1".into(),
                &CreateAccountInput {
                    provider_id: "openai_chatgpt".into(),
                    display_name: "ChatGPT Şirket".into(),
                    account_identifier: Some("dev@company.com".into()),
                    account_mode: AccountMode::Subscription,
                    auth_method: AuthMethod::Manual,
                    secret: None,
                    region: None,
                    group_id: Some(group.id.clone()),
                    show_in_widget: Some(true),
                    config_json: None,
                    subscription: None,
                    initial_quota: None,
                },
                None,
                "manual_only",
            )
            .expect("insert account");

        db.upsert_subscription(
            &acc.id,
            &UpsertSubscriptionInput {
                account_id: None,
                plan_name: "Team".into(),
                billing_cycle: "monthly".into(),
                price_amount: 30.0,
                currency: "USD".into(),
                renewal_date: None,
                auto_renew: true,
                notes: None,
            },
        )
        .expect("upsert subscription");

        let bucket = db
            .upsert_quota_bucket(
                &acc.id,
                &UpsertQuotaInput {
                    account_id: None,
                    bucket_key: "five_hour".into(),
                    label: "5 Saatlik Limit".into(),
                    category: QuotaCategory::SubscriptionQuota,
                    window_type: WindowType::FiveHour,
                    model_id: None,
                    unit: QuotaUnit::Messages,
                    limit_value: Some(100.0),
                    used_value: Some(35.0),
                    remaining_value: None,
                    remaining_percent: None,
                    reset_at: None,
                    data_status: DataStatus::Manual,
                },
            )
            .expect("upsert quota bucket");

        assert_eq!(bucket.remaining_value, Some(65.0));
        assert_eq!(bucket.remaining_percent, Some(65.0));
        assert_eq!(bucket.health_level, HealthLevel::Healthy);
        assert_eq!(
            db.list_usage_snapshots(0).expect("snapshots").len(),
            1
        );

        db.delete_account(&acc.id).expect("delete account");
        assert!(db.list_quota_buckets().expect("buckets").is_empty());
        assert!(db.list_subscriptions().expect("subs").is_empty());
        assert!(db.list_usage_snapshots(0).expect("snapshots").is_empty());
    }

    #[test]
    fn notification_dedup_and_sync_state_work() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let acc = db
            .insert_account(
                "acc-dedup".into(),
                &CreateAccountInput {
                    provider_id: "deepseek".into(),
                    display_name: "DeepSeek Dev".into(),
                    account_identifier: None,
                    account_mode: AccountMode::Api,
                    auth_method: AuthMethod::ApiKey,
                    secret: None,
                    region: None,
                    group_id: None,
                    show_in_widget: Some(true),
                    config_json: None,
                    subscription: None,
                    initial_quota: None,
                },
                Some("account:acc-dedup".into()),
                "disconnected",
            )
            .expect("insert account");

        assert!(db
            .insert_notification_if_new(
                &acc.id,
                "api_balance_low",
                "acc-dedup:balance:low:100",
                "Low balance",
                "Balance below $5"
            )
            .expect("first insert"));
        assert!(!db
            .insert_notification_if_new(
                &acc.id,
                "api_balance_low",
                "acc-dedup:balance:low:100",
                "Low balance",
                "Balance below $5"
            )
            .expect("duplicate suppressed"));

        db.upsert_sync_state(&SyncStateRecord {
            account_id: acc.id.clone(),
            consecutive_failures: 2,
            next_retry_at: Some(999999),
            last_duration_ms: Some(120),
            last_http_status: Some(429),
            last_message: Some("Rate limited".into()),
        })
        .expect("upsert sync state");
        let st = db
            .get_sync_state(&acc.id)
            .expect("get sync state")
            .expect("exists");
        assert_eq!(st.consecutive_failures, 2);
        assert_eq!(st.last_http_status, Some(429));
    }
}
