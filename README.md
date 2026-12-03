<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI PULSE

**Centralized, monochrome Windows desktop monitor for AI subscriptions, rolling quotas, API credit balances, and CLI usage.**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a> · <a href="README.zh-CN.md">简体中文</a></p>

*Built for builders who juggle ChatGPT, Claude, Claude Code, Codex, Gemini, GLM, Cursor, Windsurf, OpenRouter, and API keys without opening 10 browser tabs.*

</div>

---

## Why AI Pulse?

- **One Monochrome Command Center:** Track 5-hour rolling windows, daily/weekly/monthly limits, model-specific caps, API credit balances, and total monthly AI subscription costs in a clean Nothing OS / Linear / Raycast-inspired UI.
- **Zero Misleading Aggregation:** Subscription quotas (messages, percentages, requests) and pay-as-you-go API balances are **strictly separated** — incompatible units are never summed into fake global percentages.
- **Honest Data Provenance:** Every metric is explicitly labeled as `Verified`, `Estimated`, `Manual`, `Unavailable`, or `Disconnected`. No fabricated data, no cookie scraping, no CAPTCHA/MFA bypasses.
- **100% Local & Private:** Secrets live exclusively in **Windows Credential Manager** + **Windows DPAPI**, scrubbed with `zeroize` in memory and redacted from all logs/errors. Zero telemetry. Zero cloud backend.

---

## Non-Intrusive Desktop Widget

Designed to stay out of your way while coding or browsing:

| Mode / Feature | Behavior |
| :--- | :--- |
| **Pill Mode (Default)** | ~32px horizontal capsule with monochrome provider marks, `tabular-nums` percentages, and 2px semantic status bars |
| **Compact & Expanded** | Switch anytime from the native right-click context menu |
| **Pin Position (Lock)** | Lock widget coordinates so accidental drags never move it |
| **Always on Top** | Toggle pinning above active windows via settings, tray, or right-click |
| **Click-Through (Ghost Mode)** | Mouse clicks pass straight through the widget to windows underneath (`Ctrl+Shift+P` to toggle instantly) |
| **Zero Focus Steal** | Uses Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW` — hidden from Taskbar & `Alt+Tab` |
| **Multi-Monitor & DPI Snap** | Clamps safely within active monitor work areas and restores across display changes |

---

## 1-Click Onboarding (`Auto-Scan` · `CLI` · `OAuth2` · `Presets`)

Adding accounts requires minimal friction:

1. **Auto-Scan PC (1-Click):** Read-only scan detects installed CLIs/IDEs (`~/.claude`, `~/.codex`, `~/.gemini`, Cursor, Windsurf, GitHub CLI) and standard environment API keys (masked safely in Rust — raw keys never enter JavaScript).
2. **CLI or OAuth2 Choice:** Pick **Connect via CLI** (with a **1-click `~/.claude/settings.json` `statusLine` hook installer** that preserves existing config and writes a `.bak` backup) or **Connect via OAuth2** where supported.
3. **Quick Subscription Presets + Official Portal Launcher:** Add ChatGPT Plus/Pro, Claude Pro/Max, Gemini AI Pro, GLM Coding Plan, Copilot Pro, Cursor Pro, Windsurf Pro, or Perplexity Pro in one click, with direct links to official usage pages.

---

## Supported Platforms (17 Providers)

| Platform | Primary Integration | Data Provenance |
| :--- | :--- | :--- |
| **OpenAI ChatGPT** | Organization Costs & Usage Admin API / Manual | `Verified` (Org) · `Manual` (Plus/Pro) |
| **OpenAI Codex** | Opt-in `~/.codex/sessions` CLI Logs / Admin API | `Estimated` (CLI) · `Verified` (Admin) |
| **Anthropic Claude** | Analytics Cost & Usage Admin API / OAuth2 / Manual | `Verified` (Org) · `Manual` (Pro/Max) |
| **Claude Code** | 1-Click `statusLine` Hook + Opt-in `~/.claude` Logs | `Verified` (Hook) · `Estimated` (Logs) |
| **Google Gemini** | Opt-in `~/.gemini` CLI / Manual AI Pro & Ultra | `Manual` / `Unavailable` |
| **Google AI Studio** | Cloud Monitoring API (`OAuth2` + GCP Project) / Key Check | `Verified` (GCP) · `Unavailable` (Free) |
| **Zhipu AI GLM** | Z.ai & BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| **DeepSeek** | `GET https://api.deepseek.com/user/balance` | `Verified` |
| **Qwen (DashScope)** | Regional Key Check / Manual Coding Plan | `Manual` / `Unavailable` |
| **Kimi (Moonshot)** | `GET /v1/users/me/balance` (Global & CN) | `Verified` |
| **GitHub Copilot** | Org AI Credits & Billing REST API / Manual Pro | `Verified` (Org) · `Manual` (Personal) |
| **Cursor** | Team Spend Admin API (`POST /teams/spend`) / Manual | `Verified` (Team) · `Manual` (Pro) |
| **Windsurf** | Team Credit Balance Service Key / Manual | `Verified` (Team) · `Manual` (Pro) |
| **OpenRouter** | `GET /api/v1/key` & `GET /api/v1/credits` | `Verified` |
| **xAI Grok** | Management Billing Info API / Manual SuperGrok | `Verified` (Team) · `Manual` (Consumer) |
| **Mistral AI** | Enterprise Admin Usage API / Manual | `Verified` (Enterprise) · `Manual` |
| **Perplexity** | Org Usage Analytics API / Manual Pro | `Verified` (Org) · `Manual` (Pro) |

---

## Architecture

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

### Core Guarantees
- **Background Sync & Rate Limits:** Configurable (`1 / 5 / 10 / 15 / 30 min` or `Manual`), per-provider concurrency lock, exponential backoff (`30s` up to `30m`, honoring `Retry-After`), and offline fallback preserving last verified data.
- **Native Windows Notifications:** 7 configurable alert rules (`<25%`, `<10%`, exhausted, reset, renewal approaching, critical API balance, disconnected) strictly deduplicated in SQLite.
- **Health Color + Text Standard:** Green (`50–100%`), Yellow (`25–49%`), Orange (`10–24%`), Red (`0–9%`), Gray (`Unavailable`).

---

## Measured Build & Performance Metrics

Measured directly from the production Windows x64 release build (`v0.1.0`):

| Metric | Measured Value |
| :--- | :--- |
| **Unit & Security Audit Tests** | `19 / 19` passing (`cargo test --offline`) |
| **Widget JS Bundle (`widget.html`)** | `19.83 kB` (`5.43 kB` gzip) |
| **Dashboard JS Bundle (`index.html`)** | `95.33 kB` (`23.83 kB` gzip) |
| **Release Binary (`ai-pulse.exe`)** | `8.05 MiB` (stripped, ThinLTO) |
| **NSIS Installer (`x64-setup.exe`)** | `2.76 MiB` |
| **MSI Installers (`tr-TR` & `en-US`)** | `3.72 MiB` each |
| **Rust Core Memory (5s idle)** | `28.9 MB` Working Set · `6.5 MB` Private |
| **Child WebView2 Process (Dashboard open)** | `137.9 MB` Working Set (`release_memory_on_close` destroys Dashboard WebView2 when minimized to tray) |

---

## Development & Packaging

### Prerequisites (Windows 10 / 11)
- Rust (`1.80+`, `x86_64-pc-windows-msvc`) + Visual Studio Build Tools
- Node.js (`20+`) & `pnpm`
- WebView2 Runtime (built into Windows 11)

### Commands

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

---

## License

MIT — see [LICENSE](LICENSE).
