use std::path::PathBuf;
use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use serde_json::Value;

use crate::db::models::{RecordApiSpendInput, UpsertQuotaInput};
use crate::quota::{DataStatus, QuotaCategory, QuotaUnit, WindowType};

use super::{
    classify_http_failure, parse_config_field, parse_retry_after_header, AccountMode,
    AdapterError, AdapterSyncContext, AdapterSyncOutput, AuthMethod, IntegrationTier,
    ProviderAdapter, ProviderMetadata,
};

fn manual_passthrough(msg: Option<&str>) -> AdapterSyncOutput {
    AdapterSyncOutput {
        connection_status: "manual_only".into(),
        data_status: DataStatus::Manual,
        buckets: vec![],
        spend_records: vec![],
        http_status: None,
        message: msg.map(ToString::to_string),
    }
}

fn require_secret(ctx: &AdapterSyncContext) -> Result<&str, AdapterError> {
    ctx.secret
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AdapterError::AuthFailed(401, "Missing API/Admin key in Credential Store".into()))
}

async fn get_json(
    http: &reqwest::Client,
    url: &str,
    headers: Vec<(&str, String)>,
) -> Result<(u16, Value), AdapterError> {
    let mut req = http.get(url);
    for (k, v) in headers {
        req = req.header(k, v);
    }
    let resp = req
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

// ---------- OpenAI Costs & Usage Parsers ----------
pub fn parse_openai_costs_json(val: &Value, account_id: &str) -> (Option<f64>, Option<RecordApiSpendInput>) {
    let Some(buckets) = val.get("data").and_then(|d| d.as_array()) else {
        return (None, None);
    };
    let mut total_usd = 0.0;
    let mut currency = "USD".to_string();
    let mut min_start = i64::MAX;
    let mut max_end = 0i64;
    for b in buckets {
        if let Some(s) = b.get("start_time").and_then(|x| x.as_i64()) {
            min_start = min_start.min(s);
        }
        if let Some(e) = b.get("end_time").and_then(|x| x.as_i64()) {
            max_end = max_end.max(e);
        }
        if let Some(results) = b.get("results").and_then(|r| r.as_array()) {
            for r in results {
                if let Some(amt) = r.get("amount").and_then(|a| a.get("value")).and_then(|v| v.as_f64()) {
                    total_usd += amt;
                }
                if let Some(cur) = r.get("amount").and_then(|a| a.get("currency")).and_then(|c| c.as_str()) {
                    currency = cur.to_uppercase();
                }
            }
        }
    }
    let now = Utc::now().timestamp();
    let rec = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: if min_start == i64::MAX { now - 30 * 86400 } else { min_start },
        period_end: if max_end == 0 { now } else { max_end },
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: Some((total_usd * 10000.0).round() / 10000.0),
        balance_remaining: None,
        currency,
        data_status: DataStatus::Verified,
    };
    (Some(total_usd), Some(rec))
}

