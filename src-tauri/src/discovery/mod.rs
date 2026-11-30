use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::{AppError, AppResult};
use crate::db::models::Account;
use crate::providers::{AccountMode, AuthMethod};
use crate::quota::{QuotaUnit, WindowType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredItem {
    pub id: String,
    pub provider_id: String,
    pub display_name: String,
    pub source_kind: String, // "cli_installed" | "ide_installed" | "env_var"
    pub source_detail: String,
    pub recommended_mode: AccountMode,
    pub recommended_auth: AuthMethod,
    pub auth_options: Vec<AuthMethod>,
    pub env_var_name: Option<String>,
    pub already_added: bool,
    pub can_auto_install_hook: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickPreset {
    pub id: String,
    pub provider_id: String,
    pub title: String,
    pub subtitle_tr: String,
    pub subtitle_en: String,
    pub account_mode: AccountMode,
    pub auth_options: Vec<AuthMethod>,
    pub plan_name: String,
    pub price_amount: f64,
    pub currency: String,
    pub billing_cycle: String,
    pub default_window: WindowType,
    pub default_unit: QuotaUnit,
    pub default_limit: f64,
}

/// Masks secret strings so raw credentials NEVER leave Rust to frontend or logs.
pub fn mask_secret_preview(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() <= 8 {
        return "***".to_string();
    }
    let prefix: String = trimmed.chars().take(4).collect();
    let suffix: String = trimmed
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("{prefix}***...{suffix}")
}

pub fn scan_local_environment(existing_accounts: &[Account]) -> Vec<DiscoveredItem> {
    let mut items = Vec::new();
    let has_provider = |pid: &str| existing_accounts.iter().any(|a| a.provider_id == pid);

    if let Some(home) = dirs::home_dir() {
        let claude_dir = home.join(".claude");
        if claude_dir.exists() {
            items.push(DiscoveredItem {
                id: "cli:claude_code".into(),
                provider_id: "claude_code".into(),
                display_name: "Claude Code (CLI)".into(),
                source_kind: "cli_installed".into(),
                source_detail: "~/.claude".into(),
                recommended_mode: AccountMode::Subscription,
                recommended_auth: AuthMethod::CliLocal,
                auth_options: vec![AuthMethod::CliLocal, AuthMethod::AdminKey],
                env_var_name: None,
                already_added: has_provider("claude_code"),
                can_auto_install_hook: true,
            });
        }

        let codex_dir = home.join(".codex");
        if codex_dir.exists() {
            items.push(DiscoveredItem {
                id: "cli:openai_codex".into(),
                provider_id: "openai_codex".into(),
                display_name: "OpenAI Codex (CLI)".into(),
                source_kind: "cli_installed".into(),
                source_detail: "~/.codex".into(),
                recommended_mode: AccountMode::Subscription,
                recommended_auth: AuthMethod::CliLocal,
                auth_options: vec![AuthMethod::CliLocal, AuthMethod::AdminKey],
                env_var_name: None,
                already_added: has_provider("openai_codex"),
                can_auto_install_hook: false,
            });
        }

        let gemini_dir = home.join(".gemini");
        if gemini_dir.exists() {
            if gemini_dir.join("tmp").exists() || gemini_dir.join("settings.json").exists() {
                items.push(DiscoveredItem {
                    id: "cli:google_gemini".into(),
                    provider_id: "google_gemini".into(),
                    display_name: "Google Gemini (CLI)".into(),
                    source_kind: "cli_installed".into(),
                    source_detail: "~/.gemini".into(),
                    recommended_mode: AccountMode::Subscription,
                    recommended_auth: AuthMethod::CliLocal,
                    auth_options: vec![AuthMethod::CliLocal, AuthMethod::Manual],
                    env_var_name: None,
                    already_added: has_provider("google_gemini"),
                    can_auto_install_hook: false,
                });
            }
            if gemini_dir.join("antigravity").exists()
                || gemini_dir.join("antigravity-cli").exists()
            {
                items.push(DiscoveredItem {
                    id: "ide:google_antigravity".into(),
                    provider_id: "google_antigravity".into(),
                    display_name: "Google Antigravity".into(),
                    source_kind: "ide_installed".into(),
                    source_detail: "~/.gemini/antigravity".into(),
                    recommended_mode: AccountMode::Subscription,
                    recommended_auth: AuthMethod::Manual,
                    auth_options: vec![AuthMethod::Manual],
                    env_var_name: None,
                    already_added: has_provider("google_antigravity"),
                    can_auto_install_hook: false,
                });
            }
        }
    }

    if let Some(appdata) = dirs::config_dir() {
        if appdata.join("Cursor").exists() {
            items.push(DiscoveredItem {
                id: "ide:cursor".into(),
                provider_id: "cursor".into(),
                display_name: "Cursor IDE".into(),
                source_kind: "ide_installed".into(),
                source_detail: "%APPDATA%\\Cursor".into(),
                recommended_mode: AccountMode::Subscription,
                recommended_auth: AuthMethod::Manual,
                auth_options: vec![AuthMethod::Manual, AuthMethod::AdminKey],
                env_var_name: None,
                already_added: has_provider("cursor"),
                can_auto_install_hook: false,
            });
        }
        if appdata.join("Windsurf").exists() {
            items.push(DiscoveredItem {
                id: "ide:windsurf".into(),
                provider_id: "windsurf".into(),
                display_name: "Windsurf IDE".into(),
                source_kind: "ide_installed".into(),
                source_detail: "%APPDATA%\\Windsurf".into(),
                recommended_mode: AccountMode::Subscription,
                recommended_auth: AuthMethod::Manual,
                auth_options: vec![AuthMethod::Manual, AuthMethod::AdminKey],
                env_var_name: None,
                already_added: has_provider("windsurf"),
                can_auto_install_hook: false,
            });
        }
        if appdata.join("GitHub CLI").join("hosts.yml").exists() {
            items.push(DiscoveredItem {
                id: "cli:github_copilot".into(),
                provider_id: "github_copilot".into(),
                display_name: "GitHub CLI / Copilot".into(),
                source_kind: "cli_installed".into(),
                source_detail: "GitHub CLI hosts.yml".into(),
                recommended_mode: AccountMode::Subscription,
                recommended_auth: AuthMethod::Manual,
                auth_options: vec![AuthMethod::Oauth, AuthMethod::Manual],
                env_var_name: None,
                already_added: has_provider("github_copilot"),
                can_auto_install_hook: false,
            });
        }
    }

    let env_specs: &[(&str, &str, &str, AccountMode, AuthMethod)] = &[
        ("OPENAI_ADMIN_KEY", "openai_chatgpt", "OpenAI Admin API", AccountMode::Api, AuthMethod::AdminKey),
        ("ANTHROPIC_ADMIN_KEY", "anthropic_claude", "Anthropic Admin API", AccountMode::Api, AuthMethod::AdminKey),
        ("DEEPSEEK_API_KEY", "deepseek", "DeepSeek API", AccountMode::Api, AuthMethod::ApiKey),
        ("OPENROUTER_API_KEY", "openrouter", "OpenRouter API", AccountMode::Api, AuthMethod::ApiKey),
        ("ZAI_API_KEY", "zhipu_glm", "Zhipu Z.ai GLM", AccountMode::Subscription, AuthMethod::ApiKey),
        ("ZHIPU_API_KEY", "zhipu_glm", "Zhipu BigModel GLM", AccountMode::Subscription, AuthMethod::ApiKey),
        ("MOONSHOT_API_KEY", "kimi_moonshot", "Kimi Moonshot API", AccountMode::Api, AuthMethod::ApiKey),
        ("GEMINI_API_KEY", "google_ai_studio", "Google AI Studio", AccountMode::Api, AuthMethod::ApiKey),
        ("GOOGLE_API_KEY", "google_ai_studio", "Google AI Studio", AccountMode::Api, AuthMethod::ApiKey),
        ("DASHSCOPE_API_KEY", "qwen_dashscope", "Qwen DashScope", AccountMode::Api, AuthMethod::ApiKey),
        ("XAI_API_KEY", "xai_grok", "xAI Grok API", AccountMode::Api, AuthMethod::AdminKey),
        ("MISTRAL_API_KEY", "mistral_ai", "Mistral AI API", AccountMode::Api, AuthMethod::AdminKey),
        ("PERPLEXITY_API_KEY", "perplexity", "Perplexity API", AccountMode::Api, AuthMethod::AdminKey),
    ];

    for (var, pid, name, mode, auth) in env_specs {
        if let Ok(val) = std::env::var(var) {
            if !val.trim().is_empty() {
                items.push(DiscoveredItem {
                    id: format!("env:{var}"),
                    provider_id: (*pid).into(),
                    display_name: (*name).into(),
                    source_kind: "env_var".into(),
                    source_detail: format!("{var} ({})", mask_secret_preview(&val)),
                    recommended_mode: *mode,
                    recommended_auth: *auth,
                    auth_options: vec![*auth],
                    env_var_name: Some((*var).into()),
                    already_added: has_provider(pid),
                    can_auto_install_hook: false,
                });
            }
        }
    }

    items
}

pub fn list_quick_presets() -> Vec<QuickPreset> {
    vec![
        QuickPreset {
            id: "claude_pro".into(),
            provider_id: "anthropic_claude".into(),
            title: "Claude Pro".into(),
            subtitle_tr: "5 saatlik pencere + abonelik takibi (CLI veya OAuth2 seçilebilir)".into(),
            subtitle_en: "5-hour window + subscription tracking (CLI or OAuth2 option)".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::Oauth],
            plan_name: "Claude Pro".into(),
            price_amount: 20.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "claude_max".into(),
            provider_id: "anthropic_claude".into(),
            title: "Claude Max (5x · $100)".into(),
            subtitle_tr: "5x yüksek kota · 5 saatlik + haftalık pencere ($100/ay)".into(),
            subtitle_en: "5x higher usage · 5-hour + weekly quota ($100/mo)".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::Oauth],
            plan_name: "Claude Max 5x".into(),
            price_amount: 100.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "claude_max_20x".into(),
            provider_id: "anthropic_claude".into(),
            title: "Claude Max (20x · $200)".into(),
            subtitle_tr: "20x maksimum kota · 5 saatlik + haftalık pencere ($200/ay)".into(),
            subtitle_en: "20x max usage · 5-hour + weekly quota ($200/mo)".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::Oauth],
            plan_name: "Claude Max 20x".into(),
            price_amount: 200.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "claude_code_cli".into(),
            provider_id: "claude_code".into(),
            title: "Claude Code (CLI Hook)".into(),
            subtitle_tr: "Tek tıkla ~/.claude statusLine köprüsü kurup canlı 5s/haftalık veri çeker".into(),
            subtitle_en: "1-click ~/.claude statusLine bridge for live 5h/weekly quotas".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::CliLocal, AuthMethod::AdminKey],
            plan_name: "Claude Code".into(),
            price_amount: 0.0,
            currency: "USD".into(),
            billing_cycle: "free".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "chatgpt_plus".into(),
            provider_id: "openai_chatgpt".into(),
            title: "ChatGPT Plus".into(),
            subtitle_tr: "5 saatlik kullanım kotası ve $20/ay abonelik takibi".into(),
            subtitle_en: "5-hour usage window & $20/mo subscription tracking".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual],
            plan_name: "ChatGPT Plus".into(),
            price_amount: 20.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Messages,
            default_limit: 80.0,
        },
        QuickPreset {
            id: "chatgpt_pro".into(),
            provider_id: "openai_chatgpt".into(),
            title: "ChatGPT Pro".into(),
            subtitle_tr: "Pro plan aboneliği ($200/ay) ve haftalık pencere".into(),
            subtitle_en: "Pro subscription ($200/mo) & weekly pool".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual],
            plan_name: "ChatGPT Pro".into(),
            price_amount: 200.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Weekly,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "codex_cli".into(),
            provider_id: "openai_codex".into(),
            title: "OpenAI Codex (CLI)".into(),
            subtitle_tr: "~/.codex yerel oturumlarından 5 saatlik & haftalık takip".into(),
            subtitle_en: "5-hour & weekly tracking via ~/.codex local sessions".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::CliLocal, AuthMethod::AdminKey],
            plan_name: "Codex CLI".into(),
            price_amount: 0.0,
            currency: "USD".into(),
            billing_cycle: "free".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "gemini_pro".into(),
            provider_id: "google_gemini".into(),
            title: "Google Gemini AI Pro".into(),
            subtitle_tr: "Gemini CLI veya Google AI Pro aboneliği ($19.99/ay)".into(),
            subtitle_en: "Gemini CLI or Google AI Pro subscription ($19.99/mo)".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::CliLocal, AuthMethod::Manual],
            plan_name: "Google AI Pro".into(),
            price_amount: 19.99,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Daily,
            default_unit: QuotaUnit::Requests,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "google_antigravity".into(),
            provider_id: "google_antigravity".into(),
            title: "Google Antigravity".into(),
            subtitle_tr: "Antigravity IDE / CLI aboneliği ve manuel kota takibi ($19.99/ay)".into(),
            subtitle_en: "Antigravity IDE / CLI subscription & manual quota tracking ($19.99/mo)".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual],
            plan_name: "Google AI Pro / Antigravity".into(),
            price_amount: 19.99,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "glm_coding_pro".into(),
            provider_id: "zhipu_glm".into(),
            title: "GLM Coding Plan".into(),
            subtitle_tr: "Z.ai / BigModel 5 saatlik ve haftalık kodlama kotası".into(),
            subtitle_en: "Z.ai / BigModel 5-hour & weekly coding quota".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::ApiKey, AuthMethod::Manual],
            plan_name: "GLM Coding Pro".into(),
            price_amount: 15.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::FiveHour,
            default_unit: QuotaUnit::Percent,
            default_limit: 100.0,
        },
        QuickPreset {
            id: "copilot_pro".into(),
            provider_id: "github_copilot".into(),
            title: "GitHub Copilot Pro".into(),
            subtitle_tr: "Aylık premium istek kotası veya Org OAuth2 bağlantısı".into(),
            subtitle_en: "Monthly premium requests or Org OAuth2 connection".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Oauth, AuthMethod::Manual],
            plan_name: "Copilot Pro".into(),
            price_amount: 10.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Monthly,
            default_unit: QuotaUnit::Requests,
            default_limit: 300.0,
        },
        QuickPreset {
            id: "cursor_pro".into(),
            provider_id: "cursor".into(),
            title: "Cursor Pro".into(),
            subtitle_tr: "Cursor IDE aylık kullanım ve $20/ay abonelik takibi".into(),
            subtitle_en: "Cursor IDE monthly usage & $20/mo subscription".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::AdminKey],
            plan_name: "Cursor Pro".into(),
            price_amount: 20.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Monthly,
            default_unit: QuotaUnit::Requests,
            default_limit: 500.0,
        },
        QuickPreset {
            id: "windsurf_pro".into(),
            provider_id: "windsurf".into(),
            title: "Windsurf Pro".into(),
            subtitle_tr: "Windsurf aylık kredi kotası ve $15/ay abonelik".into(),
            subtitle_en: "Windsurf monthly credit quota & $15/mo subscription".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::AdminKey],
            plan_name: "Windsurf Pro".into(),
            price_amount: 15.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Monthly,
            default_unit: QuotaUnit::Credits,
            default_limit: 500.0,
        },
        QuickPreset {
            id: "perplexity_pro".into(),
            provider_id: "perplexity".into(),
            title: "Perplexity Pro".into(),
            subtitle_tr: "Günlük Pro arama kotası ve $20/ay abonelik".into(),
            subtitle_en: "Daily Pro search quota & $20/mo subscription".into(),
            account_mode: AccountMode::Subscription,
            auth_options: vec![AuthMethod::Manual, AuthMethod::AdminKey],
            plan_name: "Perplexity Pro".into(),
            price_amount: 20.0,
            currency: "USD".into(),
            billing_cycle: "monthly".into(),
            default_window: WindowType::Daily,
            default_unit: QuotaUnit::Requests,
            default_limit: 300.0,
        },
    ]
}

