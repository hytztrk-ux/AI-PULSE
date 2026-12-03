
<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI Pulse

A small, monochrome Windows desktop widget that shows your AI subscription limits, rolling quotas, API credit balances and CLI usage in one place.

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a> · <a href="README.zh-CN.md">简体中文</a></p>

</div>

If you pay for ChatGPT, Claude, Gemini or Cursor and also keep API keys for OpenRouter or DeepSeek, finding out how much of each you have left usually means opening a tab per provider. AI Pulse puts those numbers in one window: 5-hour rolling windows, daily, weekly and monthly limits, per-model caps, API credit balances and what your subscriptions cost per month.

Subscription quotas (messages, percentages, requests) and pay-as-you-go balances are shown separately. They use different units, so the app never adds them up into a single percentage.

Each number carries a label that says where it came from: `Verified`, `Estimated`, `Manual`, `Unavailable` or `Disconnected`. The app does not invent values, scrape browser cookies, or get around CAPTCHA or two-factor prompts.

Everything stays on your machine. Keys are stored in Windows Credential Manager and DPAPI, wiped from memory with `zeroize` after use, and removed from logs and error messages. There is no telemetry and no cloud backend.

## The widget

By default the widget is a pill about 32 px tall with a mark, a percentage and a thin status bar for each provider. It is meant to sit on screen while you work.

| Option | What it does |
| :--- | :--- |
| Pill, compact or expanded | Pill is the default; switch from the right-click menu |
| Lock position | Stops accidental drags from moving it |
| Always on top | Toggle from settings, the tray icon or the right-click menu |
| Click-through | Clicks pass through to the window underneath; `Ctrl+Shift+P` toggles it |
| No focus stealing | Uses Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW`, so it stays out of the taskbar and `Alt+Tab` |
| Multiple monitors | Stays inside the current monitor's work area and comes back after display changes |

## Adding accounts

1. Scan the PC. A read-only scan finds installed CLIs and IDEs (`~/.claude`, `~/.codex`, `~/.gemini`, Cursor, Windsurf, GitHub CLI) and API keys in the usual environment variables. Keys are masked in Rust and never reach the JavaScript side.
2. Connect through the CLI or OAuth2. For Claude Code, the app can add a `statusLine` hook to `~/.claude/settings.json`; it keeps your existing settings and writes a `.bak` copy first. OAuth2 is used where the provider supports it.
3. Pick a subscription preset. ChatGPT Plus/Pro, Claude Pro/Max, Gemini AI Pro, GLM Coding Plan, Copilot Pro, Cursor Pro, Windsurf Pro and Perplexity Pro can be added in one click, each with a link to the provider's own usage page.

## Supported providers (17)

| Provider | How the data is read | Data source label |
| :--- | :--- | :--- |
| OpenAI ChatGPT | Organization Costs & Usage Admin API / manual | `Verified` (org) · `Manual` (Plus/Pro) |
| OpenAI Codex | Opt-in `~/.codex/sessions` CLI logs / Admin API | `Estimated` (CLI) · `Verified` (Admin) |
| Anthropic Claude | Analytics Cost & Usage Admin API / OAuth2 / manual | `Verified` (org) · `Manual` (Pro/Max) |
| Claude Code | `statusLine` hook + opt-in `~/.claude` logs | `Verified` (hook) · `Estimated` (logs) |
| Google Gemini | Opt-in `~/.gemini` CLI / manual for AI Pro and Ultra | `Manual` / `Unavailable` |
| Google AI Studio | Cloud Monitoring API (`OAuth2` + GCP project) / key check | `Verified` (GCP) · `Unavailable` (free tier) |
| Zhipu AI GLM | Z.ai and BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| DeepSeek | `GET https://api.deepseek.com/user/balance` | `Verified` |
| Qwen (DashScope) | Regional key check / manual for Coding Plan | `Manual` / `Unavailable` |
| Kimi (Moonshot) | `GET /v1/users/me/balance` (global and CN) | `Verified` |
| GitHub Copilot | Org AI Credits & Billing REST API / manual for Pro | `Verified` (org) · `Manual` (personal) |
| Cursor | Team Spend Admin API (`POST /teams/spend`) / manual | `Verified` (team) · `Manual` (Pro) |
| Windsurf | Team credit balance service key / manual | `Verified` (team) · `Manual` (Pro) |
| OpenRouter | `GET /api/v1/key` and `GET /api/v1/credits` | `Verified` |
| xAI Grok | Management Billing Info API / manual for SuperGrok | `Verified` (team) · `Manual` (consumer) |
| Mistral AI | Enterprise Admin Usage API / manual | `Verified` (enterprise) · `Manual` |
| Perplexity | Org Usage Analytics API / manual for Pro | `Verified` (org) · `Manual` (Pro) |

