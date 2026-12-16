<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md">Deutsch</a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md"><strong>简体中文</strong></a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>不错过任何免费游戏。</strong> ("Never miss a free game.")</p>

<p>
  本地优先的桌面客户端与无头命令行工具，用于追踪 Steam 限时免费领取游戏、免费 DLC、捆绑包、原声带与赠品活动。
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#%E7%95%8C%E9%9D%A2%E6%88%AA%E5%9B%BE">截图</a> ·
  <a href="#%E5%8F%91%E7%8E%B0%E6%9D%A5%E6%BA%90">来源</a> ·
  <a href="#%E8%BF%90%E8%A1%8C%E6%A8%A1%E5%BC%8F%E4%B8%8E-steam-%E5%90%88%E8%A7%84%E6%80%A7">合规说明</a> ·
  <a href="#%E6%A1%8C%E9%9D%A2%E5%AE%A2%E6%88%B7%E7%AB%AF%E4%B8%8E%E6%97%A0%E5%A4%B4-cli">CLI</a> ·
  <a href="../../INSTALLATION-EN.md">安装指南 (EN)</a> ·
  <a href="../../INSTALLATION-DE.md">安装指南 (DE)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault 专注追踪 Steam 限时 100% 折扣活动，并将永久免费游玩（Free-to-Play）游戏分开展示。它不会读取浏览器 Cookie，不会触发游戏下载，所有记录都保存在本地 SQLite 数据库中。

## 追踪范围与过滤规则

每条活动信息都会经过 `classify_offer` 分类和零价校验（`current_price_cents == Some(0)`），才会进入有效列表。价格不为零（例如 `0.01`，标记为 `PriceMismatch`）或缺少价格核验（`AmbiguousLicense`）的条目都会被拦截，不会进入领取队列。

| 类别 | 默认列表 | 行为说明 |
|---|---|---|
| `FREE_TO_KEEP` | 包含 | 付费 Steam 游戏的限时 100% 折扣（领取后永久保留） |
| `FREE_DLC`, `FREE_EXPANSION` | 包含 | 免费扩展与 DLC，通过 `fullgame.appid` 校验是否拥有本体 |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | 包含 | 商店免费捆绑包、原声带与游戏内物品 |
| `EXTERNAL_KEY_GIVEAWAY` | 包含 | 经白名单校验的第三方发码活动（价格状态为 `Unverified`） |
| `FREE_TO_PLAY` | 独立分页 | 永久免费基础游戏，避免与限时喜加一混杂 |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | 排除 | 默认过滤（`is_excluded_by_default`） |

SteamFreeVault 不会向 Steam 下载或安装队列添加任何内容。`validate_external_url` 会拒绝所有 `steam://install/` 和 `steam://run/` 链接。

## 界面截图

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="SteamFreeVault 深色主题总览界面" width="100%" />
      <br />
      <sub>总览页面（深色主题）</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="SteamFreeVault 深色主题发现列表" width="100%" />
      <br />
      <sub>发现列表（深色主题）</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="SteamFreeVault 深色主题辅助领取队列" width="100%" />
      <br />
      <sub>辅助领取队列（深色主题）</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="SteamFreeVault 浅色主题总览界面" width="100%" />
      <br />
      <sub>总览页面（浅色主题）</sub>
    </td>
  </tr>
</table>

## 发现来源

发现引擎结合公开赠品接口、Steam 商店直连核验以及可选的自定义数据源。

