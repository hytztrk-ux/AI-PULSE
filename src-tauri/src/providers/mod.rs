pub mod adapters_extended;
pub mod adapters_mvp;
pub mod registry;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

use crate::core::logging::redact_secrets;
use crate::db::models::{Account, RecordApiSpendInput, UpsertQuotaInput};
use crate::quota::{DataStatus, QuotaCategory, QuotaUnit, WindowType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    ApiKey,
    AdminKey,
    Oauth,
    CliLocal,
    Session,
    Manual,
}

impl AuthMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ApiKey => "api_key",
            Self::AdminKey => "admin_key",
            Self::Oauth => "oauth",
            Self::CliLocal => "cli_local",
            Self::Session => "session",
            Self::Manual => "manual",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "api_key" => Self::ApiKey,
            "admin_key" => Self::AdminKey,
            "oauth" => Self::Oauth,
            "cli_local" => Self::CliLocal,
            "session" => Self::Session,
            _ => Self::Manual,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountMode {
    Subscription,
    Api,
    Hybrid,
}

impl AccountMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Subscription => "subscription",
            Self::Api => "api",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "api" => Self::Api,
            "hybrid" => Self::Hybrid,
            _ => Self::Subscription,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationTier {
    OfficialUsageApi,
    OfficialOauth,
    OfficialCliLocal,
    ManualOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderMetadata {
    pub id: String,
    pub display_name: String,
    pub short_name: String,
    pub category_label: String,
    pub supported_modes: Vec<AccountMode>,
    pub supported_auth: Vec<AuthMethod>,
    pub supported_windows: Vec<WindowType>,
    pub supported_categories: Vec<QuotaCategory>,
    pub supported_units: Vec<QuotaUnit>,
    pub integration_tier: IntegrationTier,
    pub regions: Vec<String>,
    pub live_sync_ready: bool,
    pub official_docs_url: String,
    pub capability_note_tr: String,
    pub capability_note_en: String,
}

pub struct AdapterSyncContext {
    pub account: Account,
    pub secret: Option<Zeroizing<String>>,
    pub cli_local_opt_in: bool,
    pub http: reqwest::Client,
}

#[derive(Debug, Clone)]
pub struct AdapterSyncOutput {
    pub connection_status: String,
    pub data_status: DataStatus,
    pub buckets: Vec<UpsertQuotaInput>,
    pub spend_records: Vec<RecordApiSpendInput>,
    pub http_status: Option<u16>,
    pub message: Option<String>,
}

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("HTTP {0}: {1}")]
    AuthFailed(u16, String),
    #[error("Rate limited (retry_after={0:?}): {1}")]
    RateLimited(Option<u64>, String),
    #[error("Network error: {0}")]
    Network(String),
    #[error("Unavailable: {0}")]
    Unavailable(String),
}

impl AdapterError {
    pub fn http_status(&self) -> Option<u16> {
        match self {
            Self::AuthFailed(code, _) => Some(*code),
            Self::RateLimited(_, _) => Some(429),
            _ => None,
        }
    }

    pub fn safe_message(&self) -> String {
        let msg = redact_secrets(&self.to_string());
        msg.chars().take(240).collect()
    }
}

pub fn parse_config_field(config_json: &str, key: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(config_json).ok()?;
    v.get(key)
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

pub fn classify_http_failure(status: reqwest::StatusCode, retry_after: Option<u64>, body: &str) -> AdapterError {
    let safe_body: String = redact_secrets(body).chars().take(160).collect();
    let code = status.as_u16();
    if code == 429 {
        AdapterError::RateLimited(retry_after, safe_body)
    } else if code == 401 || code == 403 {
        AdapterError::AuthFailed(code, format!("Unauthorized ({code}): {safe_body}"))
    } else if status.is_server_error() {
        AdapterError::Network(format!("Upstream {code}: {safe_body}"))
    } else {
        AdapterError::Unavailable(format!("HTTP {code}: {safe_body}"))
    }
}

pub fn parse_retry_after_header(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
}

#[async_trait]
pub trait ProviderAdapter: Send + Sync {
    fn metadata(&self) -> ProviderMetadata;

    fn validate_input(
        &self,
        auth_method: AuthMethod,
        has_secret: bool,
        _region: Option<&str>,
    ) -> Result<(), String> {
        let meta = self.metadata();
        if !meta.supported_auth.contains(&auth_method) {
            return Err(format!(
                "{} does not support {:?} authentication",
                meta.display_name, auth_method
            ));
        }
        if matches!(
            auth_method,
            AuthMethod::ApiKey | AuthMethod::AdminKey | AuthMethod::Oauth
        ) && !has_secret
        {
            return Err("API/Admin key cannot be empty for this connection method".into());
        }
        Ok(())
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError>;
}
