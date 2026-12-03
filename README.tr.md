
<div align="center">

```text
   ╭─────────────────────────────────────────────────────────╮
   │  ◎ 74%  │  ✦ 42%  │  ◆ 91%  │  ◈ 65%  │  $12.4          │
   ╰─────────────────────────────────────────────────────────╯
```

# AI PULSE

**Yapay zekâ abonelikleri, kayan kotalar, API kredi bakiyeleri ve CLI kullanımı için tek merkezden, tek renkli bir Windows masaüstü izleyicisi.**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Framework](https://img.shields.io/badge/Tauri-2.x-111113?style=flat-square&logo=tauri&logoColor=white)](#)
[![Backend](https://img.shields.io/badge/Rust-1.100-111113?style=flat-square&logo=rust&logoColor=white)](#)
[![Frontend](https://img.shields.io/badge/Vue%203-TypeScript-111113?style=flat-square&logo=vuedotjs&logoColor=white)](#)
[![Tests](https://img.shields.io/badge/Tests-19%2F19%20Passing-22C55E?style=flat-square)](#)
[![License](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b> · <a href="README.zh-CN.md">简体中文</a></p>

*ChatGPT, Claude, Claude Code, Codex, Gemini, GLM, Cursor, Windsurf, OpenRouter ve API anahtarları arasında gidip gelen, bunun için 10 sekme açmak istemeyenler için.*

</div>

---

## Neden AI Pulse?

- **Tek renkli tek kontrol merkezi:** 5 saatlik kayan pencereleri, günlük/haftalık/aylık limitleri, modele özel sınırları, API kredi bakiyelerini ve aylık toplam yapay zekâ abonelik maliyetini sade bir arayüzde izleyin.
- **Yanıltıcı toplama yok:** Abonelik kotaları (mesaj, yüzde, istek) ile kullandıkça öde API bakiyeleri **kesin olarak ayrı** tutulur. Birbirine uymayan birimler asla toplanıp sahte bir genel yüzdeye dönüştürülmez.
- **Verinin kaynağı açık:** Her değerin yanında `Verified`, `Estimated`, `Manual`, `Unavailable` ya da `Disconnected` etiketi bulunur. Uydurma veri yok, çerez kazıma yok, CAPTCHA/MFA atlatma yok.
- **Tamamen yerel ve gizli:** Gizli bilgiler yalnızca **Windows Kimlik Bilgisi Yöneticisi** ve **Windows DPAPI** içinde durur, bellekte `zeroize` ile silinir, tüm log ve hata mesajlarından ayıklanır. Telemetri yok. Bulut sunucu yok.

---

## Araya Girmeyen Masaüstü Aracı

Kod yazarken ya da gezinirken yolunuza çıkmayacak şekilde tasarlandı:

| Mod / Özellik | Davranış |
| :--- | :--- |
| **Hap modu (varsayılan)** | Tek renkli sağlayıcı işaretleri, `tabular-nums` yüzdeler ve 2px durum çubuklarıyla ~32px yatay kapsül |
| **Kompakt ve geniş görünüm** | Sağ tık menüsünden istediğiniz an geçiş yapın |
| **Konumu kilitle** | Yanlışlıkla sürüklemelerde yer değiştirmemesi için konumu sabitleyin |
| **Her zaman üstte** | Ayarlar, sistem tepsisi ya da sağ tık menüsünden açık pencerelerin üstüne sabitleyin |
| **Tıklama geçirgenliği (hayalet modu)** | Fare tıklamaları aracın içinden alttaki pencerelere geçer (anında açıp kapatmak için `Ctrl+Shift+P`) |
| **Odak çalmaz** | Win32 `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW` kullanır; görev çubuğunda ve `Alt+Tab` listesinde görünmez |
| **Çoklu monitör ve DPI uyumu** | Etkin monitörün çalışma alanı içinde kalır, ekran değişikliklerinden sonra yerine döner |

---

## Tek Tıkla Kurulum (`Auto-Scan` · `CLI` · `OAuth2` · `Presets`)

Hesap eklemek neredeyse hiç uğraş istemez:

1. **Bilgisayarı tara (tek tık):** Salt okunur tarama, kurulu CLI ve IDE'leri (`~/.claude`, `~/.codex`, `~/.gemini`, Cursor, Windsurf, GitHub CLI) ve ortam değişkenlerindeki standart API anahtarlarını bulur. Anahtarlar Rust tarafında maskelenir; ham anahtar asla JavaScript'e geçmez.
2. **CLI ya da OAuth2:** **CLI ile bağlan** seçeneğini kullanın (mevcut ayarları koruyup `.bak` yedeği alan, **tek tıkla `~/.claude/settings.json` `statusLine` kancası kurucusu** ile) ya da desteklenen yerlerde **OAuth2 ile bağlan**.
3. **Hazır abonelik şablonları ve resmî portal bağlantıları:** ChatGPT Plus/Pro, Claude Pro/Max, Gemini AI Pro, GLM Coding Plan, Copilot Pro, Cursor Pro, Windsurf Pro ya da Perplexity Pro'yu tek tıkla ekleyin; resmî kullanım sayfalarına doğrudan bağlantılarla.

---

## Desteklenen Platformlar (17 sağlayıcı)

| Platform | Ana entegrasyon | Veri kaynağı |
| :--- | :--- | :--- |
| **OpenAI ChatGPT** | Organization Costs & Usage Admin API / Elle giriş | `Verified` (Org) · `Manual` (Plus/Pro) |
| **OpenAI Codex** | İsteğe bağlı `~/.codex/sessions` CLI logları / Admin API | `Estimated` (CLI) · `Verified` (Admin) |
| **Anthropic Claude** | Analytics Cost & Usage Admin API / OAuth2 / Elle giriş | `Verified` (Org) · `Manual` (Pro/Max) |
| **Claude Code** | Tek tıkla `statusLine` kancası + isteğe bağlı `~/.claude` logları | `Verified` (Kanca) · `Estimated` (Loglar) |
| **Google Gemini** | İsteğe bağlı `~/.gemini` CLI / AI Pro ve Ultra için elle giriş | `Manual` / `Unavailable` |
| **Google AI Studio** | Cloud Monitoring API (`OAuth2` + GCP projesi) / Anahtar kontrolü | `Verified` (GCP) · `Unavailable` (Ücretsiz) |
| **Zhipu AI GLM** | Z.ai ve BigModel `/api/monitor/usage/quota/limit` | `Verified` |
| **DeepSeek** | `GET https://api.deepseek.com/user/balance` | `Verified` |
| **Qwen (DashScope)** | Bölgesel anahtar kontrolü / Coding Plan için elle giriş | `Manual` / `Unavailable` |
| **Kimi (Moonshot)** | `GET /v1/users/me/balance` (Global ve CN) | `Verified` |
| **GitHub Copilot** | Org AI Credits & Billing REST API / Pro için elle giriş | `Verified` (Org) · `Manual` (Bireysel) |
| **Cursor** | Team Spend Admin API (`POST /teams/spend`) / Elle giriş | `Verified` (Ekip) · `Manual` (Pro) |
| **Windsurf** | Ekip kredi bakiyesi servis anahtarı / Elle giriş | `Verified` (Ekip) · `Manual` (Pro) |
| **OpenRouter** | `GET /api/v1/key` ve `GET /api/v1/credits` | `Verified` |
| **xAI Grok** | Management Billing Info API / SuperGrok için elle giriş | `Verified` (Ekip) · `Manual` (Bireysel) |
| **Mistral AI** | Enterprise Admin Usage API / Elle giriş | `Verified` (Kurumsal) · `Manual` |
| **Perplexity** | Org Usage Analytics API / Pro için elle giriş | `Verified` (Org) · `Manual` (Pro) |

---

## Mimari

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

### Temel güvenceler
- **Arka planda eşitleme ve hız sınırları:** Ayarlanabilir aralık (`1 / 5 / 10 / 15 / 30 dk` ya da `Elle`), sağlayıcı başına eşzamanlılık kilidi, üstel geri çekilme (`30 sn`'den `30 dk`'ya kadar, `Retry-After` dikkate alınır) ve çevrimdışıyken son doğrulanmış veriyi koruyan yedek davranış.
- **Yerel Windows bildirimleri:** 7 ayarlanabilir uyarı kuralı (`<%25`, `<%10`, tükendi, sıfırlandı, yenileme yaklaşıyor, kritik API bakiyesi, bağlantı koptu); SQLite'ta kesin olarak tekilleştirilir.
- **Renk + metin standardı:** Yeşil (`%50–100`), Sarı (`%25–49`), Turuncu (`%10–24`), Kırmızı (`%0–9`), Gri (`Unavailable`).

---

## Ölçülen Derleme ve Performans Değerleri

Doğrudan Windows x64 sürüm derlemesinden (`v0.1.0`) ölçüldü:

| Ölçüt | Ölçülen değer |
| :--- | :--- |
| **Birim ve güvenlik denetimi testleri** | `19 / 19` geçiyor (`cargo test --offline`) |
| **Araç JS paketi (`widget.html`)** | `19.83 kB` (`5.43 kB` gzip) |
| **Pano JS paketi (`index.html`)** | `95.33 kB` (`23.83 kB` gzip) |
| **Sürüm dosyası (`ai-pulse.exe`)** | `8.05 MiB` (stripped, ThinLTO) |
| **NSIS kurulum dosyası (`x64-setup.exe`)** | `2.76 MiB` |
| **MSI kurulum dosyaları (`tr-TR` ve `en-US`)** | Her biri `3.72 MiB` |
| **Rust çekirdek belleği (5 sn boşta)** | `28.9 MB` Working Set · `6.5 MB` Private |
| **WebView2 alt süreci (pano açıkken)** | `137.9 MB` Working Set (pano tepsiye küçültüldüğünde `release_memory_on_close` WebView2'yi kapatır) |

---

## Geliştirme ve Paketleme

### Gereksinimler (Windows 10 / 11)
- Rust (`1.80+`, `x86_64-pc-windows-msvc`) + Visual Studio Build Tools
- Node.js (`20+`) ve `pnpm`
- WebView2 Runtime (Windows 11'de yerleşik)

### Komutlar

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

---

## Lisans

MIT — bkz. [LICENSE](LICENSE).