pub fn parse_openai_usage_json(val: &Value) -> (i64, i64, i64, i64) {
    let mut input = 0i64;
    let mut output = 0i64;
    let mut cached = 0i64;
    let mut reqs = 0i64;
    if let Some(data) = val.get("data").and_then(|d| d.as_array()) {
        for b in data {
            if let Some(results) = b.get("results").and_then(|r| r.as_array()) {
                for r in results {
                    input += r.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
                    output += r.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
                    cached += r.get("input_cached_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
                    reqs += r.get("num_model_requests").and_then(|x| x.as_i64()).unwrap_or(0);
                }
            }
        }
    }
    (input, output, cached, reqs)
}

async fn sync_openai_admin(ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
    let secret = require_secret(ctx)?;
    let now = Utc::now().timestamp();
    let start_30d = now - 30 * 86400;
    let start_24h = now - 86400;

    let costs_url = format!(
        "https://api.openai.com/v1/organization/costs?start_time={start_30d}&bucket_width=1d&limit=30"
    );
    let (code, costs_val) = get_json(
        &ctx.http,
        &costs_url,
        vec![("Authorization", format!("Bearer {secret}"))],
    )
    .await?;

    let (spend_usd, spend_rec) = parse_openai_costs_json(&costs_val, &ctx.account.id);

    let usage_url = format!(
        "https://api.openai.com/v1/organization/usage/completions?start_time={start_24h}&bucket_width=1d&limit=7"
    );
    let mut spend_records = Vec::new();
    let mut buckets = Vec::new();

    if let Ok((_, usage_val)) = get_json(
        &ctx.http,
        &usage_url,
        vec![("Authorization", format!("Bearer {secret}"))],
    )
    .await
    {
        let (inp, out, cached, reqs) = parse_openai_usage_json(&usage_val);
        spend_records.push(RecordApiSpendInput {
            account_id: ctx.account.id.clone(),
            period_start: start_24h,
            period_end: now,
            model_id: Some("all-completions".into()),
            input_tokens: Some(inp),
            output_tokens: Some(out),
            cached_tokens: Some(cached),
            request_count: Some(reqs),
            spend_amount: spend_usd,
            balance_remaining: None,
            currency: "USD".into(),
            data_status: DataStatus::Verified,
        });
        buckets.push(UpsertQuotaInput {
            account_id: None,
            bucket_key: "openai_24h_tokens".into(),
            label: "OpenAI 24s Token".into(),
            category: QuotaCategory::ApiSpendLimit,
            window_type: WindowType::Daily,
            model_id: None,
            unit: QuotaUnit::Tokens,
            limit_value: None,
            used_value: Some((inp + out) as f64),
            remaining_value: None,
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
    } else if let Some(rec) = spend_rec {
        spend_records.push(rec);
    }

    if let Some(usd) = spend_usd {
        buckets.push(UpsertQuotaInput {
            account_id: None,
            bucket_key: "openai_30d_spend".into(),
            label: "OpenAI 30g Harcama".into(),
            category: QuotaCategory::ApiSpendLimit,
            window_type: WindowType::Monthly,
            model_id: None,
            unit: QuotaUnit::Usd,
            limit_value: None,
            used_value: Some((usd * 100.0).round() / 100.0),
            remaining_value: None,
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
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

// ---------- Anthropic Cost & Usage Parsers ----------
pub fn parse_anthropic_cost_json(val: &Value, account_id: &str) -> (Option<f64>, Option<RecordApiSpendInput>) {
    let mut total_usd = 0.0;
    let mut found = false;
    if let Some(data) = val.get("data").and_then(|d| d.as_array()) {
        for item in data {
            if let Some(results) = item.get("results").and_then(|r| r.as_array()) {
                for r in results {
                    if let Some(amt) = r
                        .get("amount")
                        .and_then(|a| a.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| a.as_f64()))
                    {
                        // Anthropic cost_report returns cents string or USD depending on endpoint version;
                        // analytics/cost uses decimal USD string or currency_amount.
                        let val_usd = if r.get("currency").and_then(|c| c.as_str()) == Some("USD")
                            && r.get("amount").and_then(|a| a.as_str()).is_some()
                            && !r.get("amount").and_then(|a| a.as_str()).unwrap_or("").contains('.')
                        {
                            amt / 100.0
                        } else {
                            amt
                        };
                        total_usd += val_usd;
                        found = true;
                    }
                }
            }
        }
    }
    if !found {
        return (None, None);
    }
    let now = Utc::now().timestamp();
    let rec = RecordApiSpendInput {
        account_id: account_id.to_string(),
        period_start: now - 30 * 86400,
        period_end: now,
        model_id: None,
        input_tokens: None,
        output_tokens: None,
        cached_tokens: None,
        request_count: None,
        spend_amount: Some((total_usd * 10000.0).round() / 10000.0),
        balance_remaining: None,
        currency: "USD".into(),
        data_status: DataStatus::Verified,
    };
    (Some(total_usd), Some(rec))
}

async fn sync_anthropic_admin(ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
    let secret = require_secret(ctx)?;
    let now = Utc::now();
    let start_iso = (now - chrono::Duration::days(30))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    let end_iso = now.format("%Y-%m-%dT%H:%M:%SZ").to_string();

    let mut headers = vec![("anthropic-version", "2023-06-01".to_string())];
    if ctx.account.auth_method == AuthMethod::Oauth {
        headers.push(("Authorization", format!("Bearer {secret}")));
    } else {
        headers.push(("x-api-key", secret.to_string()));
    }
    let mut beta_headers = headers.clone();
    beta_headers.push(("anthropic-beta", "analytics-usage-cost-2026-08-24".to_string()));

    let analytics_url = format!(
        "https://api.anthropic.com/v1/organizations/analytics/cost?starting_at={start_iso}&ending_at={end_iso}"
    );
    let legacy_url = format!(
        "https://api.anthropic.com/v1/organizations/cost_report?starting_at={start_iso}&ending_at={end_iso}&bucket_width=1d"
    );

    let (code, val) = match get_json(&ctx.http, &analytics_url, beta_headers).await {
        Ok(res) => res,
        Err(AdapterError::AuthFailed(c, m)) => return Err(AdapterError::AuthFailed(c, m)),
        Err(_) => get_json(&ctx.http, &legacy_url, headers).await?,
    };

    let (spend_usd, spend_rec) = parse_anthropic_cost_json(&val, &ctx.account.id);
    let mut buckets = Vec::new();
    let mut spend_records = Vec::new();
    if let Some(rec) = spend_rec {
        spend_records.push(rec);
    }
    if let Some(usd) = spend_usd {
        buckets.push(UpsertQuotaInput {
            account_id: None,
            bucket_key: "anthropic_30d_spend".into(),
            label: "Anthropic 30g Harcama".into(),
            category: QuotaCategory::ApiSpendLimit,
            window_type: WindowType::Monthly,
            model_id: None,
            unit: QuotaUnit::Usd,
            limit_value: None,
            used_value: Some((usd * 100.0).round() / 100.0),
            remaining_value: None,
            remaining_percent: None,
            reset_at: None,
            data_status: DataStatus::Verified,
        });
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

// ---------- Claude Code StatusLine & JSONL Parsers ----------
pub fn parse_claude_statusline_json(raw: &str) -> Vec<UpsertQuotaInput> {
    let clean = raw.trim_start_matches('\u{feff}').trim();
    let Ok(val) = serde_json::from_str::<Value>(clean) else {
        return vec![];
    };
    let mut out = Vec::new();
    let rl = val.get("rate_limits").unwrap_or(&val);

    if let Some(fh) = rl.get("five_hour") {
        let used = fh
            .get("used_percentage")
            .or_else(|| fh.get("used_percent"))
            .and_then(|x| x.as_f64());
        let rem = fh
            .get("remaining_percentage")
            .or_else(|| fh.get("remaining_percent"))
            .and_then(|x| x.as_f64())
            .or_else(|| used.map(|u| (100.0 - u).clamp(0.0, 100.0)));
        let reset_at = fh.get("resets_at").and_then(|x| {
            x.as_i64().or_else(|| {
                x.as_str()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.timestamp())
            })
        });
        if rem.is_some() {
            out.push(UpsertQuotaInput {
                account_id: None,
                bucket_key: "claude_code_five_hour".into(),
                label: "Claude Code 5 Saat".into(),
                category: QuotaCategory::SubscriptionQuota,
                window_type: WindowType::FiveHour,
                model_id: val
                    .get("model")
                    .and_then(|m| m.get("id"))
                    .and_then(|i| i.as_str())
                    .map(ToString::to_string),
                unit: QuotaUnit::Percent,
                limit_value: Some(100.0),
                used_value: used,
                remaining_value: rem,
                remaining_percent: rem,
                reset_at,
                data_status: DataStatus::Verified,
            });
        }
    }

    if let Some(wk) = rl.get("seven_day").or_else(|| rl.get("weekly")) {
        let used = wk
            .get("used_percentage")
            .or_else(|| wk.get("used_percent"))
            .and_then(|x| x.as_f64());
        let rem = wk
            .get("remaining_percentage")
            .or_else(|| wk.get("remaining_percent"))
            .and_then(|x| x.as_f64())
            .or_else(|| used.map(|u| (100.0 - u).clamp(0.0, 100.0)));
        let reset_at = wk.get("resets_at").and_then(|x| {
            x.as_i64().or_else(|| {
                x.as_str()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.timestamp())
            })
        });
        if rem.is_some() {
            out.push(UpsertQuotaInput {
                account_id: None,
                bucket_key: "claude_code_weekly".into(),
                label: "Claude Code Haftalık".into(),
                category: QuotaCategory::SubscriptionQuota,
                window_type: WindowType::Weekly,
                model_id: None,
                unit: QuotaUnit::Percent,
                limit_value: Some(100.0),
                used_value: used,
                remaining_value: rem,
                remaining_percent: rem,
                reset_at,
                data_status: DataStatus::Verified,
            });
        }
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct ClaudeJsonlStats {
    pub last_5h_tokens: i64,
    pub last_7d_tokens: i64,
    pub total_tokens: i64,
}

pub fn parse_claude_jsonl_windowed(content: &str, now_epoch: i64) -> ClaudeJsonlStats {
    let mut stats = ClaudeJsonlStats::default();
    for line in content.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(u) = v.get("message").and_then(|m| m.get("usage")).or_else(|| v.get("usage")) {
            let line_tokens = u.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0)
                + u.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0)
                + u.get("cache_creation_input_tokens").and_then(|x| x.as_i64()).unwrap_or(0)
                + u.get("cache_read_input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
            stats.total_tokens += line_tokens;
            if let Some(ts) = v
                .get("timestamp")
                .and_then(|t| t.as_str())
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.timestamp())
            {
                let age = now_epoch.saturating_sub(ts);
                if age <= 5 * 3600 {
                    stats.last_5h_tokens += line_tokens;
                }
                if age <= 7 * 86400 {
                    stats.last_7d_tokens += line_tokens;
                }
            }
        }
    }
    stats
}

pub fn parse_claude_jsonl_usage(content: &str) -> i64 {
    parse_claude_jsonl_windowed(content, Utc::now().timestamp()).total_tokens
}

#[derive(Debug, Clone, Default)]
pub struct CodexParsedSession {
    pub tokens: i64,
    pub five_hr_rem: Option<f64>,
    pub five_hr_reset: Option<i64>,
    pub weekly_rem: Option<f64>,
    pub weekly_reset: Option<i64>,
}

fn parse_reset_timestamp(val: Option<&Value>) -> Option<i64> {
    let v = val?;
    if let Some(n) = v.as_i64() {
        return Some(if n > 1_000_000_000_000 { n / 1000 } else { n });
    }
    v.as_str()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.timestamp())
}

// ---------- Codex CLI Local JSONL Parser ----------
pub fn parse_codex_jsonl_lines(content: &str) -> CodexParsedSession {
    let mut direct_tokens = 0i64;
    let mut max_cumulative_tokens = 0i64;
    let mut out = CodexParsedSession::default();

    for line in content.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let root = v.get("payload").unwrap_or(&v);

        if let Some(u) = root.get("usage") {
            direct_tokens += u.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
            direct_tokens += u.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
        }
        if let Some(info) = root.get("info") {
            if let Some(tot) = info.get("total_token_usage") {
                let sum = tot
                    .get("total_tokens")
                    .and_then(|x| x.as_i64())
                    .unwrap_or_else(|| {
                        tot.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0)
                            + tot.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0)
                    });
                max_cumulative_tokens = max_cumulative_tokens.max(sum);
            } else if let Some(last) = info.get("last_token_usage") {
                direct_tokens += last.get("input_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
                direct_tokens += last.get("output_tokens").and_then(|x| x.as_i64()).unwrap_or(0);
            }
        }
        if let Some(rl) = root.get("rate_limits") {
            if let Some(primary) = rl.get("primary") {
                if let Some(p) = primary.get("used_percent").and_then(|n| n.as_f64()) {
                    out.five_hr_rem = Some((100.0 - p).clamp(0.0, 100.0));
                    out.five_hr_reset = parse_reset_timestamp(primary.get("resets_at"));
                }
            }
            if let Some(secondary) = rl.get("secondary") {
                if let Some(s) = secondary.get("used_percent").and_then(|n| n.as_f64()) {
                    out.weekly_rem = Some((100.0 - s).clamp(0.0, 100.0));
                    out.weekly_reset = parse_reset_timestamp(secondary.get("resets_at"));
                }
            }
        }
    }

    out.tokens = if max_cumulative_tokens > 0 {
        max_cumulative_tokens
    } else {
        direct_tokens
    };
    out
}

// ---------- Zhipu AI GLM Monitor Parser ----------
pub fn parse_zhipu_quota_json(val: &Value) -> Vec<UpsertQuotaInput> {
    let mut out = Vec::new();
    let limits = val
        .get("data")
        .and_then(|d| d.get("limits"))
        .and_then(|l| l.as_array())
        .or_else(|| val.get("limits").and_then(|l| l.as_array()))
        .or_else(|| val.get("data").and_then(|d| d.as_array()));

    if let Some(arr) = limits {
        for (idx, item) in arr.iter().enumerate() {
            let kind = item
                .get("type")
                .or_else(|| item.get("unit"))
                .and_then(|x| x.as_str())
                .unwrap_or("quota");
            let total = item.get("usage").or_else(|| item.get("total")).and_then(|x| x.as_f64());
            let used = item.get("currentValue").or_else(|| item.get("used")).and_then(|x| x.as_f64());
            let remaining = item.get("remaining").and_then(|x| x.as_f64());
            let pct_used = item.get("percentage").and_then(|x| x.as_f64());
            let rem_pct = pct_used.map(|p| (100.0 - p).clamp(0.0, 100.0));
            let reset_at = item.get("nextResetTime").and_then(|x| x.as_i64()).map(|ts| {
                if ts > 1_000_000_000_000 { ts / 1000 } else { ts }
            });

            let win = if kind.contains("5") || kind.contains("HOUR") {
                WindowType::FiveHour
            } else if kind.contains("WEEK") || kind.contains("7") {
                WindowType::Weekly
            } else {
                WindowType::Daily
            };

            out.push(UpsertQuotaInput {
                account_id: None,
                bucket_key: format!("zhipu_{}_{idx}", kind.to_lowercase()),
                label: format!("GLM {kind}"),
                category: QuotaCategory::SubscriptionQuota,
                window_type: win,
                model_id: None,
                unit: if total.is_some() { QuotaUnit::Credits } else { QuotaUnit::Percent },
                limit_value: total,
                used_value: used,
                remaining_value: remaining,
                remaining_percent: rem_pct,
                reset_at,
                data_status: DataStatus::Verified,
            });
        }
    }
    out
}

// ---------- Google Cloud Monitoring Parser ----------
pub fn parse_gcp_monitoring_json(val: &Value) -> i64 {
    let mut count = 0i64;
    if let Some(series) = val.get("timeSeries").and_then(|t| t.as_array()) {
        for ts in series {
            if let Some(points) = ts.get("points").and_then(|p| p.as_array()) {
                for p in points {
                    if let Some(v) = p.get("value") {
                        count += v.get("int64Value").and_then(|x| x.as_str()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                        count += v.get("int64Value").and_then(|x| x.as_i64()).unwrap_or(0);
                    }
                }
            }
        }
    }
    count
}

fn collect_recent_files(root: &PathBuf, ext: &str, max_files: usize) -> Vec<PathBuf> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    if !root.exists() {
        return vec![];
    }
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
                let mtime = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                files.push((mtime, p));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.truncate(max_files);
    files.reverse();
    files.into_iter().map(|(_, p)| p).collect()
}

// ---------- Concrete MVP Adapters ----------

pub struct OpenAiChatGptAdapter;
#[async_trait]
impl ProviderAdapter for OpenAiChatGptAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "openai_chatgpt".into(),
            display_name: "OpenAI ChatGPT".into(),
            short_name: "ChatGPT".into(),
            category_label: "Assistant & API".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Api, AccountMode::Hybrid],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::FiveHour, WindowType::Daily, WindowType::Weekly, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Messages, QuotaUnit::Tokens, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://platform.openai.com/docs/api-reference/usage".into(),
            capability_note_tr: "Admin API ile organizasyon maliyeti ve token kullanımı doğrulanır. Bireysel ChatGPT Plus/Pro abonelikleri manuel takip edilir.".into(),
            capability_note_en: "Admin API verifies organization costs and token usage. Consumer ChatGPT Plus/Pro plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        match ctx.account.auth_method {
            AuthMethod::Manual => Ok(manual_passthrough(None)),
            AuthMethod::AdminKey | AuthMethod::ApiKey => sync_openai_admin(ctx).await,
            _ => Err(AdapterError::Unavailable("Unsupported auth method for OpenAI ChatGPT".into())),
        }
    }
}

