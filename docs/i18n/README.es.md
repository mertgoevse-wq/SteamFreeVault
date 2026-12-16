<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md"><strong>Español</strong></a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>No te pierdas ningún juego gratis.</strong> ("Never miss a free game.")</p>

<p>
  Aplicación de escritorio nativa y CLI sin interfaz gráfica para seguir juegos Free-to-Keep, DLCs gratuitos, paquetes, bandas sonoras y sorteos de Steam.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#capturas-de-pantalla">Capturas</a> ·
  <a href="#fuentes-de-descubrimiento">Fuentes</a> ·
  <a href="#modos-de-funcionamiento-y-cumplimiento-con-steam">Cumplimiento</a> ·
  <a href="#aplicaci%C3%B3n-de-escritorio-y-cli-sin-interfaz">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">Instalación (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">Instalación (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault rastrea descuentos temporales del 100 % en Steam y mantiene separados los títulos Free-to-Play permanentes. Nunca lee cookies del navegador, no inicia descargas de juegos y guarda cada oferta en una base de datos SQLite local.

## Qué rastrea SteamFreeVault

Cada oferta pasa por `classify_offer` y por una comprobación de precio cero (`current_price_cents == Some(0)`) antes de entrar al listado activo. Las fichas con precio superior a cero como `0.01` (`PriceMismatch`) o sin verificación de precio (`AmbiguousLicense`) quedan bloqueadas de la cola de reclamo.

| Categoría | Listado principal | Comportamiento |
|---|---|---|
| `FREE_TO_KEEP` | Incluida | Descuentos temporales del 100 % en juegos de pago de Steam |
| `FREE_DLC`, `FREE_EXPANSION` | Incluida | Contenido adicional gratuito verificado contra el juego base mediante `fullgame.appid` |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Incluida | Paquetes de tienda, bandas sonoras originales y objetos gratuitos |
| `EXTERNAL_KEY_GIVEAWAY` | Incluida | Sorteos externos enlazados mediante lista de hosts permitidos (`Unverified` en precio) |
| `FREE_TO_PLAY` | Pestaña aparte | Juegos base gratuitos permanentes separados de las promociones temporales |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Excluida | Ocultos por defecto (`is_excluded_by_default`) |

SteamFreeVault no añade nada a tus descargas ni a tu cola de instalación. `validate_external_url` rechaza enlaces con `steam://install/` o `steam://run/`.

## Capturas de pantalla

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="Resumen de SteamFreeVault en tema oscuro" width="100%" />
      <br />
      <sub>Resumen (tema oscuro)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="Listado Descubrir de SteamFreeVault en tema oscuro" width="100%" />
      <br />
      <sub>Explorar ofertas (tema oscuro)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="Cola asistida de SteamFreeVault en tema oscuro" width="100%" />
      <br />
      <sub>Cola de reclamo asistido (tema oscuro)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="Resumen de SteamFreeVault en tema claro" width="100%" />
      <br />
      <sub>Resumen (tema claro)</sub>
    </td>
  </tr>
</table>

## Fuentes de descubrimiento

El motor combina feeds públicos de sorteos con verificación directa en la tienda de Steam y fuentes opcionales configuradas por el usuario.

| ID de proveedor | Endpoint | Autenticación y límites | Función |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | Sin clave; muestra enlace activo hacia [GamerPower](https://www.gamerpower.com) | Fuente principal para sorteos de Steam y claves externas |
| `steam_store` | `store.steampowered.com/api/featuredcategories` y `appdetails` | JSON de solo lectura; retroceso `429` y caché local | Verifica precio `0.00`, descuento `100%`, tipo y juego base del DLC |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | Cabecera opcional `ITAD-API-Key`; muestra `Not configured` si falta | Cobertura secundaria filtrada por región |
| `authorized_feeds` | Feeds RSS, Atom o JSON en `https://` añadidos por el usuario | Protección SSRF (`validate_feed_url` bloquea `http://`, localhost e IPs privadas) | Lectura local de anuncios de editores |

SteamFreeVault nunca realiza scraping automático sobre SteamDB. Los enlaces de referencia solo se abren en el navegador tras superar la lista blanca de dominios.

## Modos de funcionamiento y cumplimiento con Steam

La API Web de Steamworks de Valve ofrece autenticación OpenID 2.0 y lectura opcional de biblioteca (`IPlayerService/GetOwnedGames/v1/`). Valve no proporciona ninguna API pública autorizada para que aplicaciones de terceros reclamen licencias de la tienda automáticamente. Los endpoints internos (`checkout/addfreelicense/` y `ClientRequestFreeLicense`) requieren extraer cookies de sesión del navegador o emular el cliente de Steam, por lo que SteamFreeVault no los utiliza.

| Modo | Identificador | Estado | Comportamiento |
|---|---|---|---|
| Modus A: Monitoreo | `Monitoring` | Compatible | Analiza fuentes, verifica precio cero, deduplica ofertas y envía alertas |
| Modus B: Cola de reclamo asistido | `AssistedClaim` | Predeterminado | Revisa precio, caducidad, región y juego base; abre `https://store.steampowered.com/app/<id>/` o `steam://store/<app_id>` en tu navegador (`MANUAL_ACTION_REQUIRED`) |
| Modus C: Reclamo automático | `AutoClaim` | Desactivado (`AUTO_CLAIM_UNSUPPORTED`) | Bloqueado en producción; las pruebas CI usan `DryRunClaimProvider` y `MockClaimProvider` con `is_simulated = true` |

Si configuras una clave de Steam Web API, `AssistedClaim` consulta `GetOwnedGames` tras el proceso para confirmar la propiedad; sin clave, registra `UNVERIFIED` o confirmación manual sin inventar estados `CLAIMED`.

## Aplicación de escritorio y CLI sin interfaz

Las reglas de dominio, la persistencia SQLite, los proveedores, los filtros de seguridad y la planificación residen en seis crates Rust (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). Tanto la aplicación de escritorio Tauri v2 como el binario independiente `steamfreevault` ejecutan ese mismo código compartido.

En escritorio (`apps/desktop`, binario `steamfreevault-desktop`), Tauri v2 renderiza con WebView2 en Windows y WebKitGTK en Linux, incluye bandeja del sistema, temas oscuro (`#0d1117`) y claro (`#f4f6f9`), traducciones en inglés y alemán y un asistente inicial de 12 pasos. Un bloqueo de archivo (`scan.lock`) evita escaneos simultáneos entre el escritorio y la CLI.

La CLI `steamfreevault` (`apps/cli`) compila sin entorno gráfico ni Node.js para servidores y dispositivos Linux ARM64:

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

También admite `status`, `history`, `providers list`, `providers check`, `config show|set|path` y `version`. La opción `--json` devuelve salida estructurada con códigos de salida deterministas.

En Windows se distribuyen instalador NSIS `Setup.exe`, paquete WiX `.msi`, archivo Portable ZIP (con `portable.marker` guardando datos en `./data`), CLI ZIP y un script sin privilegios para el Programador de tareas (`packaging/windows/register-task.ps1`). En Linux (`x86_64` y `aarch64` compatible con ARM64) se publican AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, acceso XDG (`packaging/linux/steamfreevault.desktop`) y temporizadores de usuario `systemd` sin privilegios (`packaging/systemd/steamfreevault.service` y `packaging/systemd/steamfreevault.timer`).

## Seguridad y privacidad

Los secretos nunca se escriben en texto plano en archivos de configuración. En Windows, las claves (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) se almacenan en Windows Credential Manager (`windows-native`). En Linux, se guardan mediante Secret Service D-Bus (`sync-secret-service` con GNOME Keyring o KWallet); los servidores sin llavero leen variables de entorno en memoria (`HeadlessEnvVault`).

El inicio de sesión Steam OpenID 2.0 se abre en tu navegador del sistema y regresa a un puerto local `127.0.0.1` de un solo uso validado con un nonce CSRF de 16 bytes (`sfv_nonce`) y firma `check_authentication` (`is_valid:true`). El frontend de Tauri carece de permisos de ejecución de shell, `redact_secrets` oculta claves y firmas antes de escribir registros, los datos residen en SQLite WAL (`steamfreevault.db`) y la telemetría es cero.

Las publicaciones firman las actualizaciones de escritorio con claves Ed25519 (`TAURI_SIGNING_PRIVATE_KEY`) e incluyen SBOM CycloneDX junto con `SHA256SUMS.txt`. Consulta [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) y [docs/THREAT_MODEL.md](../THREAT_MODEL.md).

## Instalación y compilación desde el código fuente

Consulta [INSTALLATION-EN.md](../../INSTALLATION-EN.md) o [INSTALLATION-DE.md](../../INSTALLATION-DE.md) para instrucciones del instalador de Windows, Portable ZIP, AppImage, `.deb`, `.rpm`, CLI y temporizadores `systemd`.

Compilar desde el código fuente requiere Rust `1.80+`, Node.js LTS, `pnpm` y en Debian/Ubuntu los paquetes `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` y `libsecret-1-dev`:

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Ejecuta la verificación completa del workspace tras realizar cambios:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licencia y avisos

SteamFreeVault se distribuye bajo la licencia MIT ([LICENSE](../../LICENSE)). Las ofertas combinan datos de la API pública de [GamerPower](https://www.gamerpower.com) con atribución activa, endpoints JSON del Steam Storefront y fuentes opcionales de IsThereAnyDeal o RSS/JSON. Los créditos de bibliotecas y recursos aparecen en [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) y [docs/ARCHITECTURE.md](../ARCHITECTURE.md).
