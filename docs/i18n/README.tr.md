<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md"><strong>Türkçe</strong></a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>Hiçbir ücretsiz oyunu kaçırma.</strong> ("Never miss a free game.")</p>

<p>
  Steam üzerindeki süreli Free-to-Keep oyunları, ücretsiz DLC'leri, paketleri, müzik albümlerini ve çekilişleri izleyen yerel öncelikli masaüstü uygulaması ve başsız CLI aracı.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#ekran-g%C3%B6r%C3%BCnt%C3%BCleri">Ekran görüntüleri</a> ·
  <a href="#ke%C5%9Fif-kaynaklar%C4%B1">Kaynaklar</a> ·
  <a href="#%C3%A7al%C4%B1%C5%9Fma-modlar%C4%B1-ve-steam-uyumlulu%C4%9Fu">Uyumluluk</a> ·
  <a href="#masa%C3%BCst%C3%BC-uygulamas%C4%B1-ve-ba%C5%9Fs%C4%B1z-cli">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">Kurulum (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">Kurulum (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault, Steam'deki süreli %100 indirim fırsatlarını takip eder ve kalıcı olarak ücretsiz (Free-to-Play) oyunları ayrı tutar. Tarayıcı çerezlerine dokunmaz, otomatik indirme başlatmaz ve tüm kayıtları yerel bir SQLite veritabanında saklar.

## SteamFreeVault neleri takip eder

Her fırsat, aktif akışa eklenmeden önce `classify_offer` sınıflandırmasından ve sıfır fiyat doğrulamasından (`current_price_cents == Some(0)`) geçer. Fiyatı sıfırın üzerinde olan (`0.01`, `PriceMismatch`) veya fiyat doğrulaması eksik (`AmbiguousLicense`) fırsatlar talep kuyruğuna alınmaz.

| Kategori | Varsayılan akış | Davranış |
|---|---|---|
| `FREE_TO_KEEP` | Dahil | Ücretli Steam oyunlarında süreli %100 indirim fırsatları |
| `FREE_DLC`, `FREE_EXPANSION` | Dahil | `fullgame.appid` üzerinden ana oyun sahipliği kontrol edilen ücretsiz eklentiler |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Dahil | Mağaza paketleri, orijinal müzik albümleri ve oyun içi ücretsiz içerikler |
| `EXTERNAL_KEY_GIVEAWAY` | Dahil | İzin listesi onaylı bağlantılarla açılan harici çekilişler (`Unverified` fiyat) |
| `FREE_TO_PLAY` | Ayrı sekme | Süreli kampanyalardan ayrı tutulan kalıcı ücretsiz oyunlar |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Hariç | Varsayılan olarak filtrelenir (`is_excluded_by_default`) |

SteamFreeVault indirme veya kurulum kuyruğuna hiçbir öğe eklemez. `validate_external_url` işlevi `steam://install/` ve `steam://run/` bağlantılarını engeller.

## Ekran görüntüleri

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="Koyu temada SteamFreeVault genel bakış ekranı" width="100%" />
      <br />
      <sub>Genel bakış (koyu tema)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="Koyu temada SteamFreeVault keşfet akışı" width="100%" />
      <br />
      <sub>Keşfet akışı (koyu tema)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="Koyu temada SteamFreeVault destekli talep kuyruğu" width="100%" />
      <br />
      <sub>Destekli talep kuyruğu (koyu tema)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="Açık temada SteamFreeVault genel bakış ekranı" width="100%" />
      <br />
      <sub>Genel bakış (açık tema)</sub>
    </td>
  </tr>
</table>

## Keşif kaynakları

Keşif motoru, herkese açık çekiliş akışlarını doğrudan Steam Storefront doğrulaması ve isteğe bağlı kullanıcı kaynaklarıyla birleştirir.

| Sağlayıcı kimliği | Kaynak uç noktası | Yetkilendirme ve sınırlar | Amaç |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | Anahtar gerekmez; [GamerPower](https://www.gamerpower.com) için aktif atıf bağlantısı içerir | Steam oyunları ve harici anahtar çekilişlerini bulma |
| `steam_store` | `store.steampowered.com/api/featuredcategories` ve `appdetails` | Salt okunur JSON; `429` beklemesi ve yerel önbellek | Canlı `0.00` fiyat, `%100` indirim, uygulama türü ve DLC ana oyun kontrolü |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | İsteğe bağlı `ITAD-API-Key` başlığı; ayarlanmazsa `Not configured` gösterir | Bölgeye göre ikincil çekiliş verisi |
| `authorized_feeds` | Kullanıcının eklediği `https://` RSS, Atom veya JSON akışları | SSRF koruması (`validate_feed_url` ile `http://`, localhost ve özel IP engeli) | Yayıncı duyurularını yerel olarak ayrıştırma |

SteamFreeVault, SteamDB üzerinde asla otomatik veri kazıma yapmaz. Referans bağlantıları yalnızca alan adı izin listesinden geçtikten sonra tarayıcınızda açılır.

## Çalışma modları ve Steam uyumluluğu

Valve'ın Steamworks Web API arayüzü OpenID 2.0 kimlik doğrulaması ve isteğe bağlı kütüphane okuma (`IPlayerService/GetOwnedGames/v1/`) sunar. Valve, üçüncü taraf yazılımların mağaza lisanslarını otomatik olarak talep etmesi için yetkili bir genel API sunmaz. `checkout/addfreelicense/` veya `ClientRequestFreeLicense` gibi dahili uç noktalar tarayıcı oturum çerezlerini okumayı veya Steam istemcisi taklidi yapmayı gerektirdiğinden SteamFreeVault bu yolları kesinlikle kullanmaz.

| Mod | Tanımlayıcı | Durum | Davranış |
|---|---|---|---|
| Modus A: İzleme | `Monitoring` | Destekleniyor | Kaynakları tarar, sıfır fiyatı doğrular, tekrarları eler ve bildirim gönderir |
| Modus B: Destekli talep kuyruğu | `AssistedClaim` | Varsayılan | Fiyat, son kullanma tarihi, bölge ve DLC ana oyununu kontrol eder; tarayıcınızda `https://store.steampowered.com/app/<id>/` veya `steam://store/<app_id>` sayfasını açar (`MANUAL_ACTION_REQUIRED`) |
| Modus C: Otomatik talep | `AutoClaim` | Devre dışı (`AUTO_CLAIM_UNSUPPORTED`) | Üretimde kapalı; CI testleri `is_simulated = true` işaretli `DryRunClaimProvider` ve `MockClaimProvider` çalıştırır |

Steam Web API anahtarı tanımlandığında `AssistedClaim`, mağaza işlemi sonrasında sahipliği `GetOwnedGames` ile doğrular; anahtar yoksa sahte `CLAIMED` kaydı üretmeden `UNVERIFIED` veya kullanıcı onaylı durumu kaydeder.

## Masaüstü uygulaması ve başsız CLI

Tüm alan kuralları, SQLite depolama, sağlayıcı istemcileri, güvenlik kontrolleri ve zamanlama altı Rust Workspace crate'i içinde yer alır (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). Hem Tauri v2 masaüstü uygulaması hem de bağımsız `steamfreevault` CLI ikilisi aynı ortak kodu çalıştırır.

Masaüstünde (`apps/desktop`, ikili dosya `steamfreevault-desktop`), Tauri v2 Windows'ta WebView2 ve Linux'ta WebKitGTK kullanır; sistem tepsisi arka plan çalışmasını, koyu (`#0d1117`) ve açık (`#f4f6f9`) temaları, İngilizce ve Almanca arayüzü ile 12 adımlı başlangıç kurulumunu içerir. Danışmalı dosya kilidi (`scan.lock`) masaüstü ve CLI taramalarının çakışmasını önler.

Başsız `steamfreevault` CLI (`apps/cli`), sunucular ve Linux ARM64 cihazlar için GUI veya Node.js bağımlılığı olmadan derlenir:

```bash
steamfreevault scan [--provider <id>] [--notify] [--json]
steamfreevault offers [--type free-to-keep|dlc|free-to-play|bundle|soundtrack|all] [--status <s>] [--json]
steamfreevault claim --dry-run [--offer-id <id>] [--json]
steamfreevault daemon [--interval-minutes <n>]
steamfreevault doctor [--json]
steamfreevault export --format json|csv [--output <path>]
steamfreevault backup [--output <path>]
steamfreevault restore <path>
```

Ayrıca `status`, `history`, `providers list`, `providers check`, `config show|set|path` ve `version` alt komutları da desteklenir; `--json` bayrağı yapılandırılmış çıktı ve belirleyici çıkış kodları üretir.

Windows için NSIS `Setup.exe`, WiX `.msi`, Taşınabilir ZIP (`portable.marker` ile verileri `./data` içinde tutar), CLI ZIP ve yönetici yetkisi gerektirmeyen Görev Zamanlayıcı betiği (`packaging/windows/register-task.ps1`) sunulur. Linux (`x86_64` ve ARM64 uyumlu `aarch64`) için AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, XDG masaüstü kaydı (`packaging/linux/steamfreevault.desktop`) ve yetkisiz `systemd` kullanıcı zamanlayıcı birimleri (`packaging/systemd/steamfreevault.service` ve `packaging/systemd/steamfreevault.timer`) sağlanır.

## Güvenlik ve gizlilik

Gizli anahtarlar asla düz metin yapılandırma dosyalarına yazılmaz. Windows'ta API anahtarları (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) Windows Credential Manager (`windows-native`) içinde tutulur. Linux'ta Secret Service D-Bus (`sync-secret-service`, GNOME Keyring veya KWallet) kullanılır; anahtarlığı olmayan başsız sistemler ortam değişkenlerini bellekte okur (`HeadlessEnvVault`).

Steam OpenID 2.0 oturum açma işlemi sistem tarayıcınızda başlar ve 16 baytlık CSRF nonce (`sfv_nonce`) ile Steam `check_authentication` imza kontrolünden (`is_valid:true`) geçen tek kullanımlık `127.0.0.1` yerel dinleyicisine döner. Tauri ön yüzünün kabuk çalıştırma yetkisi yoktur, `redact_secrets` günlük dosyalarından anahtar ve imzaları temizler, veriler paketli WAL modlu SQLite (`steamfreevault.db`) içinde kalır ve telemetri sıfırdır.

Sürüm derlemeleri masaüstü güncelleyici paketlerini Ed25519 anahtarlarıyla (`TAURI_SIGNING_PRIVATE_KEY`) imzalar ve `SHA256SUMS.txt` ile CycloneDX SBOM yayınlar. Ayrıntılar için [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) ve [docs/THREAT_MODEL.md](../THREAT_MODEL.md) belgelerine bakın.

## Kurulum ve kaynaktan derleme

Windows yükleyicisi, Portable ZIP, AppImage, `.deb`, `.rpm`, CLI ve `systemd` kullanıcı zamanlayıcı kurulumu için [INSTALLATION-EN.md](../../INSTALLATION-EN.md) veya [INSTALLATION-DE.md](../../INSTALLATION-DE.md) kılavuzlarını izleyin.

Kaynaktan derlemek için Rust `1.80+`, Node.js LTS, `pnpm` ve Debian/Ubuntu üzerinde `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` ile `libsecret-1-dev` paketleri gerekir:

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Değişikliklerden sonra çalışma alanı doğrulama komutlarını çalıştırın:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Lisans ve bildirimler

SteamFreeVault, MIT Lisansı ([LICENSE](../../LICENSE)) altında yayımlanır. Ücretsiz oyun verileri aktif atıfla [GamerPower](https://www.gamerpower.com) açık API'sinden, salt okunur Steam Storefront JSON uç noktalarından ve isteğe bağlı IsThereAnyDeal veya RSS/JSON akışlarından alınır. Çerçeve telifleri ve üçüncü taraf bildirimleri [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) ve [docs/ARCHITECTURE.md](../ARCHITECTURE.md) dosyalarında yer alır.