pub struct OpenAiCodexAdapter;
#[async_trait]
impl ProviderAdapter for OpenAiCodexAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "openai_codex".into(),
            display_name: "OpenAI Codex".into(),
            short_name: "Codex".into(),
            category_label: "Coding Agent".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Api],
            supported_auth: vec![AuthMethod::CliLocal, AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::FiveHour, WindowType::Weekly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Percent, QuotaUnit::Tokens, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialCliLocal,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://developers.openai.com/codex/cli".into(),
            capability_note_tr: "Kullanıcı izniyle ~/.codex yerel oturumları ve 5 saatlik / haftalık pencere verileri veya Admin API takip edilir.".into(),
            capability_note_en: "Tracks opt-in ~/.codex local sessions and 5-hour / weekly windows or Admin API usage.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        match ctx.account.auth_method {
            AuthMethod::Manual => Ok(manual_passthrough(None)),
            AuthMethod::AdminKey | AuthMethod::ApiKey => sync_openai_admin(ctx).await,
            AuthMethod::CliLocal => {
                if !ctx.cli_local_opt_in {
                    return Err(AdapterError::Unavailable(
                        "Enable local CLI log reading in Settings to sync ~/.codex".into(),
                    ));
                }
                let root = parse_config_field(&ctx.account.config_json, "cli_path")
                    .map(PathBuf::from)
                    .or_else(|| dirs::home_dir().map(|h| h.join(".codex").join("sessions")))
                    .ok_or_else(|| AdapterError::Unavailable("Cannot resolve ~/.codex directory".into()))?;
                let files = collect_recent_files(&root, "jsonl", 25);
                if files.is_empty() {
                    return Err(AdapterError::Unavailable("No ~/.codex/sessions JSONL files found".into()));
                }
                let mut total_tokens = 0i64;
                let mut latest_5h = None;
                let mut latest_5h_reset = None;
                let mut latest_wk = None;
                let mut latest_wk_reset = None;
                for f in files {
                    if let Ok(txt) = std::fs::read_to_string(&f) {
                        let parsed = parse_codex_jsonl_lines(&txt);
                        total_tokens += parsed.tokens;
                        if parsed.five_hr_rem.is_some() {
                            latest_5h = parsed.five_hr_rem;
                            latest_5h_reset = parsed.five_hr_reset;
                        }
                        if parsed.weekly_rem.is_some() {
                            latest_wk = parsed.weekly_rem;
                            latest_wk_reset = parsed.weekly_reset;
                        }
                    }
                }
                let mut buckets = vec![UpsertQuotaInput {
                    account_id: None,
                    bucket_key: "codex_local_tokens".into(),
                    label: "Codex Yerel Token".into(),
                    category: QuotaCategory::SubscriptionQuota,
                    window_type: WindowType::Weekly,
                    model_id: None,
                    unit: QuotaUnit::Tokens,
                    limit_value: None,
                    used_value: Some(total_tokens as f64),
                    remaining_value: None,
                    remaining_percent: None,
                    reset_at: None,
                    data_status: DataStatus::Estimated,
                }];
                if let Some(p5) = latest_5h {
                    buckets.push(UpsertQuotaInput {
                        account_id: None,
                        bucket_key: "codex_five_hour".into(),
                        label: "Codex 5 Saat".into(),
                        category: QuotaCategory::SubscriptionQuota,
                        window_type: WindowType::FiveHour,
                        model_id: None,
                        unit: QuotaUnit::Percent,
                        limit_value: Some(100.0),
                        used_value: Some(100.0 - p5),
                        remaining_value: Some(p5),
                        remaining_percent: Some(p5),
                        reset_at: latest_5h_reset,
                        data_status: DataStatus::Estimated,
                    });
                }
                if let Some(pw) = latest_wk {
                    buckets.push(UpsertQuotaInput {
                        account_id: None,
                        bucket_key: "codex_weekly".into(),
                        label: "Codex Haftalık".into(),
                        category: QuotaCategory::SubscriptionQuota,
                        window_type: WindowType::Weekly,
                        model_id: None,
                        unit: QuotaUnit::Percent,
                        limit_value: Some(100.0),
                        used_value: Some(100.0 - pw),
                        remaining_value: Some(pw),
                        remaining_percent: Some(pw),
                        reset_at: latest_wk_reset,
                        data_status: DataStatus::Estimated,
                    });
                }
                Ok(AdapterSyncOutput {
                    connection_status: "connected".into(),
                    data_status: DataStatus::Estimated,
                    buckets,
                    spend_records: vec![],
                    http_status: None,
                    message: None,
                })
            }
            _ => Err(AdapterError::Unavailable("Unsupported auth method".into())),
        }
    }
}

