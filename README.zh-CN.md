
<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI PULSE

**一个集中式、单色风格的 Windows 桌面监视器，用于查看 AI 订阅、滚动配额、API 额度余额和 CLI 用量。**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><a href="README.md">English</a> · <a href="README.tr.md">Türkçe</a> · <b>简体中文</b></p>

*为同时使用 ChatGPT、Claude、Claude Code、Codex、Gemini、GLM、Cursor、Windsurf、OpenRouter 和各种 API 密钥，又不想开 10 个浏览器标签页的人而做。*

</div>

> 本文为英文 README 的翻译。如有出入，以[英文版](README.md)为准。

---

## 为什么用 AI Pulse？

- **单色风格的统一控制中心：** 在一个简洁的界面中追踪 5 小时滚动窗口、每日/每周/每月限额、特定模型的上限、API 额度余额，以及每月 AI 订阅的总费用。
- **不做误导性的汇总：** 订阅配额（消息数、百分比、请求数）与按量付费的 API 余额**严格分开**，不兼容的单位永远不会被加总成虚假的全局百分比。
- **数据来源透明：** 每个指标都明确标注为 `Verified`（已验证）、`Estimated`（估算）、`Manual`（手动）、`Unavailable`（不可用）或 `Disconnected`（已断开）。不编造数据，不抓取 cookie，不绕过验证码或多因素认证。
- **完全本地，保护隐私：** 密钥只保存在 **Windows 凭据管理器**和 **Windows DPAPI** 中，在内存中用 `zeroize` 清除，并从所有日志和错误信息中脱敏。零遥测，零云端后台。

---

## 不打扰的桌面小组件

设计目标是在你写代码或浏览网页时不碍事：

| 模式 / 功能 | 行为 |
| :--- | :--- |
| **胶囊模式（默认）** | 约 32px 高的横向胶囊，带单色服务商标识、`tabular-nums` 百分比和 2px 状态条 |
| **紧凑与展开** | 随时通过原生右键菜单切换 |
| **锁定位置** | 锁定小组件坐标，误拖动也不会移位 |
| **始终置顶** | 可通过设置、托盘或右键菜单切换是否固定在活动窗口之上 |
| **点击穿透（幽灵模式）** | 鼠标点击直接穿过小组件，作用于下方窗口（按 `Ctrl+Shift+P` 即时切换） |
| **不抢焦点** | 使用 Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW`，不出现在任务栏和 `Alt+Tab` 中 |
| **多显示器与 DPI 适配** | 始终保持在当前显示器的工作区内，显示配置变化后自动复位 |

---

## 一键接入（`Auto-Scan` · `CLI` · `OAuth2` · `Presets`）

添加账号几乎不费功夫：

1. **一键扫描电脑：** 只读扫描会检测已安装的 CLI 和 IDE（`~/.claude`、`~/.codex`、`~/.gemini`、Cursor、Windsurf、GitHub CLI）以及常见环境变量中的 API 密钥。密钥在 Rust 端安全脱敏，原始密钥永远不会进入 JavaScript。
2. **CLI 或 OAuth2：** 选择**通过 CLI 连接**（提供**一键安装 `~/.claude/settings.json` `statusLine` 钩子**的功能，会保留现有配置并写入 `.bak` 备份），或在支持的地方选择**通过 OAuth2 连接**。
3. **订阅快捷预设和官方页面入口：** 一键添加 ChatGPT Plus/Pro、Claude Pro/Max、Gemini AI Pro、GLM Coding Plan、Copilot Pro、Cursor Pro、Windsurf Pro 或 Perplexity Pro，并直接链接到官方用量页面。

---

## 支持的平台（17 个服务商）

| 平台 | 主要集成方式 | 数据来源 |
| :--- | :--- | :--- |
| **OpenAI ChatGPT** | Organization Costs & Usage Admin API / 手动 | `Verified`（组织）· `Manual`（Plus/Pro） |
| **OpenAI Codex** | 可选 `~/.codex/sessions` CLI 日志 / Admin API | `Estimated`（CLI）· `Verified`（Admin） |
| **Anthropic Claude** | Analytics Cost & Usage Admin API / OAuth2 / 手动 | `Verified`（组织）· `Manual`（Pro/Max） |
| **Claude Code** | 一键 `statusLine` 钩子 + 可选 `~/.claude` 日志 | `Verified`（钩子）· `Estimated`（日志） |
| **Google Gemini** | 可选 `~/.gemini` CLI / AI Pro 和 Ultra 手动录入 | `Manual` / `Unavailable` |
| **Google AI Studio** | Cloud Monitoring API（`OAuth2` + GCP 项目）/ 密钥检查 | `Verified`（GCP）· `Unavailable`（免费版） |
| **智谱 AI GLM** | Z.ai 和 BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| **DeepSeek** | `GET https://api.deepseek.com/user/balance` | `Verified` |
| **通义千问 Qwen（DashScope）** | 按区域检查密钥 / Coding Plan 手动录入 | `Manual` / `Unavailable` |
| **Kimi（月之暗面）** | `GET /v1/users/me/balance`（国际版和国内版） | `Verified` |
| **GitHub Copilot** | Org AI Credits & Billing REST API / Pro 手动录入 | `Verified`（组织）· `Manual`（个人） |
| **Cursor** | Team Spend Admin API（`POST /teams/spend`）/ 手动 | `Verified`（团队）· `Manual`（Pro） |
| **Windsurf** | 团队额度余额服务密钥 / 手动 | `Verified`（团队）· `Manual`（Pro） |
| **OpenRouter** | `GET /api/v1/key` 和 `GET /api/v1/credits` | `Verified` |
| **xAI Grok** | Management Billing Info API / SuperGrok 手动录入 | `Verified`（团队）· `Manual`（个人） |
| **Mistral AI** | Enterprise Admin Usage API / 手动 | `Verified`（企业）· `Manual` |
| **Perplexity** | Org Usage Analytics API / Pro 手动录入 | `Verified`（组织）· `Manual`（Pro） |

