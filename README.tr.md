
<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI Pulse

Yapay zekâ aboneliklerinin limitlerini, kayan kotaları, API kredi bakiyelerini ve CLI kullanımını tek yerde gösteren, tek renkli, küçük bir Windows masaüstü aracı.

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b> · <a href="README.zh-CN.md">简体中文</a></p>

</div>

ChatGPT, Claude, Gemini ya da Cursor'a para ödüyor, bir yandan da OpenRouter veya DeepSeek için API anahtarı tutuyorsanız, her birinden ne kadar hakkınız kaldığını görmek için genelde her sağlayıcıya ayrı sekme açmanız gerekir. AI Pulse bu rakamları tek pencerede toplar: 5 saatlik kayan pencereler, günlük, haftalık ve aylık limitler, modele özel sınırlar, API kredi bakiyeleri ve aboneliklerin aylık maliyeti.

Abonelik kotaları (mesaj, yüzde, istek) ile kullandıkça öde bakiyeleri ayrı gösterilir. Birimleri farklı olduğu için uygulama bunları toplayıp tek bir yüzdeye çevirmez.

Her rakamın yanında nereden geldiğini söyleyen bir etiket vardır: `Verified`, `Estimated`, `Manual`, `Unavailable` ya da `Disconnected`. Uygulama değer uydurmaz, tarayıcı çerezlerini kazımaz, CAPTCHA'yı veya iki adımlı doğrulamayı atlatmaya çalışmaz.

Her şey bilgisayarınızda kalır. Anahtarlar Windows Kimlik Bilgisi Yöneticisi ve DPAPI'de saklanır, kullanıldıktan sonra `zeroize` ile bellekten silinir, log ve hata mesajlarından ayıklanır. Telemetri yok, bulut sunucu yok.

## Masaüstü aracı

Varsayılan hâli, her sağlayıcı için bir işaret, bir yüzde ve ince bir durum çubuğu gösteren, yaklaşık 32 px yüksekliğinde bir hap şeklidir. Siz çalışırken ekranda durması için tasarlandı.

| Seçenek | Ne yapar |
| :--- | :--- |
| Hap, kompakt ya da geniş | Varsayılan hap; sağ tık menüsünden değiştirilir |
| Konumu kilitle | Yanlışlıkla sürüklenip yer değiştirmesini engeller |
| Her zaman üstte | Ayarlardan, tepsi simgesinden ya da sağ tık menüsünden açılıp kapanır |
| Tıklama geçirgenliği | Tıklamalar alttaki pencereye geçer; `Ctrl+Shift+P` ile açılıp kapanır |
| Odak çalmaz | Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW` kullanır; görev çubuğunda ve `Alt+Tab` listesinde görünmez |
| Birden fazla monitör | Bulunduğu monitörün çalışma alanı içinde kalır, ekran değişikliklerinden sonra yerine döner |

## Hesap ekleme

1. Bilgisayarı tarayın. Salt okunur tarama, kurulu CLI ve IDE'leri (`~/.claude`, `~/.codex`, `~/.gemini`, Cursor, Windsurf, GitHub CLI) ve bilinen ortam değişkenlerindeki API anahtarlarını bulur. Anahtarlar Rust tarafında maskelenir, JavaScript tarafına hiç geçmez.
2. CLI ya da OAuth2 ile bağlanın. Uygulama Claude Code için `~/.claude/settings.json` dosyasına bir `statusLine` kancası ekleyebilir; mevcut ayarlarınızı korur ve önce bir `.bak` yedeği alır. OAuth2, sağlayıcı destekliyorsa kullanılır.
3. Bir abonelik şablonu seçin. ChatGPT Plus/Pro, Claude Pro/Max, Gemini AI Pro, GLM Coding Plan, Copilot Pro, Cursor Pro, Windsurf Pro ve Perplexity Pro tek tıkla eklenir; her birinde sağlayıcının kendi kullanım sayfasına bir bağlantı vardır.

## Desteklenen sağlayıcılar (17)

| Sağlayıcı | Veri nasıl okunur | Kaynak etiketi |
| :--- | :--- | :--- |
| OpenAI ChatGPT | Organization Costs & Usage Admin API / elle giriş | `Verified` (org) · `Manual` (Plus/Pro) |
| OpenAI Codex | İsteğe bağlı `~/.codex/sessions` CLI logları / Admin API | `Estimated` (CLI) · `Verified` (Admin) |
| Anthropic Claude | Analytics Cost & Usage Admin API / OAuth2 / elle giriş | `Verified` (org) · `Manual` (Pro/Max) |
| Claude Code | `statusLine` kancası + isteğe bağlı `~/.claude` logları | `Verified` (kanca) · `Estimated` (loglar) |
| Google Gemini | İsteğe bağlı `~/.gemini` CLI / AI Pro ve Ultra için elle giriş | `Manual` / `Unavailable` |
| Google AI Studio | Cloud Monitoring API (`OAuth2` + GCP projesi) / anahtar kontrolü | `Verified` (GCP) · `Unavailable` (ücretsiz) |
| Zhipu AI GLM | Z.ai ve BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| DeepSeek | `GET https://api.deepseek.com/user/balance` | `Verified` |
| Qwen (DashScope) | Bölgesel anahtar kontrolü / Coding Plan için elle giriş | `Manual` / `Unavailable` |
| Kimi (Moonshot) | `GET /v1/users/me/balance` (Global ve CN) | `Verified` |
| GitHub Copilot | Org AI Credits & Billing REST API / Pro için elle giriş | `Verified` (org) · `Manual` (bireysel) |
| Cursor | Team Spend Admin API (`POST /teams/spend`) / elle giriş | `Verified` (ekip) · `Manual` (Pro) |
| Windsurf | Ekip kredi bakiyesi servis anahtarı / elle giriş | `Verified` (ekip) · `Manual` (Pro) |
| OpenRouter | `GET /api/v1/key` ve `GET /api/v1/credits` | `Verified` |
| xAI Grok | Management Billing Info API / SuperGrok için elle giriş | `Verified` (ekip) · `Manual` (bireysel) |
| Mistral AI | Enterprise Admin Usage API / elle giriş | `Verified` (kurumsal) · `Manual` |
| Perplexity | Org Usage Analytics API / Pro için elle giriş | `Verified` (org) · `Manual` (Pro) |