pub struct AnthropicClaudeAdapter;
#[async_trait]
impl ProviderAdapter for AnthropicClaudeAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "anthropic_claude".into(),
            display_name: "Anthropic Claude".into(),
            short_name: "Claude".into(),
            category_label: "Assistant & API".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Api, AccountMode::Hybrid],
            supported_auth: vec![AuthMethod::AdminKey, AuthMethod::Oauth, AuthMethod::Manual],
            supported_windows: vec![WindowType::FiveHour, WindowType::Daily, WindowType::Weekly, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Tokens, QuotaUnit::Requests, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.anthropic.com/en/api/usage-cost-api".into(),
            capability_note_tr: "Admin API (sk-ant-admin...) ile organizasyon token ve USD maliyeti doğrulanır. claude.ai Pro/Max abonelikleri manuel takip edilir.".into(),
            capability_note_en: "Admin API (sk-ant-admin...) verifies organization tokens and USD cost. claude.ai Pro/Max plans use manual tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        match ctx.account.auth_method {
            AuthMethod::Manual => Ok(manual_passthrough(None)),
            AuthMethod::AdminKey | AuthMethod::Oauth => sync_anthropic_admin(ctx).await,
            _ => Err(AdapterError::Unavailable("Unsupported auth method".into())),
        }
    }
}