const CLAUDE_STATUSLINE_SCRIPT: &str = r#"import fs from "node:fs";
import os from "node:os";
import path from "node:path";

let raw = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  raw += chunk;
});
process.stdin.on("end", () => {
  const dir = path.join(os.homedir(), ".claude");
  const outPath = path.join(dir, "ai-pulse-status.json");
  try {
    const next = JSON.parse(raw || "{}");
    if (!next.rate_limits && fs.existsSync(outPath)) {
      try {
        const prev = JSON.parse(fs.readFileSync(outPath, "utf8"));
        if (prev.rate_limits) next.rate_limits = prev.rate_limits;
      } catch {}
    }
    fs.writeFileSync(outPath, JSON.stringify(next, null, 2), "utf8");
    const rl = next.rate_limits || {};
    const parts = [];
    if (rl.five_hour && typeof rl.five_hour.used_percentage === "number") {
      parts.push(`5h:${Math.max(0, Math.round(100 - rl.five_hour.used_percentage))}%`);
    }
    if (rl.seven_day && typeof rl.seven_day.used_percentage === "number") {
      parts.push(`7d:${Math.max(0, Math.round(100 - rl.seven_day.used_percentage))}%`);
    }
    if (parts.length > 0) process.stdout.write(`AI Pulse ${parts.join(" ")}`);
  } catch {}
});
"#;

