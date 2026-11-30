use std::collections::HashMap;
use std::sync::Arc;

use super::adapters_extended::{
    CursorAdapter, DeepSeekAdapter, GitHubCopilotAdapter, KimiMoonshotAdapter, MistralAiAdapter,
    OpenRouterAdapter, PerplexityAdapter, QwenDashScopeAdapter, WindsurfAdapter, XaiGrokAdapter,
};
use super::adapters_mvp::{
    AnthropicClaudeAdapter, ClaudeCodeAdapter, GoogleAiStudioAdapter, GoogleAntigravityAdapter,
    GoogleGeminiAdapter, OpenAiChatGptAdapter, OpenAiCodexAdapter, ZhipuGlmAdapter,
};
use super::{ProviderAdapter, ProviderMetadata};

pub struct ProviderRegistry {
    adapters: HashMap<String, Arc<dyn ProviderAdapter>>,
    order: Vec<String>,
}

impl ProviderRegistry {
    pub fn with_defaults() -> Self {
        let mut registry = Self {
            adapters: HashMap::new(),
            order: Vec::new(),
        };

        let all: Vec<Arc<dyn ProviderAdapter>> = vec![
            Arc::new(OpenAiChatGptAdapter),
            Arc::new(OpenAiCodexAdapter),
            Arc::new(AnthropicClaudeAdapter),
            Arc::new(ClaudeCodeAdapter),
            Arc::new(GoogleGeminiAdapter),
            Arc::new(GoogleAiStudioAdapter),
            Arc::new(GoogleAntigravityAdapter),
            Arc::new(ZhipuGlmAdapter),
            Arc::new(DeepSeekAdapter),
            Arc::new(QwenDashScopeAdapter),
            Arc::new(KimiMoonshotAdapter),
            Arc::new(GitHubCopilotAdapter),
            Arc::new(CursorAdapter),
            Arc::new(WindsurfAdapter),
            Arc::new(OpenRouterAdapter),
            Arc::new(XaiGrokAdapter),
            Arc::new(MistralAiAdapter),
            Arc::new(PerplexityAdapter),
        ];

        for adapter in all {
            let id = adapter.metadata().id.clone();
            registry.order.push(id.clone());
            registry.adapters.insert(id, adapter);
        }
        registry
    }

    pub fn list_metadata(&self) -> Vec<ProviderMetadata> {
        self.order
            .iter()
            .filter_map(|id| self.adapters.get(id).map(|a| a.metadata()))
            .collect()
    }

    pub fn get(&self, provider_id: &str) -> Option<Arc<dyn ProviderAdapter>> {
        self.adapters.get(provider_id).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::ProviderRegistry;

    #[test]
    fn registry_contains_all_18_required_providers() {
        let reg = ProviderRegistry::with_defaults();
        let list = reg.list_metadata();
        assert_eq!(list.len(), 18);
        for required in [
            "openai_chatgpt",
            "openai_codex",
            "anthropic_claude",
            "claude_code",
            "google_gemini",
            "google_ai_studio",
            "google_antigravity",
            "zhipu_glm",
            "deepseek",
            "qwen_dashscope",
            "kimi_moonshot",
            "github_copilot",
            "cursor",
            "windsurf",
            "openrouter",
            "xai_grok",
            "mistral_ai",
            "perplexity",
        ] {
            let adapter = reg.get(required).expect("Missing provider");
            assert!(adapter.metadata().live_sync_ready, "{required} should be ready");
        }
    }
}