pub struct ClaudeCodeAdapter;
#[async_trait]
impl ProviderAdapter for ClaudeCodeAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "claude_code".into(),
            display_name: "Claude Code".into(),
            short_name: "Claude Code".into(),
            category_label: "Coding Agent".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Api],
            supported_auth: vec![AuthMethod::CliLocal, AuthMethod::AdminKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::FiveHour, WindowType::Weekly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Percent, QuotaUnit::Tokens, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialCliLocal,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://docs.anthropic.com/en/docs/claude-code".into(),
            capability_note_tr: "Resmî statusLine hook köprüsü (~/.claude/ai-pulse-status.json) ve ~/.claude yerel loglarıyla 5 saatlik / haftalık limitler izlenir.".into(),
            capability_note_en: "Monitors 5-hour and weekly rate limits via official statusLine hook and opt-in ~/.claude logs.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        match ctx.account.auth_method {
            AuthMethod::Manual => Ok(manual_passthrough(None)),
            AuthMethod::AdminKey => sync_anthropic_admin(ctx).await,
            AuthMethod::CliLocal => {
                if !ctx.cli_local_opt_in {
                    return Err(AdapterError::Unavailable(
                        "Enable local CLI log reading in Settings to sync ~/.claude".into(),
                    ));
                }
                let claude_dir = dirs::home_dir()
                    .map(|h| h.join(".claude"))
                    .ok_or_else(|| AdapterError::Unavailable("Cannot resolve ~/.claude".into()))?;
                let status_path = claude_dir.join("ai-pulse-status.json");
                let mut buckets = Vec::new();
                let mut status_level = DataStatus::Estimated;

                if let Ok(raw) = std::fs::read_to_string(&status_path) {
                    let parsed = parse_claude_statusline_json(&raw);
                    if !parsed.is_empty() {
                        status_level = DataStatus::Verified;
                        buckets.extend(parsed);
                    }
                }

                let now = Utc::now().timestamp();
                let jsonl_files = collect_recent_files(&claude_dir.join("projects"), "jsonl", 30);
                let mut tokens_5h = 0i64;
                let mut tokens_7d = 0i64;
                let mut total_tokens = 0i64;
                for f in jsonl_files {
                    if let Ok(txt) = std::fs::read_to_string(&f) {
                        let st = parse_claude_jsonl_windowed(&txt, now);
                        tokens_5h += st.last_5h_tokens;
                        tokens_7d += st.last_7d_tokens;
                        total_tokens += st.total_tokens;
                    }
                }
                if tokens_5h > 0 {
                    buckets.push(UpsertQuotaInput {
                        account_id: None,
                        bucket_key: "claude_code_5h_tokens".into(),
                        label: "Claude Code Son 5s Token".into(),
                        category: QuotaCategory::SubscriptionQuota,
                        window_type: WindowType::FiveHour,
                        model_id: None,
                        unit: QuotaUnit::Tokens,
                        limit_value: None,
                        used_value: Some(tokens_5h as f64),
                        remaining_value: None,
                        remaining_percent: None,
                        reset_at: None,
                        data_status: DataStatus::Estimated,
                    });
                }
                let weekly_val = if tokens_7d > 0 { tokens_7d } else { total_tokens };
                if weekly_val > 0 {
                    buckets.push(UpsertQuotaInput {
                        account_id: None,
                        bucket_key: "claude_code_local_tokens".into(),
                        label: "Claude Code Haftalık Token".into(),
                        category: QuotaCategory::SubscriptionQuota,
                        window_type: WindowType::Weekly,
                        model_id: None,
                        unit: QuotaUnit::Tokens,
                        limit_value: None,
                        used_value: Some(weekly_val as f64),
                        remaining_value: None,
                        remaining_percent: None,
                        reset_at: None,
                        data_status: DataStatus::Estimated,
                    });
                }

                if buckets.is_empty() {
                    return Err(AdapterError::Unavailable(
                        "No ~/.claude/ai-pulse-status.json or project logs found yet".into(),
                    ));
                }

                let hint = if status_level != DataStatus::Verified {
                    Some("Terminal 'claude' CLI (/tui default) statusLine bekleniyor; Claude Desktop yalnızca yerel token yazar.".into())
                } else {
                    None
                };

                Ok(AdapterSyncOutput {
                    connection_status: "connected".into(),
                    data_status: status_level,
                    buckets,
                    spend_records: vec![],
                    http_status: None,
                    message: hint,
                })
            }
            _ => Err(AdapterError::Unavailable("Unsupported auth method".into())),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GeminiSessionStats {
    pub tokens: i64,
    pub recent_24h_requests: i64,
}

// ---------- Gemini CLI Local Session Parser ----------
pub fn parse_gemini_session_json(raw: &str, now_epoch: i64) -> GeminiSessionStats {
    let clean = raw.trim_start_matches('\u{feff}').trim();
    let Ok(val) = serde_json::from_str::<Value>(clean) else {
        return GeminiSessionStats::default();
    };
    let mut stats = GeminiSessionStats::default();
    let root_ts = val
        .get("lastUpdated")
        .and_then(|v| v.as_str())
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.timestamp());

    let Some(messages) = val.get("messages").and_then(|m| m.as_array()) else {
        return stats;
    };

    for msg in messages {
        if let Some(tok) = msg.get("tokens") {
            let msg_tokens = tok
                .get("total")
                .and_then(|x| x.as_i64())
                .unwrap_or_else(|| {
                    tok.get("input").and_then(|x| x.as_i64()).unwrap_or(0)
                        + tok.get("output").and_then(|x| x.as_i64()).unwrap_or(0)
                        + tok.get("cached").and_then(|x| x.as_i64()).unwrap_or(0)
                        + tok.get("thoughts").and_then(|x| x.as_i64()).unwrap_or(0)
                });
            stats.tokens += msg_tokens;
        }

        let is_model_turn = msg
            .get("type")
            .and_then(|x| x.as_str())
            .map(|s| s.eq_ignore_ascii_case("gemini"))
            .unwrap_or(false)
            || msg
                .get("role")
                .and_then(|x| x.as_str())
                .map(|s| s.eq_ignore_ascii_case("model"))
                .unwrap_or(false);

        if is_model_turn {
            let msg_ts = msg
                .get("timestamp")
                .and_then(|v| v.as_str())
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.timestamp())
                .or(root_ts);
            if let Some(ts) = msg_ts {
                if now_epoch.saturating_sub(ts) <= 86400 {
                    stats.recent_24h_requests += 1;
                }
            }
        }
    }

    stats
}