/// Safely merges AI Pulse `statusLine` hook into `~/.claude/settings.json` without removing existing settings.
pub fn merge_claude_statusline_json(
    existing_raw: Option<&str>,
    command: &str,
) -> AppResult<String> {
    let mut root: Value = match existing_raw {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(raw)?,
        _ => serde_json::json!({}),
    };
    let obj = root
        .as_object_mut()
        .ok_or_else(|| AppError::Validation("settings.json root must be a JSON object".into()))?;

    obj.insert(
        "statusLine".into(),
        serde_json::json!({
            "type": "command",
            "command": command
        }),
    );

    Ok(serde_json::to_string_pretty(&root)?)
}

pub fn install_claude_code_hook() -> AppResult<String> {
    let claude_dir: PathBuf = dirs::home_dir()
        .map(|h| h.join(".claude"))
        .ok_or_else(|| AppError::Internal("Cannot resolve user home directory".into()))?;
    std::fs::create_dir_all(&claude_dir)?;

    let script_path = claude_dir.join("ai-pulse-statusline.mjs");
    std::fs::write(&script_path, CLAUDE_STATUSLINE_SCRIPT)?;
    let script_forward = script_path.to_string_lossy().replace('\\', "/");
    let command = format!("node \"{script_forward}\"");

    let settings_path = claude_dir.join("settings.json");
    let existing = if settings_path.exists() {
        let raw = std::fs::read_to_string(&settings_path)?;
        let backup = claude_dir.join("settings.json.aipulse.bak");
        let _ = std::fs::write(&backup, &raw);
        Some(raw)
    } else {
        None
    };

    let merged = merge_claude_statusline_json(existing.as_deref(), &command)?;
    std::fs::write(&settings_path, merged)?;
    Ok(settings_path.to_string_lossy().to_string())
}