---

## 架构

```mermaid
flowchart LR
    UI["Vue 3 + TS 界面（仪表盘和胶囊小组件）"] <--> IPC["Tauri 2 IPC 和事件总线"]
    IPC --> TRAY["系统托盘和开机自启"]
    IPC --> WMAN["Win32 小组件管理器"]
    IPC --> SYNC["Tokio 同步引擎（信号量 + 指数退避）"]
    SYNC --> REG["17 个独立的服务商适配器"]
    SYNC --> NOTIF["Windows 通知引擎（去重）"]
    REG --> CRED["Windows 凭据管理器 + DPAPI"]
    SYNC --> DB["本地 SQLite（WAL 模式）"]
```

### 核心保证
- **后台同步与速率限制：** 可配置间隔（`1 / 5 / 10 / 15 / 30 分钟`或`手动`），每个服务商有并发锁，指数退避（从 `30 秒`到 `30 分钟`，遵守 `Retry-After`），离线时保留最后一次验证过的数据。
- **原生 Windows 通知：** 7 条可配置的提醒规则（`<25%`、`<10%`、已耗尽、已重置、即将续费、API 余额告急、已断开），在 SQLite 中严格去重。
- **颜色 + 文字标准：** 绿色（`50–100%`）、黄色（`25–49%`）、橙色（`10–24%`）、红色（`0–9%`）、灰色（`Unavailable`）。

---

## 实测构建与性能数据

直接从 Windows x64 发布版构建（`v0.1.0`）测得：

| 指标 | 实测值 |
| :--- | :--- |
| **单元与安全审计测试** | `19 / 19` 通过（`cargo test --offline`） |
| **小组件 JS 包（`widget.html`）** | `19.83 kB`（gzip 后 `5.43 kB`） |
| **仪表盘 JS 包（`index.html`）** | `95.33 kB`（gzip 后 `23.83 kB`） |
| **发布版二进制文件（`ai-pulse.exe`）** | `8.05 MiB`（已 strip，ThinLTO） |
| **NSIS 安装包（`x64-setup.exe`）** | `2.76 MiB` |
| **MSI 安装包（`tr-TR` 和 `en-US`）** | 各 `3.72 MiB` |
| **Rust 核心内存（空闲 5 秒）** | `28.9 MB` Working Set · `6.5 MB` Private |
| **WebView2 子进程（仪表盘打开时）** | `137.9 MB` Working Set（仪表盘最小化到托盘时，`release_memory_on_close` 会销毁 WebView2） |

---

## 开发与打包

### 前置要求（Windows 10 / 11）
- Rust（`1.80+`，`x86_64-pc-windows-msvc`）+ Visual Studio Build Tools
- Node.js（`20+`）和 `pnpm`
- WebView2 Runtime（Windows 11 已内置）

### 命令

```powershell
# 安装前端依赖
pnpm install

# 以开发模式运行（仪表盘 + 桌面胶囊小组件 + 系统托盘）
pnpm tauri dev

# 类型检查并构建前端包
pnpm run typecheck
pnpm run build

# 运行 Rust 单元、解析器、数据库和安全审计测试
cargo test --manifest-path "src-tauri/Cargo.toml" --offline --all-targets

# 构建生产 EXE（NSIS）和 MSI（WiX）安装包
pnpm tauri build --bundles nsis,msi
```

---

## 许可证

MIT，见 [LICENSE](LICENSE)。