pub struct GoogleGeminiAdapter;
#[async_trait]
impl ProviderAdapter for GoogleGeminiAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "google_gemini".into(),
            display_name: "Google Gemini".into(),
            short_name: "Gemini".into(),
            category_label: "Assistant & CLI".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Hybrid],
            supported_auth: vec![AuthMethod::CliLocal, AuthMethod::Manual],
            supported_windows: vec![WindowType::Daily, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Requests, QuotaUnit::Percent],
            integration_tier: IntegrationTier::OfficialCliLocal,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://ai.google.dev/gemini-api/docs/rate-limits".into(),
            capability_note_tr: "Gemini CLI oturum günlükleri (~/.gemini/tmp/*/chats/session-*.json) ile token/istek takibi veya Google AI Pro/Ultra manuel yönetimi.".into(),
            capability_note_en: "Gemini CLI session logs (~/.gemini/tmp/*/chats/session-*.json) token/request tracking or manual Google AI Pro/Ultra tracking.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough(None));
        }
        if !ctx.cli_local_opt_in {
            return Err(AdapterError::Unavailable(
                "Enable local CLI log reading in Settings to inspect ~/.gemini".into(),
            ));
        }
        let gemini_dir = dirs::home_dir()
            .map(|h| h.join(".gemini"))
            .ok_or_else(|| AdapterError::Unavailable("Cannot resolve ~/.gemini".into()))?;
        if !gemini_dir.exists() {
            return Err(AdapterError::Unavailable("~/.gemini directory not found".into()));
        }

        let now = Utc::now().timestamp();
        let files = collect_recent_files(&gemini_dir.join("tmp"), "json", 20);
        let mut total_tokens = 0i64;
        let mut total_24h_reqs = 0i64;

        for f in files {
            let fname = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let in_chats = f
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                == Some("chats");
            if !fname.starts_with("session-") && !in_chats {
                continue;
            }
            if let Ok(raw) = std::fs::read_to_string(&f) {
                let stats = parse_gemini_session_json(&raw, now);
                total_tokens += stats.tokens;
                total_24h_reqs += stats.recent_24h_requests;
            }
        }

        let mut buckets = Vec::new();
        if total_tokens > 0 {
            buckets.push(UpsertQuotaInput {
                account_id: None,
                bucket_key: "gemini_cli_local_tokens".into(),
                label: "Gemini CLI Yerel Token".into(),
                category: QuotaCategory::SubscriptionQuota,
                window_type: WindowType::Weekly,
                model_id: None,
                unit: QuotaUnit::Tokens,
                limit_value: None,
                used_value: Some(total_tokens as f64),
                remaining_value: None,
                remaining_percent: None,
                reset_at: None,
                data_status: DataStatus::Estimated,
            });
        }
        if total_24h_reqs > 0 {
            buckets.push(UpsertQuotaInput {
                account_id: None,
                bucket_key: "gemini_cli_24h_requests".into(),
                label: "Gemini CLI 24s İstek".into(),
                category: QuotaCategory::SubscriptionQuota,
                window_type: WindowType::Daily,
                model_id: None,
                unit: QuotaUnit::Requests,
                limit_value: None,
                used_value: Some(total_24h_reqs as f64),
                remaining_value: None,
                remaining_percent: None,
                reset_at: None,
                data_status: DataStatus::Estimated,
            });
        }

        if buckets.is_empty() {
            return Err(AdapterError::Unavailable(
                "No Gemini CLI session logs (~/.gemini/tmp/*/chats/session-*.json) found yet. Track manually or link Google AI Studio.".into(),
            ));
        }

        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Estimated,
            buckets,
            spend_records: vec![],
            http_status: None,
            message: None,
        })
    }
}