/// Hardcoded allowlist of official usage/billing URLs for all 18 platforms.
pub fn official_portal_url(provider_id: &str) -> Option<&'static str> {
    match provider_id {
        "openai_chatgpt" => Some("https://chatgpt.com/#settings/Subscription"),
        "openai_codex" => Some("https://chatgpt.com/codex/settings/usage"),
        "anthropic_claude" | "claude_code" => Some("https://claude.ai/settings/usage"),
        "google_gemini" => Some("https://gemini.google.com/app"),
        "google_ai_studio" => Some("https://aistudio.google.com/app/plan_information"),
        "google_antigravity" => Some("https://antigravity.google"),
        "zhipu_glm" => Some("https://z.ai/manage-apikey/rate-limits"),
        "deepseek" => Some("https://platform.deepseek.com/usage"),
        "qwen_dashscope" => Some("https://bailian.console.aliyun.com/"),
        "kimi_moonshot" => Some("https://platform.moonshot.ai/console/account"),
        "github_copilot" => Some("https://github.com/settings/copilot"),
        "cursor" => Some("https://www.cursor.com/settings"),
        "windsurf" => Some("https://windsurf.com/subscription/usage"),
        "openrouter" => Some("https://openrouter.ai/settings/credits"),
        "xai_grok" => Some("https://console.x.ai/"),
        "mistral_ai" => Some("https://console.mistral.ai/billing"),
        "perplexity" => Some("https://www.perplexity.ai/settings/account"),
        _ => None,
    }
}

