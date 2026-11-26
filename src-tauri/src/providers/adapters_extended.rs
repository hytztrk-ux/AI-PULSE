use async_trait::async_trait;
use chrono::Utc;
use serde_json::Value;

use crate::db::models::{RecordApiSpendInput, UpsertQuotaInput};
use crate::quota::{DataStatus, QuotaCategory, QuotaUnit, WindowType};

use super::{
    classify_http_failure, parse_config_field, parse_retry_after_header, AccountMode,
    AdapterError, AdapterSyncContext, AdapterSyncOutput, AuthMethod, IntegrationTier,
    ProviderAdapter, ProviderMetadata,
};

fn manual_passthrough() -> AdapterSyncOutput {
    AdapterSyncOutput {
        connection_status: "manual_only".into(),
        data_status: DataStatus::Manual,
        buckets: vec![],
        spend_records: vec![],
        http_status: None,
        message: None,
    }
}

fn require_secret(ctx: &AdapterSyncContext) -> Result<&str, AdapterError> {
    ctx.secret
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AdapterError::AuthFailed(401, "Missing API/Admin key".into()))
}

async fn request_json(
    builder: reqwest::RequestBuilder,
) -> Result<(u16, Value), AdapterError> {
    let resp = builder
        .send()
        .await
        .map_err(|e| AdapterError::Network(e.without_url().to_string()))?;
    let status = resp.status();
    let retry_after = parse_retry_after_header(resp.headers());
    let text = resp
        .text()
        .await
        .map_err(|e| AdapterError::Network(e.without_url().to_string()))?;
    if !status.is_success() {
        return Err(classify_http_failure(status, retry_after, &text));
    }
    let val: Value = serde_json::from_str(&text)
        .map_err(|e| AdapterError::Unavailable(format!("Invalid JSON response: {e}")))?;
    Ok((status.as_u16(), val))
}

// ---------- Parsers for all 10 extended providers ----------

pub fn parse_deepseek_balance_json(val: &Value, account_id: &str) -> (Vec<UpsertQuotaInput>, Vec<RecordApiSpendInput>) {
    let mut buckets = Vec::new();
    let mut records = Vec::new();
    let now = Utc::now().timestamp();
    if let Some(infos) = val.get("balance_infos").and_then(|b| b.as_array()) {
        for info in infos {
            let cur = info.get("currency").and_then(|c| c.as_str()).unwrap_or("USD").to_uppercase();
            let total = info
                .get("total_balance")
                .and_then(|x| x.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| x.as_f64()));
            let unit = match cur.as_str() {
                "CNY" => QuotaUnit::Cny,
                "EUR" => QuotaUnit::Eur,
                _ => QuotaUnit::Usd,
            };
            if let Some(bal) = total {
                buckets.push(UpsertQuotaInput {
                    account_id: None,
                    bucket_key: format!("deepseek_balance_{}", cur.to_lowercase()),
                    label: format!("DeepSeek Bakiye ({cur})"),
                    category: QuotaCategory::ApiBalance,
                    window_type: WindowType::Lifetime,
                    model_id: None,
                    unit,
                    limit_value: None,
                    used_value: None,
                    remaining_value: Some(bal),
                    remaining_percent: Some(if bal > 0.0 { 100.0 } else { 0.0 }),
                    reset_at: None,
                    data_status: DataStatus::Verified,
                });
                records.push(RecordApiSpendInput {
                    account_id: account_id.to_string(),
                    period_start: now,
                    period_end: now,
                    model_id: None,
                    input_tokens: None,
                    output_tokens: None,
                    cached_tokens: None,
                    request_count: None,
                    spend_amount: None,
                    balance_remaining: Some(bal),
                    currency: cur,
                    data_status: DataStatus::Verified,
                });
            }
        }
    }
    (buckets, records)
}

