use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "steamfreevault",
    version,
    about = "SteamFreeVault headless CLI for Steam free promotion tracking and assisted claim validation"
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
    /// Scan configured offer providers and store verified Steam promotions
    Scan(ScanArgs),
    /// List discovered Steam offers
    Offers(OffersArgs),
    /// Show vault summary, authentication capabilities, and scheduler state
    Status,
    /// Show recent claim and discovery history
    History(HistoryArgs),
    /// Inspect and check discovery providers
    Providers(ProvidersArgs),
    /// View or update persisted application configuration
    Config(ConfigArgs),
    /// Simulate assisted claims offline via `DryRunClaimProvider`
    Claim(ClaimArgs),
    /// Run background scheduled scans until interrupted
    Daemon(DaemonArgs),
    /// Export offers as JSON or claim history as CSV
    Export(ExportArgs),
    /// Run local storage, lock, and credential vault diagnostics
    Doctor,
    /// Create an atomic online SQLite backup
    Backup(BackupArgs),
    /// Verify and restore a SQLite backup into the active vault
    Restore(RestoreArgs),
    /// Print build version and capability metadata
    Version,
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
    /// Simulate claims without modifying real Steam licenses or stats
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