pub fn open_official_portal(provider_id: &str) -> AppResult<String> {
    let url = official_portal_url(provider_id)
        .ok_or_else(|| AppError::NotFound(format!("Unknown provider portal: {provider_id}")))?;

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(url)
            .spawn()
            .map_err(|e| AppError::Io(e.to_string()))?;
    }
    Ok(url.to_string())
}

/// Returns OAuth2 PKCE authorize URL template for OAuth2-capable providers.
pub fn oauth_authorize_endpoint(provider_id: &str) -> Option<(&'static str, &'static str)> {
    match provider_id {
        "anthropic_claude" | "claude_code" => {
            Some(("https://auth.claude.com/oauth/authorize", "org:admin user:profile"))
        }
        "google_ai_studio" | "google_gemini" => Some((
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://www.googleapis.com/auth/monitoring.read",
        )),
        "github_copilot" => Some(("https://github.com/login/oauth/authorize", "read:org manage_billing:copilot")),
        _ => None,
    }
}

pub fn build_oauth_authorize_url(
    provider_id: &str,
    client_id: &str,
    redirect_port: u16,
    state: &str,
) -> AppResult<String> {
    let (base, scope) = oauth_authorize_endpoint(provider_id)
        .ok_or_else(|| AppError::Validation(format!("{provider_id} does not expose public OAuth2 authorize URL")))?;
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err(AppError::Validation("OAuth2 Client ID cannot be empty".into()));
    }
    let redirect = format!("http://127.0.0.1:{redirect_port}/callback");
    let encoded_scope = scope.replace(' ', "%20").replace(':', "%3A").replace('/', "%2F");
    let encoded_redirect = redirect.replace(':', "%3A").replace('/', "%2F");
    Ok(format!(
        "{base}?response_type=code&client_id={cid}&redirect_uri={encoded_redirect}&scope={encoded_scope}&state={state}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secret_preview_safely() {
        let masked = mask_secret_preview("sk-proj-1234567890abcdef");
        assert!(masked.starts_with("sk-p"));
        assert!(masked.ends_with("cdef"));
        assert!(!masked.contains("1234567890"));
    }

    #[test]
    fn allowlist_covers_all_18_providers() {
        for pid in [
            "openai_chatgpt", "openai_codex", "anthropic_claude", "claude_code",
            "google_gemini", "google_ai_studio", "google_antigravity", "zhipu_glm",
            "deepseek", "qwen_dashscope", "kimi_moonshot", "github_copilot",
            "cursor", "windsurf", "openrouter", "xai_grok", "mistral_ai", "perplexity",
        ] {
            let url = official_portal_url(pid).expect("portal URL missing");
            assert!(url.starts_with("https://"));
        }
    }

    #[test]
    fn merges_claude_statusline_preserving_existing_keys() {
        let existing = r#"{"theme":"dark","permissions":{"allow":["Bash"]}}"#;
        let merged =
            merge_claude_statusline_json(Some(existing), "node \"C:/Users/demo/.claude/ai-pulse-statusline.mjs\"")
                .expect("merge");
        let parsed: Value = serde_json::from_str(&merged).unwrap();
        assert_eq!(parsed["theme"], "dark");
        assert!(parsed["permissions"]["allow"].is_array());
        assert_eq!(parsed["statusLine"]["type"], "command");
        assert!(parsed["statusLine"]["command"]
            .as_str()
            .unwrap()
            .contains("ai-pulse-statusline.mjs"));
    }

    #[test]
    fn presets_include_claude_max_100_and_200() {
        let presets = list_quick_presets();
        let max_5x = presets.iter().find(|p| p.id == "claude_max").expect("claude_max missing");
        let max_20x = presets.iter().find(|p| p.id == "claude_max_20x").expect("claude_max_20x missing");
        assert_eq!(max_5x.price_amount, 100.0);
        assert_eq!(max_20x.price_amount, 200.0);
    }
}