pub fn parse_openrouter_key_json(val: &Value, account_id: &str) -> (Vec<UpsertQuotaInput>, Vec<RecordApiSpendInput>) {
    let d = val.get("data").unwrap_or(val);
    let limit = d.get("limit").and_then(|x| x.as_f64());
    let limit_remaining = d.get("limit_remaining").and_then(|x| x.as_f64());
    let usage = d.get("usage").and_then(|x| x.as_f64());
    let usage_daily = d.get("usage_daily").and_then(|x| x.as_f64());
    let usage_monthly = d.get("usage_monthly").and_then(|x| x.as_f64());
    let reset_kind = d.get("limit_reset").and_then(|x| x.as_str()).unwrap_or("monthly");
    let win = match reset_kind {
        "daily" => WindowType::Daily,
        "weekly" => WindowType::Weekly,
        "monthly" => WindowType::Monthly,
        _ => WindowType::Lifetime,
    };

    let mut buckets = Vec::new();
    let mut records = Vec::new();
    if limit.is_some() || limit_remaining.is_some() {
        buckets.push(UpsertQuotaInput {
            account_id: None,
            bucket_key: "openrouter_key_limit".into(),
            label: "OpenRouter Key Limiti".into(),
            category: QuotaCategory::ApiBalance,
            window_type: win,
            model_id: None,
            unit: QuotaUnit::Usd,
            limit_value: limit,
            used_value: usage,
            remaining_value: limit_remaining,
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
    }
    if let Some(daily) = usage_daily {
        buckets.push(UpsertQuotaInput {
            account_id: None,
            bucket_key: "openrouter_daily_spend".into(),
            label: "OpenRouter Günlük".into(),
            category: QuotaCategory::ApiSpendLimit,
            window_type: WindowType::Daily,
            model_id: None,
            unit: QuotaUnit::Usd,
            limit_value: None,
            used_value: Some(daily),
            remaining_value: None,
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
    }
    let now = Utc::now().timestamp();
    if usage_monthly.is_some() || limit_remaining.is_some() {
        records.push(RecordApiSpendInput {
            account_id: account_id.to_string(),
            period_start: now - 30 * 86400,
            period_end: now,
            model_id: None,
            input_tokens: None,
            output_tokens: None,
            cached_tokens: None,
            request_count: None,
            spend_amount: usage_monthly.or(usage),
            balance_remaining: limit_remaining,
            currency: "USD".into(),
            data_status: DataStatus::Verified,
        });
    }
    (buckets, records)
}

pub fn parse_openrouter_credits_json(val: &Value, account_id: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let d = val.get("data").unwrap_or(val);
    let total = d.get("total_credits").and_then(|x| x.as_f64());
    let used = d.get("total_usage").and_then(|x| x.as_f64());
    let (Some(tot), Some(u)) = (total, used) else {
        return (None, None);
    };
    let rem = (tot - u).max(0.0);
    let now = Utc::now().timestamp();
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "openrouter_total_credits".into(),
        label: "OpenRouter Kredi Bakiyesi".into(),
        category: QuotaCategory::ApiBalance,
        window_type: WindowType::Lifetime,
        model_id: None,
        unit: QuotaUnit::Usd,
        limit_value: Some(tot),
        used_value: Some(u),
        remaining_value: Some(rem),
        remaining_percent: None,
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let rec = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: Some(u),
        balance_remaining: Some(rem),
        currency: "USD".into(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(rec))
}

pub fn parse_kimi_balance_json(val: &Value, account_id: &str, currency: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let d = val.get("data").unwrap_or(val);
    let bal = d.get("available_balance").and_then(|x| x.as_f64());
    let Some(avail) = bal else {
        return (None, None);
    };
    let now = Utc::now().timestamp();
    let unit = if currency == "CNY" { QuotaUnit::Cny } else { QuotaUnit::Usd };
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "kimi_balance".into(),
        label: format!("Kimi Bakiye ({currency})"),
        category: QuotaCategory::ApiBalance,
        window_type: WindowType::Lifetime,
        model_id: None,
        unit,
        limit_value: None,
        used_value: None,
        remaining_value: Some(avail),
        remaining_percent: Some(if avail > 0.0 { 100.0 } else { 0.0 }),
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let r = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: None,
        balance_remaining: Some(avail),
        currency: currency.to_string(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(r))
}

pub fn parse_github_copilot_json(val: &Value) -> Option<UpsertQuotaInput> {
    let seats = val
        .get("seat_breakdown")
        .and_then(|s| s.get("total"))
        .and_then(|x| x.as_f64());
    let credits = val
        .get("ai_credits_used")
        .or_else(|| val.get("total_credits_used"))
        .and_then(|x| x.as_f64());
    let limit = val.get("ai_credits_limit").and_then(|x| x.as_f64());

    if let Some(used) = credits {
        return Some(UpsertQuotaInput {
            account_id: None,
            bucket_key: "copilot_org_ai_credits".into(),
            label: "Copilot Org AI Credits".into(),
            category: QuotaCategory::SubscriptionQuota,
            window_type: WindowType::Monthly,
            model_id: None,
            unit: QuotaUnit::Credits,
            limit_value: limit,
            used_value: Some(used),
            remaining_value: limit.map(|l| (l - used).max(0.0)),
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
    }
    seats.map(|total| UpsertQuotaInput {
        account_id: None,
        bucket_key: "copilot_org_seats".into(),
        label: "Copilot Org Koltuklar".into(),
        category: QuotaCategory::SubscriptionQuota,
        window_type: WindowType::Monthly,
        model_id: None,
        unit: QuotaUnit::Requests,
        limit_value: Some(total),
        used_value: val
            .get("seat_breakdown")
            .and_then(|s| s.get("active_this_cycle"))
            .and_then(|x| x.as_f64()),
        remaining_value: None,
        remaining_percent: None,
        reset_at: None,
        data_status: DataStatus::Verified,
    })
}

pub fn parse_cursor_spend_json(val: &Value, account_id: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let members = val.get("teamMemberSpend").and_then(|m| m.as_array());
    let Some(arr) = members else {
        return (None, None);
    };
    let mut total_cents = 0.0;
    for m in arr {
        total_cents += m.get("spendCents").and_then(|x| x.as_f64()).unwrap_or(0.0);
    }
    let usd = (total_cents / 100.0 * 100.0).round() / 100.0;
    let now = Utc::now().timestamp();
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "cursor_team_spend".into(),
        label: "Cursor Team Harcama".into(),
        category: QuotaCategory::ApiSpendLimit,
        window_type: WindowType::Monthly,
        model_id: None,
        unit: QuotaUnit::Usd,
        limit_value: None,
        used_value: Some(usd),
        remaining_value: None,
        remaining_percent: None,
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let rec = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now - 30 * 86400,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: Some(usd),
        balance_remaining: None,
        currency: "USD".into(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(rec))
}

pub fn parse_windsurf_credits_json(val: &Value) -> Option<UpsertQuotaInput> {
    let rem = val
        .get("remainingCredits")
        .or_else(|| val.get("remaining_credits"))
        .or_else(|| val.get("creditBalance"))
        .and_then(|x| x.as_f64())?;
    let total = val
        .get("totalCredits")
        .or_else(|| val.get("total_credits"))
        .and_then(|x| x.as_f64());
    Some(UpsertQuotaInput {
        account_id: None,
        bucket_key: "windsurf_team_credits".into(),
        label: "Windsurf Team Kredi".into(),
        category: QuotaCategory::ApiBalance,
        window_type: WindowType::Monthly,
        model_id: None,
        unit: QuotaUnit::Credits,
        limit_value: total,
        used_value: total.map(|t| (t - rem).max(0.0)),
        remaining_value: Some(rem),
        remaining_percent: None,
        reset_at: None,
        data_status: DataStatus::Verified,
    })
}

pub fn parse_xai_billing_json(val: &Value, account_id: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let bal = val
        .get("remainingBalance")
        .or_else(|| val.get("prepaidCreditsRemaining"))
        .or_else(|| val.get("balance"))
        .and_then(|x| x.as_f64());
    let Some(rem) = bal else {
        return (None, None);
    };
    let now = Utc::now().timestamp();
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "xai_balance".into(),
        label: "xAI Grok Bakiye".into(),
        category: QuotaCategory::ApiBalance,
        window_type: WindowType::Lifetime,
        model_id: None,
        unit: QuotaUnit::Usd,
        limit_value: None,
        used_value: None,
        remaining_value: Some(rem),
        remaining_percent: Some(if rem > 0.0 { 100.0 } else { 0.0 }),
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let r = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: None,
        balance_remaining: Some(rem),
        currency: "USD".into(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(r))
}

pub fn parse_mistral_usage_json(val: &Value, account_id: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let total_cost = val
        .get("total_cost")
        .or_else(|| val.get("cost"))
        .and_then(|x| x.as_f64());
    let total_tokens = val
        .get("total_tokens")
        .and_then(|x| x.as_i64());
    if total_cost.is_none() && total_tokens.is_none() {
        return (None, None);
    }
    let now = Utc::now().timestamp();
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "mistral_monthly_usage".into(),
        label: "Mistral Aylık Kullanım".into(),
        category: QuotaCategory::ApiSpendLimit,
        window_type: WindowType::Monthly,
        model_id: None,
        unit: if total_cost.is_some() { QuotaUnit::Eur } else { QuotaUnit::Tokens },
        limit_value: None,
        used_value: total_cost.or_else(|| total_tokens.map(|t| t as f64)),
        remaining_value: None,
        remaining_percent: None,
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let r = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now - 30 * 86400,
        period_end: now,
        model_id: None,
        input_tokens: total_tokens,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: total_cost,
        balance_remaining: None,
        currency: "EUR".into(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(r))
}

pub fn parse_perplexity_usage_json(val: &Value, account_id: &str) -> (Option<UpsertQuotaInput>, Option<RecordApiSpendInput>) {
    let remaining = val
        .get("credits_remaining")
        .or_else(|| val.get("balance"))
        .and_then(|x| x.as_f64());
    let used = val
        .get("credits_used")
        .or_else(|| val.get("total_cost"))
        .and_then(|x| x.as_f64());
    if remaining.is_none() && used.is_none() {
        return (None, None);
    }
    let now = Utc::now().timestamp();
    let b = UpsertQuotaInput {
        account_id: None,
        bucket_key: "perplexity_credits".into(),
        label: "Perplexity Kredi".into(),
        category: QuotaCategory::ApiBalance,
        window_type: WindowType::Monthly,
        model_id: None,
        unit: QuotaUnit::Usd,
        limit_value: None,
        used_value: used,
        remaining_value: remaining,
        remaining_percent: remaining.map(|r| if r > 0.0 { 100.0 } else { 0.0 }),
        reset_at: None,
        data_status: DataStatus::Verified,
    };
    let r = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now - 30 * 86400,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: used,
        balance_remaining: remaining,
        currency: "USD".into(),
        data_status: DataStatus::Verified,
    };
    (Some(b), Some(r))
}

// ---------- Concrete Extended Adapters ----------

pub struct DeepSeekAdapter;
#[async_trait]
impl ProviderAdapter for DeepSeekAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "deepseek".into(),
            display_name: "DeepSeek".into(),
            short_name: "DeepSeek".into(),
            category_label: "Developer API".into(),
            supported_modes: vec![AccountMode::Api],
            supported_auth: vec![AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Lifetime],
            supported_categories: vec![QuotaCategory::ApiBalance],
            supported_units: vec![QuotaUnit::Usd, QuotaUnit::Cny],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://api-docs.deepseek.com/api/get-user-balance".into(),
            capability_note_tr: "Resmî GET /user/balance uç noktasıyla toplam, hediye ve yüklenen API bakiyesini doğrular.".into(),
            capability_note_en: "Verifies total, granted, and topped-up API balances via GET /user/balance.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let (code, val) = request_json(
            ctx.http
                .get("https://api.deepseek.com/user/balance")
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (buckets, spend_records) = parse_deepseek_balance_json(&val, &ctx.account.id);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Verified,
            buckets,
            spend_records,
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct OpenRouterAdapter;
#[async_trait]
impl ProviderAdapter for OpenRouterAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "openrouter".into(),
            display_name: "OpenRouter".into(),
            short_name: "OpenRouter".into(),
            category_label: "Model Router API".into(),
            supported_modes: vec![AccountMode::Api],
            supported_auth: vec![AuthMethod::ApiKey, AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Daily, WindowType::Weekly, WindowType::Monthly, WindowType::Lifetime],
            supported_categories: vec![QuotaCategory::ApiBalance, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Usd, QuotaUnit::Requests],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://openrouter.ai/docs".into(),
            capability_note_tr: "GET /api/v1/key ve GET /api/v1/credits ile kalan limit, günlük/aylık harcama ve toplam kredi bakiyesi doğrulanır.".into(),
            capability_note_en: "Verifies key limits, daily/monthly spend, and total credits via /api/v1/key and /api/v1/credits.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let mut buckets = Vec::new();
        let mut spend_records = Vec::new();

        let (code, key_val) = request_json(
            ctx.http
                .get("https://openrouter.ai/api/v1/key")
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (kb, kr) = parse_openrouter_key_json(&key_val, &ctx.account.id);
        buckets.extend(kb);
        spend_records.extend(kr);

        if ctx.account.auth_method == AuthMethod::AdminKey {
            if let Ok((_, cred_val)) = request_json(
                ctx.http
                    .get("https://openrouter.ai/api/v1/credits")
                    .header("Authorization", format!("Bearer {secret}")),
            )
            .await
            {
                let (cb, cr) = parse_openrouter_credits_json(&cred_val, &ctx.account.id);
                if let Some(b) = cb { buckets.push(b); }
                if let Some(r) = cr { spend_records.push(r); }
            }
        }

        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Verified,
            buckets,
            spend_records,
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct KimiMoonshotAdapter;
#[async_trait]
impl ProviderAdapter for KimiMoonshotAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "kimi_moonshot".into(),
            display_name: "Kimi (Moonshot AI)".into(),
            short_name: "Kimi".into(),
            category_label: "Developer API".into(),
            supported_modes: vec![AccountMode::Api],
            supported_auth: vec![AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Lifetime],
            supported_categories: vec![QuotaCategory::ApiBalance],
            supported_units: vec![QuotaUnit::Cny, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec!["moonshot.ai (Global)".into(), "moonshot.cn (China)".into()],
            live_sync_ready: true,
            official_docs_url: "https://platform.moonshot.cn/docs/api/balance".into(),
            capability_note_tr: "Resmî GET /v1/users/me/balance uç noktasıyla kullanılabilir bakiye durumunu çeker.".into(),
            capability_note_en: "Fetches available balance via GET /v1/users/me/balance.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let is_cn = ctx
            .account
            .region
            .as_deref()
            .map(|r| r.contains(".cn"))
            .unwrap_or(false);
        let (url, cur) = if is_cn {
            ("https://api.moonshot.cn/v1/users/me/balance", "CNY")
        } else {
            ("https://api.moonshot.ai/v1/users/me/balance", "USD")
        };
        let (code, val) = request_json(
            ctx.http
                .get(url)
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (b, r) = parse_kimi_balance_json(&val, &ctx.account.id, cur);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Verified,
            buckets: b.into_iter().collect(),
            spend_records: r.into_iter().collect(),
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct QwenDashScopeAdapter;
#[async_trait]
impl ProviderAdapter for QwenDashScopeAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "qwen_dashscope".into(),
            display_name: "Qwen (DashScope)".into(),
            short_name: "Qwen".into(),
            category_label: "Cloud API & Coding Plan".into(),
            supported_modes: vec![AccountMode::Api, AccountMode::Subscription],
            supported_auth: vec![AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Monthly, WindowType::Lifetime],
            supported_categories: vec![QuotaCategory::ApiBalance, QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Usd, QuotaUnit::Cny, QuotaUnit::Tokens],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec!["International".into(), "China (DashScope)".into()],
            live_sync_ready: true,
            official_docs_url: "https://www.alibabacloud.com/help/en/model-studio".into(),
            capability_note_tr: "DashScope API anahtarı bağlantısını doğrular; fatura bakiyesi için Alibaba Cloud konsolu veya manuel giriş kullanılır.".into(),
            capability_note_en: "Verifies DashScope API key connectivity; billing balances require Alibaba Cloud Console or manual entry.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let is_cn = ctx
            .account
            .region
            .as_deref()
            .map(|r| r.contains("China"))
            .unwrap_or(false);
        let url = if is_cn {
            "https://dashscope.aliyuncs.com/compatible-mode/v1/models"
        } else {
            "https://dashscope-intl.aliyuncs.com/compatible-mode/v1/models"
        };
        let (code, _) = request_json(
            ctx.http
                .get(url)
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Unavailable,
            buckets: vec![],
            spend_records: vec![],
            http_status: Some(code),
            message: Some("DashScope key verified; billing ledger requires Alibaba Cloud BSSOpenAPI".into()),
        })
    }
}

pub struct GitHubCopilotAdapter;
#[async_trait]
impl ProviderAdapter for GitHubCopilotAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "github_copilot".into(),
            display_name: "GitHub Copilot".into(),
            short_name: "Copilot".into(),
            category_label: "Coding Assistant".into(),
            supported_modes: vec![AccountMode::Subscription],
            supported_auth: vec![AuthMethod::Oauth, AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Requests, QuotaUnit::Credits],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.github.com/en/rest/copilot".into(),
            capability_note_tr: "Org/Enterprise için resmî Copilot & AI Credits REST API (org adı gerekir). Bireysel planlarda resmî API yoktur.".into(),
            capability_note_en: "Official REST API for Org/Enterprise AI Credits (requires org name). Individual plans have no public REST API.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let Some(org) = parse_config_field(&ctx.account.config_json, "org") else {
            return Err(AdapterError::Unavailable(
                "GitHub has no public personal Copilot quota REST API; provide org or use Manual mode".into(),
            ));
        };
        let credits_url = format!("https://api.github.com/orgs/{org}/settings/billing/ai-credits");
        let billing_url = format!("https://api.github.com/orgs/{org}/copilot/billing");

        let (code, val) = match request_json(
            ctx.http
                .get(&credits_url)
                .header("Authorization", format!("Bearer {secret}"))
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .header("User-Agent", "AI-Pulse/0.1.0"),
        )
        .await
        {
            Ok(res) => res,
            Err(AdapterError::AuthFailed(c, m)) => return Err(AdapterError::AuthFailed(c, m)),
            Err(_) => {
                request_json(
                    ctx.http
                        .get(&billing_url)
                        .header("Authorization", format!("Bearer {secret}"))
                        .header("Accept", "application/vnd.github+json")
                        .header("X-GitHub-Api-Version", "2022-11-28")
                        .header("User-Agent", "AI-Pulse/0.1.0"),
                )
                .await?
            }
        };

        let bucket = parse_github_copilot_json(&val);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if bucket.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: bucket.into_iter().collect(),
            spend_records: vec![],
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct CursorAdapter;
#[async_trait]
impl ProviderAdapter for CursorAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "cursor".into(),
            display_name: "Cursor".into(),
            short_name: "Cursor".into(),
            category_label: "AI IDE".into(),
            supported_modes: vec![AccountMode::Subscription],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Daily, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Requests, QuotaUnit::Usd, QuotaUnit::Tokens],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://cursor.com/docs/account/teams/admin-api".into(),
            capability_note_tr: "Team/Enterprise Admin API (/teams/spend). Bireysel Pro/Ultra planları manuel izlenir.".into(),
            capability_note_en: "Team/Enterprise Admin API (/teams/spend). Individual plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let (code, val) = request_json(
            ctx.http
                .post("https://api.cursor.com/teams/spend")
                .basic_auth(secret, Some(""))
                .json(&serde_json::json!({})),
        )
        .await?;
        let (b, r) = parse_cursor_spend_json(&val, &ctx.account.id);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if b.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: b.into_iter().collect(),
            spend_records: r.into_iter().collect(),
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct WindsurfAdapter;
#[async_trait]
impl ProviderAdapter for WindsurfAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "windsurf".into(),
            display_name: "Windsurf".into(),
            short_name: "Windsurf".into(),
            category_label: "AI IDE".into(),
            supported_modes: vec![AccountMode::Subscription],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiBalance],
            supported_units: vec![QuotaUnit::Credits],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.codeium.com/".into(),
            capability_note_tr: "Team Service Key ile /GetTeamCreditBalance. Bireysel Pro planları manuel takip edilir.".into(),
            capability_note_en: "Team Service Key queries /GetTeamCreditBalance. Individual Pro plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let (code, val) = request_json(
            ctx.http
                .post("https://server.codeium.com/api/v1/GetTeamCreditBalance")
                .json(&serde_json::json!({ "service_key": secret })),
        )
        .await?;
        let b = parse_windsurf_credits_json(&val);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if b.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: b.into_iter().collect(),
            spend_records: vec![],
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct XaiGrokAdapter;
#[async_trait]
impl ProviderAdapter for XaiGrokAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "xai_grok".into(),
            display_name: "xAI Grok".into(),
            short_name: "Grok".into(),
            category_label: "Assistant & API".into(),
            supported_modes: vec![AccountMode::Api, AccountMode::Subscription],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Monthly, WindowType::Lifetime],
            supported_categories: vec![QuotaCategory::ApiBalance, QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.x.ai/".into(),
            capability_note_tr: "Management API (/v1/billing/teams/{team_id}/billing-info) ile ön ödemeli API bakiyesi; SuperGrok abonelikleri manuel takip edilir.".into(),
            capability_note_en: "Prepaid API billing via Management API (requires team_id); SuperGrok plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let team_id = parse_config_field(&ctx.account.config_json, "team_id")
            .ok_or_else(|| AdapterError::Unavailable("xAI team_id required in account config".into()))?;
        let url = format!("https://management-api.x.ai/v1/billing/teams/{team_id}/billing-info");
        let (code, val) = request_json(
            ctx.http
                .get(&url)
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (b, r) = parse_xai_billing_json(&val, &ctx.account.id);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if b.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: b.into_iter().collect(),
            spend_records: r.into_iter().collect(),
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct MistralAiAdapter;
#[async_trait]
impl ProviderAdapter for MistralAiAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "mistral_ai".into(),
            display_name: "Mistral AI".into(),
            short_name: "Mistral".into(),
            category_label: "Assistant & API".into(),
            supported_modes: vec![AccountMode::Api, AccountMode::Subscription],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Monthly],
            supported_categories: vec![QuotaCategory::ApiSpendLimit, QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Eur, QuotaUnit::Usd, QuotaUnit::Tokens],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.mistral.ai/".into(),
            capability_note_tr: "Enterprise Admin API (/v1/admin/usage) ile aylık API kullanımı; standart hesaplar manuel izlenir.".into(),
            capability_note_en: "Enterprise Admin API (/v1/admin/usage) for monthly API usage; standard plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let now = Utc::now();
        let url = format!(
            "https://api.mistral.ai/v1/admin/usage?month={}&year={}",
            now.format("%m"),
            now.format("%Y")
        );
        let (code, val) = request_json(
            ctx.http
                .get(&url)
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (b, r) = parse_mistral_usage_json(&val, &ctx.account.id);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if b.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: b.into_iter().collect(),
            spend_records: r.into_iter().collect(),
            http_status: Some(code),
            message: None,
        })
    }
}

