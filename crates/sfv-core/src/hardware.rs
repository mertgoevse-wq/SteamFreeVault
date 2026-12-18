use serde::{Deserialize, Serialize};

use crate::HardwareProfileId;

const HARDWARE_DISCLAIMER: &str = "Comparison is strictly based on declared OS, RAM, dedicated VRAM, CPU core, storage, and graphics API specs. Shared system memory is never treated as dedicated VRAM, and no FPS figures are predicted.";

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystemKind {
    Windows,
    Linux,
    MacOs,
    #[serde(untagged)]
    Other(String),
}

impl OperatingSystemKind {
    #[must_use]
    pub fn from_env_os(os: &str) -> Self {
        match os.trim().to_ascii_lowercase().as_str() {
            "windows" => Self::Windows,
            "linux" => Self::Linux,
            "macos" | "darwin" => Self::MacOs,
            other => Self::Other(other.to_string()),
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::MacOs => "macos",
            Self::Other(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxSupportMode {
    Native,
    CompatibilityLayer,
    Unsupported,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareCompatibilityState {
    RecommendedRequirementsMet,
    MinimumRequirementsMet,
    ProbablyInsufficient,
    UnsupportedPlatform,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub id: HardwareProfileId,
    pub name: String,
    pub is_detected_host: bool,
    pub os: OperatingSystemKind,
    pub arch: String,
    pub cpu_model: String,
    pub cpu_cores: u32,
    pub gpu_model: String,
    /// Dedicated GPU VRAM in MiB (`0` for integrated GPUs; never inflated by shared memory).
    pub dedicated_vram_mb: u32,
    /// Shared system memory available to integrated graphics in MiB.
    pub shared_memory_mb: u32,
    pub ram_mb: u32,
    pub graphics_apis: Vec<String>,
    pub free_storage_gb: u32,
}

impl HardwareProfile {
    /// Built-in reference preset for Dell Latitude 5530
    /// (Intel Core i5-1245U, Intel Iris Xe integrated graphics, 16 GB RAM).
    #[must_use]
    pub fn dell_latitude_5530_preset() -> Self {
        Self {
            id: HardwareProfileId::new("preset-dell-latitude-5530"),
            name: "Dell Latitude 5530 (i5-1245U / Iris Xe / 16 GB)".to_string(),
            is_detected_host: false,
            os: OperatingSystemKind::Windows,
            arch: "x86_64".to_string(),
            cpu_model: "Intel Core i5-1245U".to_string(),
            cpu_cores: 10,
            gpu_model: "Intel Iris Xe Graphics".to_string(),
            dedicated_vram_mb: 0,
            shared_memory_mb: 8192,
            ram_mb: 16_384,
            graphics_apis: vec![
                "DirectX 12".to_string(),
                "Vulkan 1.3".to_string(),
                "OpenGL 4.6".to_string(),
            ],
            free_storage_gb: 256,
        }
    }

    /// Safe local host hardware probe using only `std` and environment inspection (zero `unsafe`).
    /// Unknown hardware dimensions stay `0` / `"Unknown"` rather than being fabricated.
    #[must_use]
    pub fn detect_local_host() -> Self {
        let os = OperatingSystemKind::from_env_os(std::env::consts::OS);
        let arch = std::env::consts::ARCH.to_string();
        let cpu_cores = std::thread::available_parallelism()
            .ok()
            .and_then(|n| u32::try_from(n.get()).ok())
            .unwrap_or(0);
        let host_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "Local Host".to_string());
        let cpu_model = std::env::var("PROCESSOR_IDENTIFIER")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        Self {
            id: HardwareProfileId::new("detected-local-host"),
            name: format!("{host_name} ({}/{arch})", os.as_str()),
            is_detected_host: true,
            os,
            arch,
            cpu_model,
            cpu_cores,
            gpu_model: "Unknown GPU (configure manually for VRAM checks)".to_string(),
            dedicated_vram_mb: 0,
            shared_memory_mb: 0,
            ram_mb: 0,
            graphics_apis: Vec::new(),
            free_storage_gb: 0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementTier {
    pub ram_mb: Option<u32>,
    pub dedicated_vram_mb: Option<u32>,
    pub cpu_cores: Option<u32>,
    pub storage_gb: Option<u32>,
    pub required_graphics_apis: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRequirements {
    pub supported_platforms: Vec<OperatingSystemKind>,
    pub linux_support: LinuxSupportMode,
    pub minimum: Option<RequirementTier>,
    pub recommended: Option<RequirementTier>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareCompatibilityReport {
    pub state: HardwareCompatibilityState,
    pub linux_support: LinuxSupportMode,
    pub reasons: Vec<String>,
    pub missing_specs: Vec<String>,
    pub disclaimer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TierOutcome {
    Met,
    Insufficient,
    Unknown,
}

fn check_tier(
    profile: &HardwareProfile,
    tier: &RequirementTier,
    tier_label: &str,
    reasons: &mut Vec<String>,
    missing_specs: &mut Vec<String>,
) -> TierOutcome {
    let mut has_insufficient = false;
    let mut has_unknown = false;
    let mut checked_any = false;

    if let Some(req_ram) = tier.ram_mb {
        checked_any = true;
        if profile.ram_mb == 0 {
            has_unknown = true;
            missing_specs.push("host_ram_mb".to_string());
        } else if profile.ram_mb < req_ram {
            has_insufficient = true;
            reasons.push(format!(
                "{tier_label} RAM requires {req_ram} MiB, host has {} MiB",
                profile.ram_mb
            ));
        }
    }

    if let Some(req_vram) = tier.dedicated_vram_mb {
        checked_any = true;
        if req_vram > 0 && profile.dedicated_vram_mb < req_vram {
            has_insufficient = true;
            reasons.push(format!(
                "{tier_label} dedicated VRAM requires {req_vram} MiB, host has {} MiB dedicated (shared memory {} MiB is not counted as dedicated VRAM)",
                profile.dedicated_vram_mb, profile.shared_memory_mb
            ));
        }
    }

    if let Some(req_cores) = tier.cpu_cores {
        checked_any = true;
        if profile.cpu_cores == 0 {
            has_unknown = true;
            missing_specs.push("host_cpu_cores".to_string());
        } else if profile.cpu_cores < req_cores {
            has_insufficient = true;
            reasons.push(format!(
                "{tier_label} CPU requires {req_cores} cores, host has {}",
                profile.cpu_cores
            ));
        }
    }

    if let Some(req_storage) = tier.storage_gb {
        checked_any = true;
        if profile.free_storage_gb == 0 {
            has_unknown = true;
            missing_specs.push("host_free_storage_gb".to_string());
        } else if profile.free_storage_gb < req_storage {
            has_insufficient = true;
            reasons.push(format!(
                "{tier_label} storage requires {req_storage} GB, host has {} GB free",
                profile.free_storage_gb
            ));
        }
    }

    if !tier.required_graphics_apis.is_empty() {
        checked_any = true;
        if profile.graphics_apis.is_empty() {
            has_unknown = true;
            missing_specs.push("host_graphics_apis".to_string());
        } else {
            let api_match = tier.required_graphics_apis.iter().any(|req_api| {
                let req_norm = req_api.trim().to_ascii_lowercase();
                profile
                    .graphics_apis
                    .iter()
                    .any(|have| have.trim().to_ascii_lowercase() == req_norm)
            });
            if !api_match {
                has_insufficient = true;
                reasons.push(format!(
                    "{tier_label} graphics API ({}) not listed on host profile",
                    tier.required_graphics_apis.join(", ")
                ));
            }
        }
    }

    if !checked_any {
        return TierOutcome::Unknown;
    }
    if has_insufficient {
        TierOutcome::Insufficient
    } else if has_unknown {
        TierOutcome::Unknown
    } else {
        TierOutcome::Met
    }
}

fn check_platform(
    profile: &HardwareProfile,
    reqs: &GameRequirements,
    reasons: &mut Vec<String>,
) -> Option<HardwareCompatibilityState> {
    if profile.os == OperatingSystemKind::Linux {
        match reqs.linux_support {
            LinuxSupportMode::Native => {
                reasons.push("Native Linux support declared.".to_string());
                return None;
            }
            LinuxSupportMode::CompatibilityLayer => {
                reasons.push("Linux supported via compatibility layer (Proton/Wine).".to_string());
                return None;
            }
            LinuxSupportMode::Unsupported => {
                reasons.push("Linux is marked unsupported for this title.".to_string());
                return Some(HardwareCompatibilityState::UnsupportedPlatform);
            }
            LinuxSupportMode::Unknown => {
                if !reqs.supported_platforms.is_empty()
                    && !reqs
                        .supported_platforms
                        .contains(&OperatingSystemKind::Linux)
                {
                    reasons.push(
                        "Linux support is unknown and not listed among supported platforms."
                            .to_string(),
                    );
                    return Some(HardwareCompatibilityState::Unknown);
                }
            }
        }
    } else if !reqs.supported_platforms.is_empty()
        && !reqs.supported_platforms.contains(&profile.os)
    {
        reasons.push(format!(
            "Host platform '{}' is not listed in supported platforms.",
            profile.os.as_str()
        ));
        return Some(HardwareCompatibilityState::UnsupportedPlatform);
    }
    None
}

/// Evaluates whether a game's declared requirements fit a hardware profile.
/// Never equates shared memory with dedicated VRAM and never fabricates FPS.
#[must_use]
pub fn evaluate_hardware_compatibility(
    profile: &HardwareProfile,
    reqs: &GameRequirements,
) -> HardwareCompatibilityReport {
    let mut reasons = Vec::new();
    let mut missing_specs = Vec::new();

    if let Some(platform_state) = check_platform(profile, reqs, &mut reasons) {
        return HardwareCompatibilityReport {
            state: platform_state,
            linux_support: reqs.linux_support,
            reasons,
            missing_specs,
            disclaimer: HARDWARE_DISCLAIMER.to_string(),
        };
    }

    if reqs.minimum.is_none() && reqs.recommended.is_none() {
        missing_specs.push("game_requirements".to_string());
        reasons.push("No minimum or recommended requirements declared.".to_string());
        return HardwareCompatibilityReport {
            state: HardwareCompatibilityState::Unknown,
            linux_support: reqs.linux_support,
            reasons,
            missing_specs,
            disclaimer: HARDWARE_DISCLAIMER.to_string(),
        };
    }

    let min_outcome = reqs.minimum.as_ref().map_or(TierOutcome::Unknown, |tier| {
        check_tier(profile, tier, "Minimum", &mut reasons, &mut missing_specs)
    });

    if min_outcome == TierOutcome::Insufficient {
        return HardwareCompatibilityReport {
            state: HardwareCompatibilityState::ProbablyInsufficient,
            linux_support: reqs.linux_support,
            reasons,
            missing_specs,
            disclaimer: HARDWARE_DISCLAIMER.to_string(),
        };
    }

    let rec_outcome = reqs
        .recommended
        .as_ref()
        .map_or(TierOutcome::Unknown, |tier| {
            check_tier(
                profile,
                tier,
                "Recommended",
                &mut reasons,
                &mut missing_specs,
            )
        });

    let state = match (min_outcome, rec_outcome) {
        (TierOutcome::Met | TierOutcome::Unknown, TierOutcome::Met) => {
            reasons.push("Meets all declared recommended requirements.".to_string());
            HardwareCompatibilityState::RecommendedRequirementsMet
        }
        (TierOutcome::Met, TierOutcome::Insufficient | TierOutcome::Unknown) => {
            reasons.push("Meets minimum requirements.".to_string());
            HardwareCompatibilityState::MinimumRequirementsMet
        }
        (TierOutcome::Unknown, TierOutcome::Insufficient) => {
            HardwareCompatibilityState::ProbablyInsufficient
        }
        _ => HardwareCompatibilityState::Unknown,
    };

    HardwareCompatibilityReport {
        state,
        linux_support: reqs.linux_support,
        reasons,
        missing_specs,
        disclaimer: HARDWARE_DISCLAIMER.to_string(),
    }
}