## Nasıl çalışır

```mermaid
flowchart LR
    UI["Vue 3 + TS arayüz (Pano ve Hap aracı)"] <--> IPC["Tauri 2 IPC ve olay veri yolu"]
    IPC --> TRAY["Sistem tepsisi ve otomatik başlatma"]
    IPC --> WMAN["Win32 araç yöneticisi"]
    IPC --> SYNC["Tokio eşitleme motoru (semafor + üstel geri çekilme)"]
    SYNC --> REG["17 bağımsız sağlayıcı adaptörü"]
    SYNC --> NOTIF["Windows bildirim motoru (tekilleştirilmiş)"]
    REG --> CRED["Windows Kimlik Bilgisi Yöneticisi + DPAPI"]
    SYNC --> DB["Yerel SQLite (WAL modu)"]
```

Uygulama arka planda 1, 5, 10, 15 ya da 30 dakikada bir ya da yalnızca siz istediğinizde yenilenir. Her sağlayıcının kendi kilidi vardır; başarısız istekler 30 saniyeden 30 dakikaya kadar artan aralıklarla tekrar denenir (`Retry-After` dikkate alınır) ve çevrimdışıyken son doğrulanmış rakamlar gösterilmeye devam eder.

Yedi bildirim kuralı var: %25'in altı, %10'un altı, tükendi, sıfırlandı, yenileme yaklaşıyor, API bakiyesi düşük ve bağlantı koptu. Her biri bir olay için bir kez çalışır; uygulama gönderilen bildirimleri SQLite'ta kaydeder.

Renkler kalan paya göre değişir: %50 ile %100 arası yeşil, %25 ile %49 arası sarı, %10 ile %24 arası turuncu, %10'un altı kırmızı, veri yoksa gri. Rengin yanında her zaman rakam da yazar.

## v0.1.0 ölçümleri

Windows x64 sürüm derlemesinden alındı.

| Ölçüt | Değer |
| :--- | :--- |
| Birim ve güvenlik denetimi testleri | `19 / 19` geçiyor (`cargo test --offline`) |
| Araç JS paketi (`widget.html`) | `19.83 kB` (`5.43 kB` gzip) |
| Pano JS paketi (`index.html`) | `95.33 kB` (`23.83 kB` gzip) |
| Sürüm dosyası (`ai-pulse.exe`) | `8.05 MiB` (stripped, ThinLTO) |
| NSIS kurulum dosyası (`x64-setup.exe`) | `2.76 MiB` |
| MSI kurulum dosyaları (`tr-TR` ve `en-US`) | Her biri `3.72 MiB` |
| Rust çekirdek belleği, 5 sn boşta | `28.9 MB` Working Set · `6.5 MB` Private |
| Pano açıkken WebView2 süreci | `137.9 MB` Working Set; pano tepsiye kapatılınca süreç kapanır (`release_memory_on_close`) |

## Derleme

Windows 10 ya da 11 üzerinde şunlar gerekir:

- Rust `1.80+` (`x86_64-pc-windows-msvc`) ve Visual Studio Build Tools
- Node.js `20+` ve `pnpm`
- WebView2 Runtime (Windows 11'de yerleşik)

```powershell
# Arayüz bağımlılıklarını kur
pnpm install

# Geliştirme modunda çalıştır (Pano + Masaüstü hap aracı + Sistem tepsisi)
pnpm tauri dev

# Tür denetimi ve arayüz paketlerini derle
pnpm run typecheck
pnpm run build

# Rust birim, ayrıştırıcı, veritabanı ve güvenlik denetimi testlerini çalıştır
cargo test --manifest-path "src-tauri/Cargo.toml" --offline --all-targets

# Üretim EXE (NSIS) ve MSI (WiX) kurulum dosyalarını derle
pnpm tauri build --bundles nsis,msi
```

## Lisans

MIT. Ayrıntılar için [LICENSE](LICENSE).
