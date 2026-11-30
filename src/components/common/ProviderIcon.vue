<script setup lang="ts">
defineProps<{
  providerId: string;
  size?: number;
}>();
</script>

<template>
  <svg
    :width="size ?? 16"
    :height="size ?? 16"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.75"
    stroke-linecap="round"
    stroke-linejoin="round"
    class="shrink-0"
    aria-hidden="true"
  >
    <!-- OpenAI ChatGPT: geometric hexagon ring -->
    <template v-if="providerId === 'openai_chatgpt'">
      <path d="M12 3l7.5 4.33v8.66L12 20.33 4.5 16V7.33L12 3z" />
      <circle cx="12" cy="12" r="2.5" />
    </template>

    <!-- OpenAI Codex: terminal chevron + hexagon -->
    <template v-else-if="providerId === 'openai_codex'">
      <rect x="3" y="4" width="18" height="16" rx="2.5" />
      <path d="M7.5 9.5L10.5 12l-3 2.5" />
      <path d="M13 14.5h3.5" />
    </template>

    <!-- Anthropic Claude: burst / spark -->
    <template v-else-if="providerId === 'anthropic_claude'">
      <path d="M12 3v18M4.5 7.5l15 9M19.5 7.5l-15 9" />
    </template>

    <!-- Claude Code: slash spark in terminal -->
    <template v-else-if="providerId === 'claude_code'">
      <rect x="3" y="4" width="18" height="16" rx="2.5" />
      <path d="M9.5 15.5l5-7" />
      <path d="M14.5 9.5l1.5 1.5-1.5 1.5" />
    </template>

    <!-- Google Gemini: 4-point star -->
    <template v-else-if="providerId === 'google_gemini'">
      <path d="M12 2.5c1.2 5.2 4.3 8.3 9.5 9.5-5.2 1.2-8.3 4.3-9.5 9.5-1.2-5.2-4.3-8.3-9.5-9.5 5.2-1.2 8.3-4.3 9.5-9.5z" />
    </template>

    <!-- Google AI Studio: prism / nodes -->
    <template v-else-if="providerId === 'google_ai_studio'">
      <path d="M12 3.5l8 14.5H4L12 3.5z" />
      <circle cx="12" cy="13" r="1.5" />
    </template>

    <!-- Zhipu AI GLM: geometric Z diamond -->
    <template v-else-if="providerId === 'zhipu_glm'">
      <path d="M6 6h12L6 18h12" />
    </template>

    <!-- DeepSeek: wave / sonar arc -->
    <template v-else-if="providerId === 'deepseek'">
      <circle cx="12" cy="12" r="8.5" />
      <path d="M8.5 13c1.5-2.5 5.5-2.5 7 0" />
      <circle cx="10" cy="9.5" r="0.8" fill="currentColor" />
      <circle cx="14" cy="9.5" r="0.8" fill="currentColor" />
    </template>

    <!-- Qwen: orbital Q -->
    <template v-else-if="providerId === 'qwen_dashscope'">
      <circle cx="11.5" cy="11.5" r="7" />
      <path d="M15 15l4.5 4.5" />
    </template>

    <!-- Kimi: crescent moon -->
    <template v-else-if="providerId === 'kimi_moonshot'">
      <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z" />
    </template>

    <!-- GitHub Copilot: visor -->
    <template v-else-if="providerId === 'github_copilot'">
      <rect x="4" y="7" width="16" height="10" rx="4" />
      <path d="M9.5 11.5v1.5M14.5 11.5v1.5" />
      <path d="M8 7V5.5M16 7V5.5" />
    </template>

    <!-- Cursor: pointer cube -->
    <template v-else-if="providerId === 'cursor'">
      <path d="M5 4l14 6.5-6 2-2 6L5 4z" />
    </template>

    <!-- Windsurf: flowing wave blades -->
    <template v-else-if="providerId === 'windsurf'">
      <path d="M4 9c3.5-3 6.5 3 10 0 2-1.7 4-1.7 6 0" />
      <path d="M4 15c3.5-3 6.5 3 10 0 2-1.7 4-1.7 6 0" />
    </template>

    <!-- OpenRouter: branching routes -->
    <template v-else-if="providerId === 'openrouter'">
      <circle cx="6" cy="12" r="2" />
      <circle cx="18" cy="6.5" r="2" />
      <circle cx="18" cy="17.5" r="2" />
      <path d="M8 12h4l4-5M12 12l4 5" />
    </template>

    <!-- xAI Grok: minimal slash X -->
    <template v-else-if="providerId === 'xai_grok'">
      <path d="M5 5l14 14M19 5L5 19" />
    </template>

    <!-- Mistral AI: stepped M bars -->
    <template v-else-if="providerId === 'mistral_ai'">
      <path d="M4 6h4v12H4zM16 6h4v12h-4zM10 10h4v8h-4z" />
    </template>

    <!-- Perplexity: compass / search star -->
    <template v-else-if="providerId === 'perplexity'">
      <path d="M12 3v18M5 8l14 8M19 8L5 16" />
      <rect x="6.5" y="6.5" width="11" height="11" rx="1" />
    </template>

    <!-- Google Antigravity: floating orbit ring + core -->
    <template v-else-if="providerId === 'google_antigravity'">
      <path d="M12 4l6.5 13.5H5.5L12 4z" />
      <path d="M4.5 14.5c2.5 2 12.5 2 15 0" />
      <circle cx="12" cy="11.5" r="1.5" />
    </template>

    <!-- Fallback -->
    <template v-else>
      <circle cx="12" cy="12" r="7" />
      <circle cx="12" cy="12" r="2" fill="currentColor" />
    </template>
  </svg>
</template>
