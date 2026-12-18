use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "aurora",
    version,
    about = "Project Aurora (SteamFreeVault) headless CLI for multi-store discovery, library intelligence, and Claim Sentinel validation"
)]
pub struct Cli {
    /// Emit machine-readable JSON output
    #[arg(long, global = true)]
    pub json: bool,

    /// Tracing log filter level (error, warn, info, debug, trace)
    #[arg(long, global = true, default_value = "warn")]
    pub log_level: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Discover offers across configured stores (supports --dry-run)
    Discover(DiscoverArgs),
    /// Inspect canonical games and synced library entries
    Library(LibraryArgs),
    /// List Aurora profiles and connected store accounts
    Accounts(AccountsArgs),
    /// Scan configured offer providers and store verified promotions
    Scan(ScanArgs),
    /// List discovered offers
    Offers(OffersArgs),
    /// List wishlisted games from Backlog Studio
    Wishlist(WishlistArgs),
    /// Run Duplicate Intelligence across synced libraries and active offers
    Duplicates(DuplicatesArgs),
    /// Run DLC Guardian 2.0 compatibility checks on DLC offers
    Dlc(DlcArgs),
    /// Analyze stored bundles with Bundle Intelligence
    Bundles,
    /// Inspect detected host hardware, built-in presets, or stored profiles
    Hardware(HardwareArgs),
    /// Inspect Backlog Studio entries or generate `PlayNext` recommendations
    Backlog(BacklogArgs),
    /// Run all 11 Vault Doctor library health checks
    Health,
    /// Show vault summary, authentication capabilities, and scheduler state
    Status,
    /// Show recent claim and discovery history
    History(HistoryArgs),
    /// Inspect and check discovery providers
    Providers(ProvidersArgs),
    /// View or update persisted application configuration
    Config(ConfigArgs),
    /// Run Claim Sentinel preflight and offline dry-run simulation
    Claim(ClaimArgs),
    /// Run background scheduled scans until interrupted
    Daemon(DaemonArgs),
    /// Export offers as JSON or claim history as CSV
    Export(ExportArgs),
    /// Run local storage, integrity, lock, and credential vault diagnostics
    Doctor,
    /// Create an atomic online SQLite backup
    Backup(BackupArgs),
    /// Verify and restore a SQLite backup into the active vault
    Restore(RestoreArgs),
    /// Print build version and capability metadata
    Version,
}

#[derive(Debug, Args)]
pub struct DiscoverArgs {
    /// Restrict discovery to a single provider ID
    #[arg(long)]
    pub provider: Option<String>,
    /// Inspect configured providers and local cache without writing or network mutations
    #[arg(long)]
    pub dry_run: bool,
    /// Dispatch filtered notifications for newly discovered offers
    #[arg(long)]
    pub notify: bool,
}

#[derive(Debug, Args)]
pub struct LibraryArgs {
    /// Optional search query filtering canonical titles
    #[arg(long)]
    pub query: Option<String>,
}

#[derive(Debug, Args)]
pub struct AccountsArgs {
    /// Filter accounts by Aurora profile ID
    #[arg(long)]
    pub profile_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct WishlistArgs {
    /// Aurora profile ID (defaults to primary profile)
    #[arg(long)]
    pub profile_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct DuplicatesArgs {
    /// Restrict duplicate analysis to a specific offer ID
    #[arg(long)]
    pub offer_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct DlcArgs {
    /// Restrict DLC Guardian check to a specific offer ID
    #[arg(long)]
    pub offer_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct HardwareArgs {
    /// Use a built-in hardware preset (for example `dell-latitude-5530`)
    #[arg(long)]
    pub preset: Option<String>,
    /// Persist the inspected hardware profile into local storage
    #[arg(long)]
    pub save: bool,
    /// Preview hardware inspection without modifying local storage
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, Args)]
pub struct BacklogArgs {
    /// Aurora profile ID (defaults to primary profile)
    #[arg(long)]
    pub profile_id: Option<String>,
    /// Generate `PlayNext` recommendations instead of raw backlog list
    #[arg(long)]
    pub playnext: bool,
    /// Session budget (15m, 30m, 1h, 2h, more)
    #[arg(long)]
    pub session: Option<String>,
    /// Target mood (relaxing, challenging, story, multiplayer, creative, action)
    #[arg(long)]
    pub mood: Option<String>,
    /// Deterministic seed for `PlayNext` random picker
    #[arg(long)]
    pub seed: Option<u64>,
    /// Include wishlist/non-owned items clearly labeled as not owned
    #[arg(long)]
    pub include_unowned: bool,
}

#[derive(Debug, Args)]
pub struct ScanArgs {
    /// Restrict scan to a single provider ID
    #[arg(long)]
    pub provider: Option<String>,
    /// Dispatch filtered notifications for newly discovered offers
    #[arg(long)]
    pub notify: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OfferTypeArg {
    FreeToKeep,
    Dlc,
    FreeToPlay,
    Bundle,
    Soundtrack,
    All,
}

#[derive(Debug, Args)]
pub struct OffersArgs {
    #[arg(long = "type", value_enum, default_value = "all")]
    pub offer_type: OfferTypeArg,
    #[arg(long)]
    pub status: Option<String>,
}

#[derive(Debug, Args)]
pub struct HistoryArgs {
    #[arg(long, default_value_t = 50)]
    pub limit: usize,
}

#[derive(Debug, Args)]
pub struct ProvidersArgs {
    #[command(subcommand)]
    pub action: ProvidersAction,
}

#[derive(Debug, Subcommand)]
pub enum ProvidersAction {
    /// List registered providers and configuration status
    List,
    /// Run connectivity checks against configured providers
    Check,
}

#[derive(Debug, Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub action: ConfigAction,
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Display current application settings
    Show,
    /// Update a configuration setting
    Set { key: String, value: String },
    /// Show resolved storage, config, log, and backup directories
    Path,
}

#[derive(Debug, Args)]
pub struct ClaimArgs {
    /// Simulate claims offline via Claim Sentinel + `DryRunClaimProvider`
    #[arg(long)]
    pub dry_run: bool,
    /// Target a specific offer ID
    #[arg(long)]
    pub offer_id: Option<String>,
}

#[derive(Debug, Args)]
pub struct DaemonArgs {
    /// Override scan interval in minutes (15, 30, 60, 120, 240, 360, 720, 1440)
    #[arg(long)]
    pub interval_minutes: Option<u32>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ExportFormat {
    Json,
    Csv,
}

#[derive(Debug, Args)]
pub struct ExportArgs {
    #[arg(long, value_enum)]
    pub format: ExportFormat,
    #[arg(long)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct BackupArgs {
    #[arg(long)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct RestoreArgs {
    pub path: PathBuf,
}