pub struct PerplexityAdapter;
#[async_trait]
impl ProviderAdapter for PerplexityAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "perplexity".into(),
            display_name: "Perplexity".into(),
            short_name: "Perplexity".into(),
            category_label: "Search AI & API".into(),
            supported_modes: vec![AccountMode::Api, AccountMode::Subscription],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Daily, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::ApiBalance, QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Usd, QuotaUnit::Requests],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.perplexity.ai/".into(),
            capability_note_tr: "Org Usage Analytics API ile zaman serisi kredi/sorgu takibi; Perplexity Pro bireysel abonelikleri manuel takip edilir.".into(),
            capability_note_en: "Org Usage Analytics API for credit/query metrics; Perplexity Pro consumer plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough());
        }
        let secret = require_secret(ctx)?;
        let (code, val) = request_json(
            ctx.http
                .get("https://api.perplexity.ai/v1/analytics/usage")
                .header("Authorization", format!("Bearer {secret}")),
        )
        .await?;
        let (b, r) = parse_perplexity_usage_json(&val, &ctx.account.id);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if b.is_some() { DataStatus::Verified } else { DataStatus::Unavailable },
            buckets: b.into_iter().collect(),
            spend_records: r.into_iter().collect(),
            http_status: Some(code),
            message: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deepseek_openrouter_and_kimi() {
        let ds = serde_json::json!({
            "is_available": true,
            "balance_infos": [{ "currency": "USD", "total_balance": "24.50", "granted_balance": "0.00", "topped_up_balance": "24.50" }]
        });
        let (db, dr) = parse_deepseek_balance_json(&ds, "a1");
        assert_eq!(db[0].remaining_value, Some(24.5));
        assert_eq!(dr[0].currency, "USD");

        let or_key = serde_json::json!({
            "data": { "limit": 50.0, "limit_remaining": 31.2, "usage": 18.8, "usage_daily": 1.4, "usage_monthly": 18.8, "limit_reset": "monthly" }
        });
        let (ob, _) = parse_openrouter_key_json(&or_key, "a2");
        assert_eq!(ob.len(), 2);
        assert_eq!(ob[0].remaining_value, Some(31.2));

        let or_cred = serde_json::json!({ "data": { "total_credits": 100.0, "total_usage": 25.0 } });
        let (cb, _) = parse_openrouter_credits_json(&or_cred, "a2");
        assert_eq!(cb.unwrap().remaining_value, Some(75.0));

        let kimi = serde_json::json!({ "data": { "available_balance": 42.75 } });
        let (kb, _) = parse_kimi_balance_json(&kimi, "a3", "CNY");
        assert_eq!(kb.unwrap().remaining_value, Some(42.75));
    }

    #[test]
    fn parses_copilot_cursor_windsurf_xai_mistral_perplexity() {
        let cop = serde_json::json!({ "ai_credits_used": 120.0, "ai_credits_limit": 500.0 });
        assert_eq!(parse_github_copilot_json(&cop).unwrap().remaining_value, Some(380.0));

        let cur = serde_json::json!({ "teamMemberSpend": [{ "spendCents": 1500 }, { "spendCents": 500 }] });
        assert_eq!(parse_cursor_spend_json(&cur, "c1").0.unwrap().used_value, Some(20.0));

        let ws = serde_json::json!({ "remainingCredits": 450.0, "totalCredits": 1000.0 });
        assert_eq!(parse_windsurf_credits_json(&ws).unwrap().used_value, Some(550.0));

        let xai = serde_json::json!({ "remainingBalance": 80.5 });
        assert_eq!(parse_xai_billing_json(&xai, "x1").0.unwrap().remaining_value, Some(80.5));

        let mis = serde_json::json!({ "total_cost": 14.2, "total_tokens": 90000 });
        assert_eq!(parse_mistral_usage_json(&mis, "m1").0.unwrap().used_value, Some(14.2));

        let pplx = serde_json::json!({ "credits_remaining": 9.5, "credits_used": 10.5 });
        assert_eq!(parse_perplexity_usage_json(&pplx, "p1").0.unwrap().remaining_value, Some(9.5));
    }
}
