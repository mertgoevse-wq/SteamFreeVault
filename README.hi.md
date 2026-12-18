<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Steam पर स्थायी रूप से मुफ़्त गेम और DLC खोजने, प्रबंधित करने और क्لیم करने के लिए अंतिम, सुरक्षित और उच्च-प्रदर्शन Rust और Tauri डेस्कटॉप और CLI सूट</strong>
</p>

<p align="center">
  <a href="README.md">English</a> •
  <a href="README.de.md">Deutsch</a> •
  <a href="README.tr.md">Türkçe</a> •
  <a href="README.es.md">Español</a> •
  <a href="README.fr.md">Français</a> •
  <a href="README.pt.md">Português</a> •
  <a href="README.zh.md">中文</a> •
  <a href="README.hi.md">हिन्दी</a> •
  <a href="README.ja.md">日本語</a> •
  <a href="README.it.md">Italiano</a> •
  <a href="README.ru.md">Русский</a>
</p>

[![Rust Workspace CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![Desktop UI CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2.13-blueviolet.svg)](https://tauri.app/)
[![React 19](https://img.shields.io/badge/React-19-61dafb.svg)](https://react.dev/)

</div>

---

<p align="center">
  <img src="./assets/screenshots/aurora-home-1280x800.png" alt="Project Aurora Overview" width="49%">
  <img src="./assets/screenshots/aurora-game-wall-1920x1080.png" alt="Project Aurora Universal Game Wall 2.0" width="49%">
</p>


## 🌟 अवलोकन

**SteamFreeVault** गेमर्स और संग्राहकों के लिए एक पेशेवर डेस्कटॉप और CLI एप्लिकेशन है जो सीमित समय के सौदों को छोड़े बिना Steam पर स्थायी रूप से मुफ़्त गेम, 100% छूट और giveaways खोजने और प्रबंधित करने में मदद करता है।

एक उच्च-प्रदर्शन **Rust Workspace** बैकएंड और बिजली-तेज़ **Tauri v2 + React 19** यूजर इंटरफेस के साथ निर्मित, SteamFreeVault पूर्ण सुरक्षा, OS कीरिंग वॉल्ट में सुरक्षित टोकन स्टोरेज, मजबूत SQLite स्थिरता और सुंदर **Nano Banana 3** डिज़ाइन सिस्टम को जोड़ता है।

---

## 🚀 मुख्य features

- **मल्टी-प्रोvider इंजन (`sfv-providers`)**: स्वचालित डीडुप्लीकेशन के साथ Steam Store API, GamerPower Giveaways, IsThereAnyDeal (ITAD) और सत्यापित RSS फ़ीड से लाइव सौदों को एकत्र करता है।
- **सुरक्षित प्रमाणीकरण और क्रेडेंशियल वॉल्ट (`sfv-auth`)**: आधिकारिक Steam OpenID Loopback प्रमाणीकरण को एकीकृत करता है और OS कीरिंग (Windows Credential Manager / macOS Keychain / Linux Secret Service) में सत्र टोकन को सुरक्षित रूप से संग्रहीत करता है डिस्क पर कोई सादा पाठ रहस्य नहीं।
- **सहायता प्राप्त क्लेम कतार (`sfv-claims`)**: सख्त सुरक्षा दिशानिर्देशों के साथ क्लेम जीवनचक्र का प्रबंधन करता है। नोट: चूंकि Valve कोई आधिकारिक स्वचालित लाइसेंस क्लेम API प्रदान नहीं करता है, इसलिए स्वचालित क्लेम मोड (`AutoClaim`) स्थायी रूप से अक्षम रहता है (`AUTO_CLAIM_UNSUPPORTED`)। इसके बजाय, यह ड्राई-रन सिमुलेशन और URL व्हाइटलिस्ट (`sfv_core::url_guard`) के साथ एक सहायक क्लेम कतार का उपयोग करता है।
- **बैकग्राउंड शेड्यूलर और सिस्टम ट्रे (`sfv-scheduler`)**: घातीय बैकऑफ़ के साथ स्वचालित आव periodic स्कैन, शांत घंटे (Quiet Hours) कॉन्फ़िगरेशन, सिस्टम ट्रे एकीकरण, ऑटोस्टार्ट प्रबंधन और मूल सूचनाएं।
- **हेッドレス CLI (`apps/cli`)**: सर्فرs और स्क्रिप्टs के लिए पूर्ण कमांड-लाइन इंटरफ़ेस जो डेस्कटॉप ऐप के समान कोर लॉजिक का उपयोग करता है।
- **Tauri v2 डेस्कटॉप UI (`apps/desktop`)**: 11 immersive दृश्य, 12-चरण ऑनबोर्डिंग विज़ार्ड, पूर्ण अंग्रेजी और जर्मन स्थानीयकरण (विस्तार योग्य i18n आर्किटेक्चर), डार्क/लाइट थीम टॉगल और WCAG-AA अनुपालन।

---

## 🛡️ आर्किटेक्चर और क्रेट्स

SteamFreeVault को एक मॉड्यूलर Cargo Workspace के रूप में संरचित किया गया है:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # डोमेन मॉडल, वर्गीकरण नियम, URL गार्ड, पथ समाधान
│   ├── sfv-storage      # SQLite माइग्रेशन, डीडुप्लीकेशन, आंकड़े, बैकअप
│   ├── sfv-providers    # Steam, GamerPower, ITAD और RSS प्रदाता रजिस्ट्री
│   ├── sfv-auth         # Steam OpenID Loopback और OS कीरिंग वॉल्ट
│   ├── sfv-claims       # क्लेम कतार, सुरक्षा सुरक्षा उपाय, ड्राई-रन सिमुलेशन
│   └── sfv-scheduler    # बैकग्राउंड पोलिंग, शांत घंटे, सूचनाएं, ऑटोस्टार्ट
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS UI
│   └── cli              # हेडलेस CLI इंटरफ़ेस
└── docs/                # आर्किटेक्चर, डिज़ाइन सिस्टम, अनुसंधान और unslop ऑडिट
```

---

## 🛠️ तकनीकी स्टैक

- **बैकएंड**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **फ्रंटएंड**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **डेस्कटॉप**: Tauri v2, WebView2.
- **गुणवत्ता और डिज़ाइन**: Prettier, ESLint, Ruff, Black, Nano Banana 3 डिज़ाइन टोकन, कड़े Clippy `-D warnings`।

---

## 📦 त्वरित आरंभ और स्थापना

### पूर्वापेक्षाएँ
- Rust Stable Toolchain (`rustup`)
- Node.js LTS और pnpm
- MSVC Build Tools (Windows) या webkit2gtk / build-essential (Linux)

### डेस्कटॉप ऐप बनाएँ और चलाएँ
```bash
# फ्रंटएंड निर्भरताएँ स्थापित करें
pnpm --dir apps/desktop install

# Tauri विकास मोड शुरू करें
pnpm --dir apps/desktop tauri dev
```

### CLI बनाएँ और चलाएँ
```bash
# हेडलेस CLI बनाएँ
cargo build --release --bin steamfreevault

# CLI स्थिति की जाँच करें
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 गुणवत्ता और परीक्षण सत्यापन

सभी Rust कार्यक्षेत्र परीक्षण, फ्रंटएंड यूनिट परीक्षण और Playwright E2E ब्राउज़र परीक्षण 100% सफलता के साथ चलते हैं:

```bash
# सभी Rust कार्यक्षेत्र जाँच और परीक्षण चलाएँ
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# फ्रंटएंड परीक्षण और E2E जाँच चलाएँ
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 लाइसेंस

**MIT लाइसेंस** के तहत लाइसेंस प्राप्त है। अधिक विवरण के लिए `LICENSE` फ़ाइल देखें।

<div align="center">
  <p>🤖 Claude Code के साथ उत्पन्न • Nano Banana 3 डिज़ाइन सिस्टम</p>
</div>
