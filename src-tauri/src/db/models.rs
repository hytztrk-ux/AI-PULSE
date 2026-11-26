use serde::{Deserialize, Serialize};

use crate::providers::{AccountMode, AuthMethod};
use crate::quota::{DataStatus, HealthLevel, QuotaCategory, QuotaUnit, WindowType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountGroup {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub provider_id: String,
    pub display_name: String,
    pub account_identifier: Option<String>,
    pub account_mode: AccountMode,
    pub auth_method: AuthMethod,
    pub credential_ref: Option<String>,
    pub region: Option<String>,
    pub group_id: Option<String>,
    pub sort_order: i64,
    pub is_enabled: bool,
    pub show_in_widget: bool,
    pub connection_status: String,
    pub last_sync_at: Option<i64>,
    pub last_verified_at: Option<i64>,
    pub last_error_code: Option<String>,
    pub config_json: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub account_id: String,
    pub plan_name: String,
    pub billing_cycle: String,
    pub price_amount: f64,
    pub currency: String,
    pub renewal_date: Option<i64>,
    pub auto_renew: bool,
    pub notes: Option<String>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaBucket {
    pub id: String,
    pub account_id: String,
    pub bucket_key: String,
    pub label: String,
    pub category: QuotaCategory,
    pub window_type: WindowType,
    pub model_id: Option<String>,
    pub unit: QuotaUnit,
    pub limit_value: Option<f64>,
    pub used_value: Option<f64>,
    pub remaining_value: Option<f64>,
    pub remaining_percent: Option<f64>,
    pub health_level: HealthLevel,
    pub reset_at: Option<i64>,
    pub data_status: DataStatus,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSnapshot {
    pub id: i64,
    pub account_id: String,
    pub bucket_key: String,
    pub category: String,
    pub model_id: Option<String>,
    pub unit: String,
    pub used_value: Option<f64>,
    pub remaining_value: Option<f64>,
    pub remaining_percent: Option<f64>,
    pub data_status: String,
    pub recorded_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSpendRecord {
    pub id: i64,
    pub account_id: String,
    pub period_start: i64,
    pub period_end: i64,
    pub model_id: Option<String>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub cached_tokens: Option<i64>,
    pub request_count: Option<i64>,
    pub spend_amount: Option<f64>,
    pub balance_remaining: Option<f64>,
    pub currency: String,
    pub data_status: String,
    pub recorded_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRule {
    pub id: String,
    pub account_id: Option<String>,
    pub event_type: String,
    pub threshold_value: Option<f64>,
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationHistoryItem {
    pub id: i64,
    pub account_id: String,
    pub event_type: String,
    pub dedup_key: String,
    pub title: String,
    pub body: String,
    pub is_read: bool,
    pub sent_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAccountInput {
    pub provider_id: String,
    pub display_name: String,
    pub account_identifier: Option<String>,
    pub account_mode: AccountMode,
    pub auth_method: AuthMethod,
    pub secret: Option<String>,
    pub region: Option<String>,
    pub group_id: Option<String>,
    pub show_in_widget: Option<bool>,
    pub config_json: Option<String>,
    pub subscription: Option<UpsertSubscriptionInput>,
    pub initial_quota: Option<UpsertQuotaInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAccountInput {
    pub id: String,
    pub display_name: Option<String>,
    pub account_identifier: Option<String>,
    pub region: Option<String>,
    pub group_id: Option<String>,
    pub is_enabled: Option<bool>,
    pub show_in_widget: Option<bool>,
    pub secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertSubscriptionInput {
    pub account_id: Option<String>,
    pub plan_name: String,
    pub billing_cycle: String,
    pub price_amount: f64,
    pub currency: String,
    pub renewal_date: Option<i64>,
    pub auto_renew: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertQuotaInput {
    pub account_id: Option<String>,
    pub bucket_key: String,
    pub label: String,
    pub category: QuotaCategory,
    pub window_type: WindowType,
    pub model_id: Option<String>,
    pub unit: QuotaUnit,
    pub limit_value: Option<f64>,
    pub used_value: Option<f64>,
    pub remaining_value: Option<f64>,
    pub remaining_percent: Option<f64>,
    pub reset_at: Option<i64>,
    pub data_status: DataStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordApiSpendInput {
    pub account_id: String,
    pub period_start: i64,
    pub period_end: i64,
    pub model_id: Option<String>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub cached_tokens: Option<i64>,
    pub request_count: Option<i64>,
    pub spend_amount: Option<f64>,
    pub balance_remaining: Option<f64>,
    pub currency: String,
    pub data_status: DataStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStateRecord {
    pub account_id: String,
    pub consecutive_failures: i64,
    pub next_retry_at: Option<i64>,
    pub last_duration_ms: Option<i64>,
    pub last_http_status: Option<i64>,
    pub last_message: Option<String>,
}