## How it works

```mermaid
flowchart LR
    UI["Vue 3 + TS UI (Dashboard & Pill Widget)"] <--> IPC["Tauri 2 IPC & Event Bus"]
    IPC --> TRAY["System Tray & Autostart"]
    IPC --> WMAN["Win32 Widget Manager"]
    IPC --> SYNC["Tokio Sync Engine (Semaphore + Exponential Backoff)"]
    SYNC --> REG["17x Independent Provider Adapters"]
    SYNC --> NOTIF["Windows Toast Engine (Deduplicated)"]
    REG --> CRED["Windows Credential Manager + DPAPI"]
    SYNC --> DB["Local SQLite (WAL Mode)"]
```

The app refreshes in the background every 1, 5, 10, 15 or 30 minutes, or only when you ask. Each provider has its own lock, failed requests back off from 30 seconds up to 30 minutes (respecting `Retry-After`), and when you are offline it keeps showing the last verified numbers.

There are seven notification rules: below 25%, below 10%, used up, reset, renewal coming up, low API balance and disconnected. Each one fires once per event; the app records sent notifications in SQLite.

Colors follow the remaining share: green from 50 to 100%, yellow from 25 to 49%, orange from 10 to 24%, red below 10%, gray when the data is unavailable. The number is always shown next to the color.

## Measured on v0.1.0

Taken from the Windows x64 release build.

| What | Value |
| :--- | :--- |
| Unit and security audit tests | `19 / 19` passing (`cargo test --offline`) |
| Widget JS bundle (`widget.html`) | `19.83 kB` (`5.43 kB` gzip) |
| Dashboard JS bundle (`index.html`) | `95.33 kB` (`23.83 kB` gzip) |
| Release binary (`ai-pulse.exe`) | `8.05 MiB` (stripped, ThinLTO) |
| NSIS installer (`x64-setup.exe`) | `2.76 MiB` |
| MSI installers (`tr-TR` and `en-US`) | `3.72 MiB` each |
| Rust core memory, idle for 5 s | `28.9 MB` working set · `6.5 MB` private |
| WebView2 process with the dashboard open | `137.9 MB` working set; closing the dashboard to the tray destroys it (`release_memory_on_close`) |

## Building

You need Windows 10 or 11 with:

- Rust `1.80+` (`x86_64-pc-windows-msvc`) and Visual Studio Build Tools
- Node.js `20+` and `pnpm`
- WebView2 Runtime (included in Windows 11)

```powershell
# Install frontend dependencies
pnpm install

# Run in development mode (Dashboard + Desktop Pill Widget + System Tray)
pnpm tauri dev

# Typecheck & build frontend bundles
pnpm run typecheck
pnpm run build

# Run Rust unit, parser, database & security audit tests
cargo test --manifest-path "src-tauri/Cargo.toml" --offline --all-targets

# Build production EXE (NSIS) & MSI (WiX) installers
pnpm tauri build --bundles nsis,msi
```

## License

MIT. See [LICENSE](LICENSE).
