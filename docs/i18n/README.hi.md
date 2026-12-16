<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md"><strong>हिन्दी</strong></a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>कोई भी मुफ्त गेम न चूकें।</strong> ("Never miss a free game.")</p>

<p>
  Steam पर सीमित समय के लिए मुफ्त मिलने वाले गेम्स, DLC, बंडल, साउंडट्रैक और गिवअवे को ट्रैक करने वाला लोकल-फर्स्ट डेस्कटॉप ऐप और हेडलेस CLI।
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%8D%E0%A4%B0%E0%A5%80%E0%A4%A8%E0%A4%B6%E0%A5%89%E0%A4%9F">स्क्रीनशॉट</a> ·
  <a href="#%E0%A4%96%E0%A5%8B%E0%A4%9C-%E0%A4%B8%E0%A5%8D%E0%A4%B0%E0%A5%8B%E0%A4%A4">स्रोत</a> ·
  <a href="#%E0%A4%95%E0%A4%BE%E0%A4%B0%E0%A5%8D%E0%A4%AF-%E0%A4%AA%E0%A5%8D%E0%A4%B0%E0%A4%A3%E0%A4%BE%E0%A4%B2%E0%A5%80-%E0%A4%94%E0%A4%B0-steam-%E0%A4%85%E0%A4%A8%E0%A5%81%E0%A4%AA%E0%A4%BE%E0%A4%B2%E0%A4%A8">अनुपालन</a> ·
  <a href="#%E0%A4%A1%E0%A5%87%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A4%9F%E0%A5%89%E0%A4%AA-%E0%A4%90%E0%A4%AA-%E0%A4%94%E0%A4%B0-%E0%A4%B9%E0%A5%87%E0%A4%A1%E0%A4%B2%E0%A5%87%E0%A4%B8-cli">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">इंस्टॉलेशन (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">इंस्टॉलेशन (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault Steam पर सीमित समय की 100% छूट वाली पेशकशों को ट्रैक करता है और स्थायी Free-to-Play गेम्स को अलग रखता है। यह ब्राउजर कुकीज को कभी नहीं पढ़ता, अपने आप गेम डाउनलोड नहीं शुरू करता, और हर ऑफ़र को स्थानीय SQLite डेटाबेस में सहेजता है।

## SteamFreeVault क्या ट्रैक करता है

सक्रिय फीड में जुड़ने से पहले हर ऑफ़र `classify_offer` और शून्य-मूल्य जांच (`current_price_cents == Some(0)`) से गुजरता है। `0.01` जैसी कीमत (`PriceMismatch`) या बिना मूल्य सत्यापन (`AmbiguousLicense`) वाले ऑफ़र क्लेम कतार से बाहर रहते हैं।

| श्रेणी | डिफ़ॉल्ट फीड | व्यवहार |
|---|---|---|
| `FREE_TO_KEEP` | शामिल | सशुल्क Steam गेम्स पर सीमित समय के लिए 100% छूट |
| `FREE_DLC`, `FREE_EXPANSION` | शामिल | मुफ्त DLC और विस्तार, जिनके लिए `fullgame.appid` से बेस गेम जांचा जाता है |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | शामिल | स्टोर बंडल, साउंडट्रैक और मुफ्त इन-गेम सामग्री |
| `EXTERNAL_KEY_GIVEAWAY` | शामिल | अनुमत बाहरी लिंक वाले गिवअवे (`Unverified` मूल्य स्थिति) |
| `FREE_TO_PLAY` | अलग टैब | हमेशा मुफ्त रहने वाले बेस गेम्स, सीमित ऑफ़र से अलग |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | बाहर रखा गया | डिफ़ॉल्ट रूप से छिपाए जाते हैं (`is_excluded_by_default`) |

SteamFreeVault आपकी डाउनलोड या इंस्टॉल कतार में कुछ नहीं जोड़ता। `validate_external_url` सभी `steam://install/` और `steam://run/` लिंक को रोक देता है।

## स्क्रीनशॉट

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="डार्क थीम में SteamFreeVault ओवरव्यू" width="100%" />
      <br />
      <sub>ओवरव्यू (डार्क थीम)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="डार्क थीम में SteamFreeVault डिस्कवर फीड" width="100%" />
      <br />
      <sub>डिस्कवर फीड (डार्क थीम)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="डार्क थीम में SteamFreeVault असिस्टेड क्लेम कतार" width="100%" />
      <br />
      <sub>असिस्टेड क्लेम कतार (डार्क थीम)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="लाइट थीम में SteamFreeVault ओवरव्यू" width="100%" />
      <br />
      <sub>ओवरव्यू (लाइट थीम)</sub>
    </td>
  </tr>
</table>

## खोज स्रोत

खोज इंजन सार्वजनिक गिवअवे स्रोतों को सीधे Steam Storefront सत्यापन और वैकल्पिक उपयोगकर्ता स्रोतों के साथ जोड़ता है।

| प्रदाता ID | स्रोत एंडपॉइंट | प्रमाणीकरण और सीमा | उद्देश्य |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | किसी API कुंजी की आवश्यकता नहीं; [GamerPower](https://www.gamerpower.com) का सक्रिय लिंक दिखाता है | Steam गिवअवे और बाहरी कुंजी ऑफ़र खोजना |
| `steam_store` | `store.steampowered.com/api/featuredcategories` और `appdetails` | रीड-ओनली JSON; `429` बैकऑफ और लोकल कैश | लाइव `0.00` कीमत, `100%` छूट, ऐप प्रकार और DLC बेस गेम की पुष्टि |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | वैकल्पिक `ITAD-API-Key` हेडर; सेट न होने पर `Not configured` दिखाता है | क्षेत्र-आधारित द्वितीयक गिवअवे फीड |
| `authorized_feeds` | उपयोगकर्ता द्वारा जोड़े गए `https://` RSS, Atom या JSON फीड | SSRF सुरक्षा (`validate_feed_url` द्वारा `http://`, localhost, निजी IP अवरुद्ध) | प्रकाशक घोषणाओं को स्थानीय रूप से पढ़ना |

SteamFreeVault कभी भी SteamDB को स्वचालित रूप से स्क्रैप नहीं करता। संदर्भ लिंक होस्ट अनुमति सूची से पास होने के बाद ही ब्राउजर में खुलते हैं।

## कार्य प्रणाली और Steam अनुपालन

Valve की Steamworks Web API केवल OpenID 2.0 पहचान सत्यापन और वैकल्पिक लाइब्रेरी जांच (`IPlayerService/GetOwnedGames/v1/`) प्रदान करती है। Valve तीसरे पक्ष के ऐप्स को स्टोर लाइसेंस अपने आप क्लेम करने के लिए कोई अधिकृत सार्वजनिक API नहीं देता। `checkout/addfreelicense/` या `ClientRequestFreeLicense` जैसे आंतरिक एंडपॉइंट ब्राउजर कुकीज या क्लाइंट सत्र की नकल मांगते हैं, इसलिए SteamFreeVault उनका उपयोग बिल्कुल नहीं करता।

| मोड | पहचान | स्थिति | व्यवहार |
|---|---|---|---|
| Modus A: मॉनिटरिंग | `Monitoring` | समर्थित | स्रोतों को स्कैन करता है, शून्य कीमत जांचता है और स्थानीय सूचनाएं भेजता है |
| Modus B: असिस्टेड क्लेम कतार | `AssistedClaim` | डिफ़ॉल्ट | कीमत, समाप्ति समय, क्षेत्र और DLC बेस गेम जांचकर आपके ब्राउजर में `https://store.steampowered.com/app/<id>/` या `steam://store/<app_id>` खोलता है (`MANUAL_ACTION_REQUIRED`) |
| Modus C: ऑटो-क्लेम | `AutoClaim` | अक्षम (`AUTO_CLAIM_UNSUPPORTED`) | प्रोडक्शन में बंद; CI परीक्षण `is_simulated = true` के साथ `DryRunClaimProvider` और `MockClaimProvider` चलाते हैं |

यदि Steam Web API कुंजी सेट है, तो `AssistedClaim` चेकआउट के बाद `GetOwnedGames` से स्वामित्व की पुष्टि करता है; कुंजी के बिना यह गलत `CLAIMED` स्थिति बनाए बिना `UNVERIFIED` या उपयोगकर्ता-पुष्ट स्थिति सहेजता है।

## डेस्कटॉप ऐप और हेडलेस CLI

सभी डोमेन नियम, SQLite डेटाबेस, प्रदाता क्लाइंट, सुरक्षा जांच और शेड्यूलिंग छह Rust क्रेट्स (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`) में रहते हैं। Tauri v2 डेस्कटॉप ऐप और स्वतंत्र `steamfreevault` CLI दोनों यही साझा कोड चलाते हैं।

डेस्कटॉप पर (`apps/desktop`, बाइनरी `steamfreevault-desktop`), Tauri v2 Windows पर WebView2 और Linux पर WebKitGTK का उपयोग करता है, सिस्टम ट्रे में बैकग्राउंड रन सपोर्ट करता है, डार्क (`#0d1117`) व लाइट (`#f4f6f9`) थीम देता है और अंग्रेजी तथा जर्मन भाषा के साथ 12-चरणों वाला ऑनबोर्डिंग प्रदान करता है। एक सलाहकारी फ़ाइल लॉक (`scan.lock`) डेस्कटॉप और CLI को एक साथ स्कैन चलाने से रोकता है।

हेडलेस `steamfreevault` CLI (`apps/cli`) बिना GUI या Node.js के सर्वर और Linux ARM64 उपकरणों के लिए कंपाइल होता है:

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

आप `status`, `history`, `providers list`, `providers check`, `config show|set|path` और `version` कमांड भी चला सकते हैं। `--json` विकल्प मशीनी आउटपुट और स्पष्ट एग्जिट कोड देता है।

Windows पैकेज में NSIS `Setup.exe`, WiX `.msi`, पोर्टेबल ZIP (`portable.marker` के साथ `./data` में स्थानीय डेटा), CLI ZIP और बिना एडमिन अधिकार वाली टास्क शेड्यूलर स्क्रिप्ट (`packaging/windows/register-task.ps1`) शामिल हैं। Linux (`x86_64` और ARM64 `aarch64`) के लिए AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, XDG डेस्कटॉप प्रविष्टि (`packaging/linux/steamfreevault.desktop`) और सामान्य यूजर `systemd` टाइमर (`packaging/systemd/steamfreevault.service` और `packaging/systemd/steamfreevault.timer`) उपलब्ध हैं।

## सुरक्षा और गोपनीयता

कोई भी API कुंजी या रहस्य सादे टेक्स्ट फ़ाइलों में नहीं सहेजा जाता। Windows पर `keyring` (`windows-native`) कुंजियों (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) को Windows Credential Manager में रखता है। Linux पर Secret Service D-Bus (`sync-secret-service`, GNOME Keyring या KWallet) का उपयोग होता है; बिना कीरिंग वाले हेडलेस सिस्टम `HeadlessEnvVault` के माध्यम से एनवायरनमेंट वेरिएबल पढ़ते हैं।

Steam OpenID 2.0 साइन-इन आपके सिस्टम ब्राउजर में खुलता है और 16-बाइट CSRF नॉन्स (`sfv_nonce`) तथा Steam `check_authentication` (`is_valid:true`) से सत्यापित `127.0.0.1` लूपबैक पोर्ट पर लौटता है। Tauri फ्रंटएंड के पास शेल चलाने की कोई अनुमति नहीं है, `redact_secrets` लॉग लिखने से पहले कुंजियां व हस्ताक्षर हटा देता है, सारा डेटा बंडल्ड WAL-मोड SQLite (`steamfreevault.db`) में रहता है, और कोई टेलीमेट्री नहीं भेजी जाती।

रिलीज़ बिल्ड Tauri अपडेटर पैकेज को Ed25519 कुंजी (`TAURI_SIGNING_PRIVATE_KEY`) से हस्ताक्षरित करते हैं और `SHA256SUMS.txt` के साथ CycloneDX SBOM प्रकाशित करते हैं। पूरी जानकारी के लिए [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) और [docs/THREAT_MODEL.md](../THREAT_MODEL.md) पढ़ें।

## इंस्टॉलेशन और स्रोत से निर्माण

Windows इंस्टॉलर, पोर्टेबल ZIP, AppImage, `.deb`, `.rpm`, CLI और `systemd` यूजर टाइमर निर्देशों के लिए [INSTALLATION-EN.md](../../INSTALLATION-EN.md) या [INSTALLATION-DE.md](../../INSTALLATION-DE.md) देखें।

स्रोत से बिल्ड करने के लिए Rust `1.80+`, Node.js LTS, `pnpm` और Debian/Ubuntu पर `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libsecret-1-dev` पैकेज चाहिए:

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

बदलाव के बाद वर्कस्पेस सत्यापन कमांड चलाएं:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## लाइसेंस और सूचनाएं

SteamFreeVault MIT लाइसेंस ([LICENSE](../../LICENSE)) के अंतर्गत जारी किया गया है। गिवअवे सूची के लिए [GamerPower](https://www.gamerpower.com) API को सक्रिय श्रेय के साथ उपयोग किया जाता है, जिसके साथ Steam Storefront JSON एंडपॉइंट और वैकल्पिक IsThereAnyDeal या RSS/JSON फीड काम करते हैं। फ़्रेमवर्क श्रेय और थर्ड-पार्टी विवरण [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) तथा [docs/ARCHITECTURE.md](../ARCHITECTURE.md) में दर्ज हैं।