| 提供方 ID | 接口地址 | 认证与限流 | 用途 |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | 无需密钥；界面与文档均保留 [GamerPower](https://www.gamerpower.com) 有效署名链接 | 发现 Steam 免费活动与外部发码页面 |
| `steam_store` | `store.steampowered.com/api/featuredcategories` 与 `appdetails` | 只读 JSON；支持 `429` 退避与本地缓存 | 实时校验 `0.00` 价格、`100%` 折扣、应用类型及 DLC 本体依赖 |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | 可选 `ITAD-API-Key` 请求头；未配置时显示 `Not configured` | 按地区补充免费活动信息 |
| `authorized_feeds` | 用户配置的 `https://` RSS、Atom 或 JSON 订阅 | SSRF 防护（`validate_feed_url` 拦截 `http://`、localhost 与内网 IP） | 本地解析发行商公告订阅 |

SteamFreeVault 从不自动抓取 SteamDB；外部参考链接仅在通过域名白名单检查后于浏览器打开。

## 运行模式与 Steam 合规性

Valve 的 Steamworks Web API 提供 OpenID 2.0 身份验证与可选的游戏库查询（`IPlayerService/GetOwnedGames/v1/`），但并未向第三方软件开放自动领取商店许可的官方授权接口。诸如 `checkout/addfreelicense/` 或 `ClientRequestFreeLicense` 等内部接口需要窃取浏览器 Session Cookie 或模拟 Steam 客户端登录协议，因此 SteamFreeVault 完全不触碰这些接口。

| 模式 | 标识符 | 状态 | 说明 |
|---|---|---|---|
| Modus A: 监控模式 | `Monitoring` | 已支持 | 轮询数据源、校验零价并去重，同时发送本地通知 |
| Modus B: 辅助领取队列 | `AssistedClaim` | 默认模式 | 再次核验零价、有效期、地区及 DLC 本体后，在系统浏览器打开白名单链接 `https://store.steampowered.com/app/<id>/` 或 `steam://store/<app_id>`（`MANUAL_ACTION_REQUIRED`） |
| Modus C: 自动领取 | `AutoClaim` | 已禁用（`AUTO_CLAIM_UNSUPPORTED`） | 生产环境禁用；CI 自动化测试运行带 `is_simulated = true` 标记的 `DryRunClaimProvider` 与 `MockClaimProvider` |

配置 Steam Web API Key 后，`AssistedClaim` 会在结账后通过 `GetOwnedGames` 核对入库状态；未配置时则会记录 `UNVERIFIED` 或用户手动确认状态，绝不伪造 `CLAIMED` 记录。

## 桌面客户端与无头 CLI

领域模型、SQLite 存储、数据提供方、安全校验和后台调度全部封装在六个纯 Rust Workspace Crate 中（`sfv-core`、`sfv-storage`、`sfv-providers`、`sfv-auth`、`sfv-claims`、`sfv-scheduler`）。Tauri v2 桌面端与独立 `steamfreevault` CLI 共享同一套后端逻辑。

桌面客户端（`apps/desktop`，二进制名称 `steamfreevault-desktop`）在 Windows 上使用 WebView2，在 Linux 上使用 WebKitGTK，支持系统托盘驻留、深色（`#0d1117`）与浅色（`#f4f6f9`）主题、英文与德文界面以及 12 步初始化向导。跨进程文件锁（`scan.lock`）避免桌面端与 CLI 同时扫描冲突。

无头 CLI `steamfreevault`（`apps/cli`）不依赖图形界面或 Node.js 运行时，适合服务器与 Linux ARM64 设备：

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

同时支持 `status`、`history`、`providers list`、`providers check`、`config show|set|path` 和 `version` 子命令；传递 `--json` 可输出结构化结果并返回明确退出码。

Windows 发布物包括 NSIS `Setup.exe`、WiX `.msi`、便携版 ZIP（通过 `portable.marker` 将数据目录置于 `./data`）、CLI ZIP 以及非特权任务计划注册脚本（`packaging/windows/register-task.ps1`）。Linux（`x86_64` 与支持 ARM64 的 `aarch64`）提供 AppImage、`.deb`、`.rpm`、CLI `.tar.gz`、XDG 桌面入口（`packaging/linux/steamfreevault.desktop`）以及非特权 `systemd` 用户级定时器（`packaging/systemd/steamfreevault.service` 和 `packaging/systemd/steamfreevault.timer`）。

## 安全与隐私

敏感凭证绝不以明文保存在配置文件中。Windows 下通过 Windows Credential Manager（`windows-native`）存储 API 密钥（`SFV_STEAM_API_KEY`、`SFV_ITAD_API_KEY`）；Linux 下通过 Secret Service D-Bus（`sync-secret-service`，支持 GNOME Keyring 或 KWallet）存储；无密钥环的无头服务器则通过 `HeadlessEnvVault` 从环境变量读取。

Steam OpenID 2.0 登录在系统默认浏览器中完成，回调至绑定在 `127.0.0.1` 的一次性本地监听端口，并使用 16 字节 CSRF Nonce（`sfv_nonce`）和 Steam `check_authentication` 签名校验（`is_valid:true`）。Tauri 前端没有 Shell 执行权限，`redact_secrets` 会在写入本地日志前脱敏密钥和签名，数据存储在内置 WAL 模式 SQLite（`steamfreevault.db`）中，遥测数据收集为零。

发布流水线使用 Ed25519 私钥（`TAURI_SIGNING_PRIVATE_KEY`）对更新包签名，并附带 CycloneDX SBOM 与 `SHA256SUMS.txt`。详情见 [SECURITY.md](../../SECURITY.md)、[PRIVACY.md](../../PRIVACY.md) 和 [docs/THREAT_MODEL.md](../THREAT_MODEL.md)。

## 安装与源码编译

Windows 安装包、便携版 ZIP、AppImage、`.deb`、`.rpm`、CLI 与 `systemd` 用户级定时器配置说明请参阅 [INSTALLATION-EN.md](../../INSTALLATION-EN.md) 或 [INSTALLATION-DE.md](../../INSTALLATION-DE.md)。

从源码构建需准备 Rust `1.80+`、Node.js LTS、`pnpm`，Debian/Ubuntu 上还需安装 `libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev`、`patchelf` 和 `libsecret-1-dev`：

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

修改后请运行完整的校验命令：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 许可证与致谢

SteamFreeVault 基于 MIT 许可证开源（[LICENSE](../../LICENSE)）。免费游戏线索数据由 [GamerPower](https://www.gamerpower.com) 公开 API 提供并保留有效署名，配合 Steam Storefront JSON 接口及可选的 IsThereAnyDeal 或自定义 RSS/JSON 源运行。完整第三方依赖、Tauri v2 与 Lucide Icons 等声明请参阅 [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) 和 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)。
