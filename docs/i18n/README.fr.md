<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md"><strong>Français</strong></a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>Ne manquez aucun jeu gratuit.</strong> ("Never miss a free game.")</p>

<p>
  Application de bureau native et CLI sans interface graphique pour suivre les jeux Steam Free-to-Keep, DLC gratuits, bundles, bandes originales et concours.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#captures-d%C3%A9cran">Captures</a> ·
  <a href="#sources-de-d%C3%A9couverte">Sources</a> ·
  <a href="#modes-de-fonctionnement-et-conformit%C3%A9-steam">Conformité</a> ·
  <a href="#application-de-bureau-et-cli-sans-interface">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">Installation (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">Installation (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault suit les promotions temporaires à 100 % de réduction sur Steam tout en séparant les jeux Free-to-Play permanents. Vos cookies de navigateur restent intacts. Chaque offre est stockée localement dans SQLite.

## Ce que SteamFreeVault suit

Chaque fiche passe par `classify_offer` et une vérification du prix nul (`current_price_cents == Some(0)`) avant d'entrer dans le flux actif. Les offres à prix supérieur à zéro comme `0.01` (`PriceMismatch`) ou sans tarif vérifié (`AmbiguousLicense`) restent exclues de la file de réclamation.

| Catégorie | Flux par défaut | Comportement |
|---|---|---|
| `FREE_TO_KEEP` | Inclus | Remises temporaires à 100 % sur des jeux Steam payants |
| `FREE_DLC`, `FREE_EXPANSION` | Inclus | Contenus additionnels gratuits vérifiés avec le jeu de base via `fullgame.appid` |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Inclus | Packs boutique, bandes originales et objets gratuits |
| `EXTERNAL_KEY_GIVEAWAY` | Inclus | Concours tiers ouverts via des liens autorisés (`Unverified` pour le prix) |
| `FREE_TO_PLAY` | Onglet séparé | Titres gratuits permanents séparés des offres à durée limitée |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Exclu | Filtrés par défaut (`is_excluded_by_default`) |

SteamFreeVault n'ajoute rien à vos téléchargements ni à votre file d'installation. `validate_external_url` bloque les liens `steam://install/` et `steam://run/`.

## Captures d'écran

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="Vue d'ensemble SteamFreeVault en thème sombre" width="100%" />
      <br />
      <sub>Vue d'ensemble (thème sombre)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="Flux Découvrir SteamFreeVault en thème sombre" width="100%" />
      <br />
      <sub>Flux Découvrir (thème sombre)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="File de réclamation assistée SteamFreeVault en thème sombre" width="100%" />
      <br />
      <sub>File de réclamation assistée (thème sombre)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="Vue d'ensemble SteamFreeVault en thème clair" width="100%" />
      <br />
      <sub>Vue d'ensemble (thème clair)</sub>
    </td>
  </tr>
</table>

## Sources de découverte

La détection associe des flux publics de concours à une vérification directe sur la boutique Steam et à des sources optionnelles configurées par l'utilisateur.

| Identifiant | Point d'accès | Authentification et limites | Rôle |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | Aucune clé requise; affiche un lien actif vers [GamerPower](https://www.gamerpower.com) | Source principale pour les giveaways Steam et clés externes |
| `steam_store` | `store.steampowered.com/api/featuredcategories` et `appdetails` | JSON en lecture seule; backoff `429` et cache local | Vérifie le prix à `0.00`, la remise de `100%`, le type et le jeu de base d'un DLC |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | En-tête optionnel `ITAD-API-Key`; indique `Not configured` si absent | Flux secondaire filtré par région |
| `authorized_feeds` | Flux RSS, Atom ou JSON en `https://` configurés localement | Protection SSRF (`validate_feed_url` bloque `http://`, localhost et IPs privées) | Analyse locale des annonces d'éditeurs |

SteamDB n'est jamais aspiré automatiquement. Les liens de référence ne s'ouvrent dans votre navigateur qu'après contrôle sur la liste blanche d'hôtes.

## Modes de fonctionnement et conformité Steam

L'API Web Steamworks de Valve fournit l'authentification OpenID 2.0 et la lecture optionnelle de la bibliothèque (`IPlayerService/GetOwnedGames/v1/`). Valve ne propose aucune API publique autorisée permettant à un logiciel tiers de réclamer automatiquement une licence sur la boutique. Les points d'accès internes (`checkout/addfreelicense/` et `ClientRequestFreeLicense`) exigent des cookies de session navigateur ou l'émulation du client Steam, ce que SteamFreeVault refuse d'utiliser.

| Mode | Identifiant | Statut | Comportement |
|---|---|---|---|
| Modus A : Monitoring | `Monitoring` | Pris en charge | Analyse les sources, vérifie le prix nul, déduplique les offres et envoie des alertes |
| Modus B : File de réclamation assistée | `AssistedClaim` | Par défaut | Contrôle le prix, l'expiration, la région et le jeu de base; ouvre `https://store.steampowered.com/app/<id>/` ou `steam://store/<app_id>` dans votre navigateur (`MANUAL_ACTION_REQUIRED`) |
| Modus C : Auto-Claim | `AutoClaim` | Désactivé (`AUTO_CLAIM_UNSUPPORTED`) | Bloqué en production; les tests CI exécutent `DryRunClaimProvider` et `MockClaimProvider` avec `is_simulated = true` |

Lorsqu'une clé API Web Steam est enregistrée, `AssistedClaim` interroge `GetOwnedGames` pour confirmer la possession après validation; sans clé, l'application enregistre `UNVERIFIED` ou une confirmation manuelle sans inventer de statut `CLAIMED`.

## Application de bureau et CLI sans interface

Toutes les règles métier, la persistance SQLite, les fournisseurs, les garde-fous et la planification résident dans six crates Rust (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). L'application Tauri v2 et le binaire autonome `steamfreevault` exécutent exactement le même code Rust.

Sur bureau (`apps/desktop`, binaire `steamfreevault-desktop`), Tauri v2 s'appuie sur WebView2 sous Windows et WebKitGTK sous Linux, gère l'icône de zone de notification, propose des thèmes sombre (`#0d1117`) et clair (`#f4f6f9`), inclut les traductions anglaise et allemande ainsi qu'un assistant en 12 étapes. Un verrou fichier (`scan.lock`) empêche les analyses simultanées entre l'application et la CLI.

La CLI `steamfreevault` (`apps/cli`) compile sans dépendances graphiques ni Node.js pour serveurs et cartes Linux ARM64 :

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

Les commandes `status`, `history`, `providers list`, `providers check`, `config show|set|path` et `version` sont également disponibles. L'option `--json` produit une sortie structurée avec des codes de retour déterministes.

Côté Windows, les paquets incluent l'installeur NSIS `Setup.exe`, le paquet WiX `.msi`, l'archive Portable ZIP (avec `portable.marker` stockant les données dans `./data`), l'archive CLI ZIP et un script Planificateur de tâches sans droits administrateur (`packaging/windows/register-task.ps1`). Côté Linux (`x86_64` et ARM64 `aarch64`), les builds génèrent AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, un fichier `.desktop` (`packaging/linux/steamfreevault.desktop`) et des unités utilisateur `systemd` non privilégiées (`packaging/systemd/steamfreevault.service` et `packaging/systemd/steamfreevault.timer`).

## Sécurité et confidentialité

Aucun secret n'est écrit en clair dans les fichiers de configuration. Sous Windows, les clés API (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) passent par le Gestionnaire d'informations d'identification Windows (`windows-native`). Sous Linux, elles passent par Secret Service D-Bus (`sync-secret-service` via GNOME Keyring ou KWallet); les serveurs sans trousseau lisent les variables d'environnement en mémoire (`HeadlessEnvVault`).

La connexion Steam OpenID 2.0 s'effectue dans votre navigateur système via un écouteur local `127.0.0.1` protégé par un nonce CSRF de 16 octets (`sfv_nonce`) et la vérification `check_authentication` (`is_valid:true`). L'interface Tauri ne dispose d'aucun droit d'exécution shell, `redact_secrets` masque clés et signatures dans les journaux locaux, les données restent dans SQLite WAL (`steamfreevault.db`) et aucune télémétrie n'est collectée.

Les versions publiées signent les mises à jour Tauri avec Ed25519 (`TAURI_SIGNING_PRIVATE_KEY`) et fournissent des SBOM CycloneDX ainsi que `SHA256SUMS.txt`. Consultez [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) et [docs/THREAT_MODEL.md](../THREAT_MODEL.md).

## Installation et compilation depuis les sources

Consultez [INSTALLATION-EN.md](../../INSTALLATION-EN.md) ou [INSTALLATION-DE.md](../../INSTALLATION-DE.md) pour les installateurs Windows, Portable ZIP, AppImage, `.deb`, `.rpm`, la CLI et les timers utilisateur `systemd`.

La compilation requiert Rust `1.80+`, Node.js LTS, `pnpm` et, sous Debian/Ubuntu, les paquets de développement `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` et `libsecret-1-dev` :

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Exécutez les vérifications du workspace après modification :

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licence et mentions légales

SteamFreeVault est publié sous licence MIT ([LICENSE](../../LICENSE)). Les données de giveaways proviennent de l'API publique [GamerPower](https://www.gamerpower.com) avec attribution active, complétées par les endpoints JSON du Steam Storefront et des flux IsThereAnyDeal ou RSS/JSON optionnels. Les crédits complets des bibliothèques et ressources figurent dans [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) et [docs/ARCHITECTURE.md](../ARCHITECTURE.md).
