
<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI Pulse

一个小巧的单色 Windows 桌面小组件，把 AI 订阅额度、滚动配额、API 余额和 CLI 用量集中显示在一处。

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><a href="README.md">English</a> · <a href="README.tr.md">Türkçe</a> · <b>简体中文</b></p>

</div>

> 本文为英文 README 的翻译。如有出入，以[英文版](README.md)为准。

如果你订阅了 ChatGPT、Claude、Gemini 或 Cursor，同时还有 OpenRouter 或 DeepSeek 的 API 密钥，想知道每一家还剩多少额度，通常得一家开一个标签页。AI Pulse 把这些数字放进一个窗口：5 小时滚动窗口，每日、每周和每月限额，按模型的上限，API 余额，以及订阅的每月费用。

订阅配额（消息数、百分比、请求数）和按量付费余额分开显示。它们单位不同，所以应用不会把它们加成一个总百分比。

每个数字旁边都有标签说明来源：`Verified`、`Estimated`、`Manual`、`Unavailable` 或 `Disconnected`。应用不编造数值，不抓取浏览器 cookie，也不绕过验证码或两步验证。

所有数据都留在你的电脑上。密钥保存在 Windows 凭据管理器和 DPAPI 中，用完后用 `zeroize` 从内存清除，并从日志和错误信息中去掉。没有遥测，没有云端后台。

## 小组件

默认是一个约 32 px 高的胶囊，为每个服务商显示一个标识、一个百分比和一条细状态条，适合在你工作时一直放在屏幕上。

| 选项 | 作用 |
| :--- | :--- |
| 胶囊、紧凑或展开 | 默认是胶囊；在右键菜单中切换 |
| 锁定位置 | 防止误拖动 |
| 始终置顶 | 可在设置、托盘图标或右键菜单中开关 |
| 点击穿透 | 点击直接作用于下方窗口；`Ctrl+Shift+P` 开关 |
| 不抢焦点 | 使用 Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW`，不出现在任务栏和 `Alt+Tab` 中 |
| 多显示器 | 保持在当前显示器的工作区内，显示配置变化后自动复位 |

## 添加账号

1. 扫描电脑。只读扫描会找出已安装的 CLI 和 IDE（`~/.claude`、`~/.codex`、`~/.gemini`、Cursor、Windsurf、GitHub CLI）以及常见环境变量中的 API 密钥。密钥在 Rust 端脱敏，不会进入 JavaScript 端。
2. 通过 CLI 或 OAuth2 连接。对于 Claude Code，应用可以在 `~/.claude/settings.json` 中加入一个 `statusLine` 钩子；它会保留你现有的设置，并先写一份 `.bak` 备份。服务商支持时使用 OAuth2。
3. 选择订阅预设。ChatGPT Plus/Pro、Claude Pro/Max、Gemini AI Pro、GLM Coding Plan、Copilot Pro、Cursor Pro、Windsurf Pro 和 Perplexity Pro 可以一键添加，每个都带有指向服务商官方用量页面的链接。

## 支持的服务商（17 个）

| 服务商 | 数据读取方式 | 来源标签 |
| :--- | :--- | :--- |
| OpenAI ChatGPT | Organization Costs & Usage Admin API / 手动 | `Verified`（组织）· `Manual`（Plus/Pro） |
| OpenAI Codex | 可选 `~/.codex/sessions` CLI 日志 / Admin API | `Estimated`（CLI）· `Verified`（Admin） |
| Anthropic Claude | Analytics Cost & Usage Admin API / OAuth2 / 手动 | `Verified`（组织）· `Manual`（Pro/Max） |
| Claude Code | `statusLine` 钩子 + 可选 `~/.claude` 日志 | `Verified`（钩子）· `Estimated`（日志） |
| Google Gemini | 可选 `~/.gemini` CLI / AI Pro 和 Ultra 手动录入 | `Manual` / `Unavailable` |
| Google AI Studio | Cloud Monitoring API（`OAuth2` + GCP 项目）/ 密钥检查 | `Verified`（GCP）· `Unavailable`（免费版） |
| 智谱 AI GLM | Z.ai 和 BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| DeepSeek | `GET https://api.deepseek.com/user/balance` | `Verified` |
| 通义千问 Qwen（DashScope） | 按区域检查密钥 / Coding Plan 手动录入 | `Manual` / `Unavailable` |
| Kimi（月之暗面） | `GET /v1/users/me/balance`（国际版和国内版） | `Verified` |
| GitHub Copilot | Org AI Credits & Billing REST API / Pro 手动录入 | `Verified`（组织）· `Manual`（个人） |
| Cursor | Team Spend Admin API（`POST /teams/spend`）/ 手动 | `Verified`（团队）· `Manual`（Pro） |
| Windsurf | 团队额度余额服务密钥 / 手动 | `Verified`（团队）· `Manual`（Pro） |
| OpenRouter | `GET /api/v1/key` 和 `GET /api/v1/credits` | `Verified` |
| xAI Grok | Management Billing Info API / SuperGrok 手动录入 | `Verified`（团队）· `Manual`（个人） |
| Mistral AI | Enterprise Admin Usage API / 手动 | `Verified`（企业）· `Manual` |
| Perplexity | Org Usage Analytics API / Pro 手动录入 | `Verified`（组织）· `Manual`（Pro） |

## 工作原理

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

应用在后台每 1、5、10、15 或 30 分钟刷新一次，也可以只在你需要时刷新。每个服务商有自己的锁；失败的请求会以 30 秒到 30 分钟递增的间隔重试（遵守 `Retry-After`），离线时继续显示最后一次验证过的数字。

共有七条通知规则：低于 25%、低于 10%、已用完、已重置、即将续费、API 余额不足和连接断开。每个事件只通知一次；应用把已发送的通知记录在 SQLite 中。

颜色按剩余比例变化：50% 到 100% 为绿色，25% 到 49% 为黄色，10% 到 24% 为橙色，低于 10% 为红色，没有数据时为灰色。颜色旁边始终显示数字。

## v0.1.0 实测

数据来自 Windows x64 发布版构建。

| 项目 | 数值 |
| :--- | :--- |
| 单元与安全审计测试 | `19 / 19` 通过（`cargo test --offline`） |
| 小组件 JS 包（`widget.html`） | `19.83 kB`（gzip 后 `5.43 kB`） |
| 仪表盘 JS 包（`index.html`） | `95.33 kB`（gzip 后 `23.83 kB`） |
| 发布版二进制文件（`ai-pulse.exe`） | `8.05 MiB`（已 strip，ThinLTO） |
| NSIS 安装包（`x64-setup.exe`） | `2.76 MiB` |
| MSI 安装包（`tr-TR` 和 `en-US`） | 各 `3.72 MiB` |
| Rust 核心内存，空闲 5 秒 | `28.9 MB` Working Set · `6.5 MB` Private |
| 仪表盘打开时的 WebView2 进程 | `137.9 MB` Working Set；仪表盘关闭到托盘后该进程会被销毁（`release_memory_on_close`） |

## 构建

需要 Windows 10 或 11，以及：

- Rust `1.80+`（`x86_64-pc-windows-msvc`）和 Visual Studio Build Tools
- Node.js `20+` 和 `pnpm`
- WebView2 Runtime（Windows 11 已内置）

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

## 许可证

MIT，见 [LICENSE](LICENSE)。