pub struct GoogleAiStudioAdapter;
#[async_trait]
impl ProviderAdapter for GoogleAiStudioAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "google_ai_studio".into(),
            display_name: "Google AI Studio".into(),
            short_name: "AI Studio".into(),
            category_label: "Developer API".into(),
            supported_modes: vec![AccountMode::Api],
            supported_auth: vec![AuthMethod::Oauth, AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::Daily, WindowType::Monthly],
            supported_categories: vec![QuotaCategory::ApiBalance, QuotaCategory::ApiSpendLimit],
            supported_units: vec![QuotaUnit::Requests, QuotaUnit::Tokens, QuotaUnit::Usd],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://ai.google.dev/gemini-api/docs/billing".into(),
            capability_note_tr: "Paid Tier (OAuth + GCP project_id) için Cloud Monitoring API; API Key ile bağlantı doğrulanır.".into(),
            capability_note_en: "Cloud Monitoring API for Paid Tier (OAuth + GCP project_id); API Key validates live connectivity.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough(None));
        }
        let secret = require_secret(ctx)?;
        if ctx.account.auth_method == AuthMethod::Oauth {
            let project_id = parse_config_field(&ctx.account.config_json, "project_id")
                .ok_or_else(|| AdapterError::Unavailable("GCP project_id required in account config".into()))?;
            let now = Utc::now();
            let start = (now - chrono::Duration::hours(24)).to_rfc3339();
            let end = now.to_rfc3339();
            let url = format!(
                "https://monitoring.googleapis.com/v3/projects/{project_id}/timeSeries?filter=metric.type%3D%22serviceruntime.googleapis.com%2Fapi%2Frequest_count%22&interval.startTime={start}&interval.endTime={end}"
            );
            let (code, val) = get_json(
                &ctx.http,
                &url,
                vec![("Authorization", format!("Bearer {secret}"))],
            )
            .await?;
            let count = parse_gcp_monitoring_json(&val);
            return Ok(AdapterSyncOutput {
                connection_status: "connected".into(),
                data_status: DataStatus::Verified,
                buckets: vec![UpsertQuotaInput {
                    account_id: None,
                    bucket_key: "gcp_24h_requests".into(),
                    label: "AI Studio 24s İstek".into(),
                    category: QuotaCategory::ApiSpendLimit,
                    window_type: WindowType::Daily,
                    model_id: None,
                    unit: QuotaUnit::Requests,
                    limit_value: None,
                    used_value: Some(count as f64),
                    remaining_value: None,
                    remaining_percent: None,
                    reset_at: None,
                    data_status: DataStatus::Verified,
                }],
                spend_records: vec![],
                http_status: Some(code),
                message: None,
            });
        }

        // ApiKey mode: verify key via x-goog-api-key header (never put key in URL)
        let (code, _) = get_json(
            &ctx.http,
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1",
            vec![("x-goog-api-key", secret.to_string())],
        )
        .await?;
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: DataStatus::Unavailable,
            buckets: vec![],
            spend_records: vec![],
            http_status: Some(code),
            message: Some("API key verified; billing balance requires GCP OAuth + project_id".into()),
        })
    }
}

pub struct GoogleAntigravityAdapter;
#[async_trait]
impl ProviderAdapter for GoogleAntigravityAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "google_antigravity".into(),
            display_name: "Google Antigravity".into(),
            short_name: "Antigravity".into(),
            category_label: "Agent IDE & CLI".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Hybrid],
            supported_auth: vec![AuthMethod::Manual],
            supported_windows: vec![
                WindowType::FiveHour,
                WindowType::Daily,
                WindowType::Weekly,
                WindowType::Monthly,
            ],
            supported_categories: vec![QuotaCategory::SubscriptionQuota],
            supported_units: vec![QuotaUnit::Percent, QuotaUnit::Requests, QuotaUnit::Credits],
            integration_tier: IntegrationTier::ManualOnly,
            regions: vec![],
            live_sync_ready: true,
            official_docs_url: "https://antigravity.google/docs/getting-started".into(),
            capability_note_tr: "Google Antigravity resmi kalan kota API'si sunmaz; manuel abonelik/kota takibi ve resmi portal bağlantısı ile izlenir.".into(),
            capability_note_en: "Google Antigravity does not expose a public quota API; tracked honestly via manual subscription/quota entries and official portal.".into(),
        }
    }

    async fn sync(&self, _ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        Ok(manual_passthrough(None))
    }
}

pub struct ZhipuGlmAdapter;
#[async_trait]
impl ProviderAdapter for ZhipuGlmAdapter {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            id: "zhipu_glm".into(),
            display_name: "Zhipu AI GLM".into(),
            short_name: "GLM".into(),
            category_label: "Coding Plan & API".into(),
            supported_modes: vec![AccountMode::Subscription, AccountMode::Api],
            supported_auth: vec![AuthMethod::ApiKey, AuthMethod::Manual],
            supported_windows: vec![WindowType::FiveHour, WindowType::Daily, WindowType::Weekly],
            supported_categories: vec![QuotaCategory::SubscriptionQuota, QuotaCategory::ApiBalance],
            supported_units: vec![QuotaUnit::Percent, QuotaUnit::Tokens, QuotaUnit::Credits],
            integration_tier: IntegrationTier::OfficialUsageApi,
            regions: vec!["z.ai (Global)".into(), "bigmodel.cn (China)".into()],
            live_sync_ready: true,
            official_docs_url: "https://docs.z.ai/".into(),
            capability_note_tr: "Z.ai ve BigModel resmî /api/monitor/usage/quota/limit uç noktası ile GLM Coding Plan kotalarını doğrular.".into(),
            capability_note_en: "Queries Z.ai or BigModel /api/monitor/usage/quota/limit for GLM Coding Plan quotas.".into(),
        }
    }

    async fn sync(&self, ctx: &AdapterSyncContext) -> Result<AdapterSyncOutput, AdapterError> {
        if ctx.account.auth_method == AuthMethod::Manual {
            return Ok(manual_passthrough(None));
        }
        let secret = require_secret(ctx)?;
        let is_cn = ctx
            .account
            .region
            .as_deref()
            .map(|r| r.contains("bigmodel"))
            .unwrap_or(false);
        let url = if is_cn {
            "https://open.bigmodel.cn/api/monitor/usage/quota/limit"
        } else {
            "https://api.z.ai/api/monitor/usage/quota/limit"
        };

        let mut headers = vec![("Authorization", format!("Bearer {secret}"))];
        if let Some(org) = parse_config_field(&ctx.account.config_json, "organization_id") {
            headers.push(("Bigmodel-Organization", org));
        }
        if let Some(proj) = parse_config_field(&ctx.account.config_json, "project_id") {
            headers.push(("Bigmodel-Project", proj));
        }

        let (code, val) = get_json(&ctx.http, url, headers).await?;
        let buckets = parse_zhipu_quota_json(&val);
        Ok(AdapterSyncOutput {
            connection_status: "connected".into(),
            data_status: if buckets.is_empty() { DataStatus::Unavailable } else { DataStatus::Verified },
            buckets,
            spend_records: vec![],
            http_status: Some(code),
            message: None,
        })
    }
}

