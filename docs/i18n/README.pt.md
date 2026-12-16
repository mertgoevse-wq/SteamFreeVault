<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md"><strong>Português</strong></a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>Nunca perca um jogo grátis.</strong> ("Never miss a free game.")</p>

<p>
  Aplicativo desktop nativo e CLI headless para monitorar jogos Free-to-Keep, DLCs gratuitos, pacotes, trilhas sonoras e sorteios na Steam.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#capturas-de-tela">Capturas</a> ·
  <a href="#fontes-de-descoberta">Fontes</a> ·
  <a href="#modos-de-opera%C3%A7%C3%A3o-e-conformidade-com-a-steam">Conformidade</a> ·
  <a href="#aplicativo-desktop-e-cli-headless">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">Instalação (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">Instalação (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

O SteamFreeVault acompanha promoções temporárias com 100% de desconto na Steam e mantém jogos Free-to-Play permanentes separados da sua fila. Ele nunca lê cookies do navegador, não inicia downloads de jogos e armazena tudo em um banco SQLite local.

## O que o SteamFreeVault monitora

Cada oferta passa por `classify_offer` e pela verificação de preço zero (`current_price_cents == Some(0)`) antes de entrar no feed ativo. Itens com preço acima de zero como `0.01` (`PriceMismatch`) ou sem verificação de valor (`AmbiguousLicense`) ficam bloqueados na fila de resgate.

| Categoria | Feed padrão | Comportamento |
|---|---|---|
| `FREE_TO_KEEP` | Incluída | Descontos temporários de 100% em jogos pagos da Steam |
| `FREE_DLC`, `FREE_EXPANSION` | Incluída | Conteúdos extras gratuitos com checagem de jogo base via `fullgame.appid` |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Incluída | Pacotes da loja, trilhas sonoras originais e itens gratuitos |
| `EXTERNAL_KEY_GIVEAWAY` | Incluída | Sorteios externos abertos por links permitidos (`Unverified` no preço) |
| `FREE_TO_PLAY` | Aba separada | Jogos base gratuitos permanentes mantidos fora das promoções temporárias |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Excluída | Ocultados por padrão (`is_excluded_by_default`) |

O SteamFreeVault não adiciona nada à sua fila de downloads ou instalações. A função `validate_external_url` rejeita links `steam://install/` e `steam://run/`.

## Capturas de tela

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="Visão geral do SteamFreeVault no tema escuro" width="100%" />
      <br />
      <sub>Visão geral (tema escuro)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="Feed Descobrir do SteamFreeVault no tema escuro" width="100%" />
      <br />
      <sub>Descobrir ofertas (tema escuro)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="Fila assistida do SteamFreeVault no tema escuro" width="100%" />
      <br />
      <sub>Fila de resgate assistido (tema escuro)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="Visão geral do SteamFreeVault no tema claro" width="100%" />
      <br />
      <sub>Visão geral (tema claro)</sub>
    </td>
  </tr>
</table>

## Fontes de descoberta

A descoberta combina feeds públicos de sorteios com validação direta na loja Steam e fontes opcionais configuradas pelo usuário.

| ID do provedor | Endpoint | Autenticação e limites | Finalidade |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | Sem chave; exibe link ativo para [GamerPower](https://www.gamerpower.com) | Fonte principal de sorteios Steam e chaves externas |
| `steam_store` | `store.steampowered.com/api/featuredcategories` e `appdetails` | JSON somente leitura; recuo `429` e cache local | Confirma preço `0.00`, desconto `100%`, tipo e jogo base de DLC |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | Cabeçalho opcional `ITAD-API-Key`; exibe `Not configured` se vazio | Feed secundário filtrado por região |
| `authorized_feeds` | Feeds RSS, Atom ou JSON em `https://` configurados pelo usuário | Proteção SSRF (`validate_feed_url` bloqueia `http://`, localhost e IPs privados) | Leitura local de anúncios de publicadoras |

O SteamFreeVault nunca faz scraping automático do SteamDB. Links de referência só abrem no navegador após validação na lista de hosts permitidos.

## Modos de operação e conformidade com a Steam

A Steamworks Web API da Valve fornece autenticação via OpenID 2.0 e consulta opcional da biblioteca (`IPlayerService/GetOwnedGames/v1/`). A Valve não oferece nenhuma API pública autorizada para que softwares de terceiros resgatem licenças da loja automaticamente. Endpoints internos (`checkout/addfreelicense/` e `ClientRequestFreeLicense`) exigem captura de cookies do navegador ou emulação do cliente Steam, práticas que o SteamFreeVault recusa.

| Modo | Identificador | Status | Comportamento |
|---|---|---|---|
| Modus A: Monitoramento | `Monitoring` | Suportado | Verifica fontes, confirma preço zero, remove duplicatas e envia notificações |
| Modus B: Fila de resgate assistido | `AssistedClaim` | Padrão | Revalida preço, validade, região e jogo base; abre `https://store.steampowered.com/app/<id>/` ou `steam://store/<app_id>` no seu navegador (`MANUAL_ACTION_REQUIRED`) |
| Modus C: Resgate automático | `AutoClaim` | Desativado (`AUTO_CLAIM_UNSUPPORTED`) | Bloqueado em produção; testes de CI executam `DryRunClaimProvider` e `MockClaimProvider` com `is_simulated = true` |

Quando uma chave da Steam Web API está configurada, o modo `AssistedClaim` verifica a posse via `GetOwnedGames` após a conclusão no navegador; sem chave, registra `UNVERIFIED` ou confirmação manual sem fabricar registros `CLAIMED`.

## Aplicativo desktop e CLI headless

Toda a lógica de domínio, persistência SQLite, clientes de provedores, travas de segurança e agendamento fica isolada em seis crates Rust (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). O aplicativo desktop Tauri v2 e o binário autônomo `steamfreevault` executam exatamente esse mesmo código compartilhado.

No desktop (`apps/desktop`, binário `steamfreevault-desktop`), o Tauri v2 utiliza WebView2 no Windows e WebKitGTK no Linux, funciona na bandeja do sistema, traz temas escuro (`#0d1117`) e claro (`#f4f6f9`), oferece interface em inglês e alemão e guia inicial de 12 etapas. Uma trava de arquivo (`scan.lock`) impede varreduras simultâneas entre desktop e CLI.

A CLI headless `steamfreevault` (`apps/cli`) compila sem dependências gráficas ou Node.js para servidores e dispositivos Linux ARM64:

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

Os subcomandos `status`, `history`, `providers list`, `providers check`, `config show|set|path` e `version` também estão disponíveis, com suporte a `--json` e códigos de saída determinísticos.

Para Windows há instalador NSIS `Setup.exe`, pacote WiX `.msi`, Portable ZIP (com `portable.marker` gravando dados locais em `./data`), CLI ZIP e script sem privilégios para o Agendador de Tarefas (`packaging/windows/register-task.ps1`). Para Linux (`x86_64` e `aarch64` pronto para ARM64) há AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, entrada XDG (`packaging/linux/steamfreevault.desktop`) e unidades de usuário `systemd` sem privilégios (`packaging/systemd/steamfreevault.service` e `packaging/systemd/steamfreevault.timer`).

## Segurança e privacidade

Credenciais nunca são salvas em texto puro no disco. No Windows, as chaves de API (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) vão para o Windows Credential Manager (`windows-native`). No Linux, vão para o Secret Service D-Bus (`sync-secret-service` via GNOME Keyring ou KWallet); ambientes headless sem chaveiro leem variáveis de ambiente em memória (`HeadlessEnvVault`).

A autenticação Steam OpenID 2.0 abre o navegador do sistema e retorna a um listener local `127.0.0.1` temporário validado por nonce CSRF de 16 bytes (`sfv_nonce`) e verificação `check_authentication` (`is_valid:true`). O frontend Tauri não tem permissão de execução no shell, `redact_secrets` oculta chaves e assinaturas nos logs locais, os dados ficam no SQLite em modo WAL (`steamfreevault.db`) e a telemetria é zero.

As versões oficiais assinam atualizações do app com chaves Ed25519 (`TAURI_SIGNING_PRIVATE_KEY`) e publicam SBOM CycloneDX junto com `SHA256SUMS.txt`. Veja detalhes em [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) e [docs/THREAT_MODEL.md](../THREAT_MODEL.md).

## Instalação e compilação do código-fonte

Consulte [INSTALLATION-EN.md](../../INSTALLATION-EN.md) ou [INSTALLATION-DE.md](../../INSTALLATION-DE.md) para instaladores Windows, Portable ZIP, AppImage, `.deb`, `.rpm`, CLI e timers `systemd`.

Compilar pelo código-fonte exige Rust `1.80+`, Node.js LTS, `pnpm` e, no Debian/Ubuntu, os pacotes `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` e `libsecret-1-dev`:

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Execute todas as verificações do workspace após alterações:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licença e avisos

O SteamFreeVault é distribuído sob a licença MIT ([LICENSE](../../LICENSE)). As ofertas utilizam dados da API pública da [GamerPower](https://www.gamerpower.com) com atribuição ativa, combinados com endpoints JSON do Steam Storefront e feeds opcionais da IsThereAnyDeal ou RSS/JSON. A lista completa de avisos de terceiros e créditos de interface consta em [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) e [docs/ARCHITECTURE.md](../ARCHITECTURE.md).