pub fn claude_code_statusline_snippet() -> String {
    let home_cmd = r#"cat > ~/.claude/ai-pulse-status.json"#;
    format!(
        "{{\n  \"statusLine\": {{\n    \"type\": \"command\",\n    \"command\": \"tee ~/.claude/ai-pulse-status.json >/dev/null\"\n  }}\n}}\n// Windows PowerShell alternative: {home_cmd}"
    )
}

pub fn _unused_chrono_tz_guard() -> i64 {
    Utc.timestamp_opt(0, 0).single().map(|d| d.timestamp()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openai_costs_and_usage() {
        let costs: Value = serde_json::json!({
            "data": [{
                "start_time": 1730419200,
                "end_time": 1730505600,
                "results": [{ "amount": { "value": 4.25, "currency": "usd" } }]
            }]
        });
        let (usd, rec) = parse_openai_costs_json(&costs, "acc1");
        assert_eq!(usd, Some(4.25));
        assert_eq!(rec.unwrap().currency, "USD");

        let usage: Value = serde_json::json!({
            "data": [{ "results": [{ "input_tokens": 1200, "output_tokens": 300, "input_cached_tokens": 100, "num_model_requests": 5 }] }]
        });
        assert_eq!(parse_openai_usage_json(&usage), (1200, 300, 100, 5));
    }

    #[test]
    fn parses_anthropic_cost_and_claude_statusline() {
        let cost: Value = serde_json::json!({
            "data": [{ "results": [{ "amount": "12.50", "currency": "USD" }] }]
        });
        let (usd, _) = parse_anthropic_cost_json(&cost, "acc2");
        assert_eq!(usd, Some(12.5));

        let status = "\u{feff}{\"model\":{\"id\":\"claude-sonnet-4\"},\"rate_limits\":{\"five_hour\":{\"used_percentage\":34,\"resets_at\":1764200000},\"seven_day\":{\"used_percentage\":12,\"resets_at\":1764700000}}}";
        let buckets = parse_claude_statusline_json(status);
        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].remaining_percent, Some(66.0));
        assert_eq!(buckets[0].reset_at, Some(1764200000));
        assert_eq!(buckets[1].remaining_percent, Some(88.0));
        assert_eq!(buckets[1].reset_at, Some(1764700000));
    }

    #[test]
    fn parses_zhipu_monitor_and_codex_jsonl() {
        let zhipu: Value = serde_json::json!({
            "data": {
                "limits": [
                    { "type": "TOKENS_5H", "usage": 1000, "currentValue": 250, "remaining": 750, "percentage": 25.0, "nextResetTime": 1764200000000i64 }
                ]
            }
        });
        let buckets = parse_zhipu_quota_json(&zhipu);
        assert_eq!(buckets.len(), 1);
        assert_eq!(buckets[0].remaining_percent, Some(75.0));
        assert_eq!(buckets[0].reset_at, Some(1764200000));

        let codex = "{\"usage\":{\"input_tokens\":500,\"output_tokens\":200},\"rate_limits\":{\"primary\":{\"used_percent\":40},\"secondary\":{\"used_percent\":15}}}";
        let parsed_top = parse_codex_jsonl_lines(codex);
        assert_eq!(parsed_top.tokens, 700);
        assert_eq!(parsed_top.five_hr_rem, Some(60.0));
        assert_eq!(parsed_top.weekly_rem, Some(85.0));

        let codex_payload = concat!(
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\",\"info\":{\"total_token_usage\":{\"total_tokens\":1000}},\"rate_limits\":{\"primary\":{\"used_percent\":10,\"resets_at\":1764200000},\"secondary\":{\"used_percent\":5}}}}\n",
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\",\"info\":{\"total_token_usage\":{\"total_tokens\":2500}},\"rate_limits\":{\"primary\":{\"used_percent\":25,\"resets_at\":1764200000},\"secondary\":{\"used_percent\":12,\"resets_at\":1764700000}}}}"
        );
        let parsed_payload = parse_codex_jsonl_lines(codex_payload);
        assert_eq!(parsed_payload.tokens, 2500);
        assert_eq!(parsed_payload.five_hr_rem, Some(75.0));
        assert_eq!(parsed_payload.five_hr_reset, Some(1764200000));
        assert_eq!(parsed_payload.weekly_rem, Some(88.0));
        assert_eq!(parsed_payload.weekly_reset, Some(1764700000));
    }

    #[test]
    fn parses_gemini_cli_session_json() {
        let now = 1_764_300_000i64;
        let session = "\u{feff}{\"lastUpdated\":\"2025-11-28T03:00:00Z\",\"messages\":[{\"type\":\"user\",\"content\":\"hi\"},{\"type\":\"gemini\",\"timestamp\":\"2025-11-28T03:19:00Z\",\"tokens\":{\"input\":100,\"output\":50,\"cached\":25,\"thoughts\":10,\"total\":185}},{\"role\":\"model\",\"tokens\":{\"input\":40,\"output\":20,\"cached\":0,\"thoughts\":0}}]}";
        let stats = parse_gemini_session_json(session, now);
        assert_eq!(stats.tokens, 245);
        assert_eq!(stats.recent_24h_requests, 2);
    }

    #[test]
    fn parses_claude_jsonl_5h_and_7d_windows() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-30T10:00:00Z")
            .unwrap()
            .timestamp();
        let jsonl = concat!(
            "{\"timestamp\":\"2026-11-30T08:00:00Z\",\"message\":{\"usage\":{\"input_tokens\":100,\"output_tokens\":50,\"cache_read_input_tokens\":50}}}\n",
            "{\"timestamp\":\"2026-11-27T10:00:00Z\",\"message\":{\"usage\":{\"input_tokens\":300,\"output_tokens\":100}}}\n",
            "{\"timestamp\":\"2026-11-10T10:00:00Z\",\"message\":{\"usage\":{\"input_tokens\":900,\"output_tokens\":100}}}"
        );
        let stats = parse_claude_jsonl_windowed(jsonl, now);
        assert_eq!(stats.last_5h_tokens, 200);
        assert_eq!(stats.last_7d_tokens, 600);
        assert_eq!(stats.total_tokens, 1600);
    }
}
