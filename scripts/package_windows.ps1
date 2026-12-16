<#
.SYNOPSIS
Builds (unless -SkipBuild is passed) and packages SteamFreeVault Windows x64 artifacts into dist/windows/.

.DESCRIPTION
Produces:
  - dist/windows/SteamFreeVault-<version>-Windows-x64-Setup.exe (NSIS)
  - dist/windows/SteamFreeVault-<version>-Windows-x64.msi (WiX)
  - dist/windows/SteamFreeVault-Windows-x64-Portable.zip
  - dist/windows/SteamFreeVault-CLI-Windows-x64.zip
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [string]$OutputDir = "dist/windows",
    [string]$TargetTriple = "x86_64-pc-windows-msvc",
    [switch]$SkipBuild,
    [switch]$RequireDesktopBundles
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Split-Path -Parent $PSScriptRoot)).Path

function Get-WorkspaceVersion {
    param([string]$CargoTomlPath)
    $content = Get-Content -LiteralPath $CargoTomlPath -Raw
    if ($content -match '(?ms)\[workspace\.package\].*?^\s*version\s*=\s*"([^"]+)"') {
        return $Matches[1]
    }
    throw "Could not determine workspace version from $CargoTomlPath"
}

function Find-FirstExistingPath {
    param([string[]]$Candidates)
    foreach ($candidate in $Candidates) {
        if (-not [string]::IsNullOrWhiteSpace($candidate) -and (Test-Path -LiteralPath $candidate)) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
    return $null
}

function Copy-FileWithOptionalSig {
    param(
        [string]$SourcePath,
        [string]$DestinationPath
    )
    Copy-Item -LiteralPath $SourcePath -Destination $DestinationPath -Force
    $sigSource = "$SourcePath.sig"
    if (Test-Path -LiteralPath $sigSource -PathType Leaf) {
        Copy-Item -LiteralPath $sigSource -Destination "$DestinationPath.sig" -Force
        Write-Output "Copied signature: $DestinationPath.sig"
    }
}

if ([string]::IsNullOrWhiteSpace($Version)) {
    $Version = Get-WorkspaceVersion -CargoTomlPath (Join-Path $RepoRoot "Cargo.toml")
}
$Version = $Version.TrimStart("v")

$ResolvedOutputDir = if ([System.IO.Path]::IsPathRooted($OutputDir)) {
    $OutputDir
} else {
    Join-Path $RepoRoot $OutputDir
}
New-Item -ItemType Directory -Path $ResolvedOutputDir -Force | Out-Null

if (-not $SkipBuild) {
    Push-Location $RepoRoot
    try {
        Write-Output "Building release CLI binary (steamfreevault.exe)..."
        & cargo build --release --bin steamfreevault
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release --bin steamfreevault failed with exit code $LASTEXITCODE"
        }

        Write-Output "Building Tauri desktop application and Windows installers..."
        & pnpm --dir apps/desktop tauri build
        if ($LASTEXITCODE -ne 0) {
            throw "pnpm --dir apps/desktop tauri build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}

$targetRootCandidates = @()
if (-not [string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
    $targetRootCandidates += $env:CARGO_TARGET_DIR
}
$desktopTarget = Join-Path $RepoRoot "apps\desktop\src-tauri\target"
$workspaceTarget = Join-Path $RepoRoot "target"
$targetRootCandidates += @($desktopTarget, $workspaceTarget)

$cliExeCandidates = @()
$desktopExeCandidates = @()
$bundleDirCandidates = @()

foreach ($root in $targetRootCandidates) {
    $cliExeCandidates += @(
        (Join-Path $root "$TargetTriple\release\steamfreevault.exe"),
        (Join-Path $root "release\steamfreevault.exe")
    )
    $desktopExeCandidates += @(
        (Join-Path $root "$TargetTriple\release\steamfreevault-desktop.exe"),
        (Join-Path $root "release\steamfreevault-desktop.exe")
    )
    $bundleDirCandidates += @(
        (Join-Path $root "$TargetTriple\release\bundle"),
        (Join-Path $root "release\bundle")
    )
}

$cliExe = Find-FirstExistingPath -Candidates $cliExeCandidates
if (-not $cliExe) {
    throw "steamfreevault.exe not found in release target directories."
}

$desktopExe = Find-FirstExistingPath -Candidates $desktopExeCandidates
if (-not $desktopExe) {
    throw "steamfreevault-desktop.exe not found in release target directories."
}

# Copy NSIS (.exe) and WiX (.msi) installers from bundle output
$nsisCopied = $false
$msiCopied = $false
foreach ($bundleDir in $bundleDirCandidates) {
    if (-not (Test-Path -LiteralPath $bundleDir -PathType Container)) {
        continue
    }

    $nsisDir = Join-Path $bundleDir "nsis"
    if (-not $nsisCopied -and (Test-Path -LiteralPath $nsisDir -PathType Container)) {
        $nsisFile = Get-ChildItem -LiteralPath $nsisDir -Filter "*.exe" -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1
        if ($nsisFile) {
            $destNsis = Join-Path $ResolvedOutputDir "SteamFreeVault-$Version-Windows-x64-Setup.exe"
            Copy-FileWithOptionalSig -SourcePath $nsisFile.FullName -DestinationPath $destNsis
            $nsisCopied = $true
            Write-Output "Packaged NSIS installer: $destNsis"
        }
        $nsisZip = Get-ChildItem -LiteralPath $nsisDir -Filter "*.nsis.zip" -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1
        if ($nsisZip) {
            $destUpdater = Join-Path $ResolvedOutputDir "SteamFreeVault-$Version-Windows-x64.nsis.zip"
            Copy-FileWithOptionalSig -SourcePath $nsisZip.FullName -DestinationPath $destUpdater
            Write-Output "Packaged updater archive: $destUpdater"
        }
    }

    $msiDir = Join-Path $bundleDir "msi"
    if (-not $msiCopied -and (Test-Path -LiteralPath $msiDir -PathType Container)) {
        $msiFile = Get-ChildItem -LiteralPath $msiDir -Filter "*.msi" -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1
        if ($msiFile) {
            $destMsi = Join-Path $ResolvedOutputDir "SteamFreeVault-$Version-Windows-x64.msi"
            Copy-FileWithOptionalSig -SourcePath $msiFile.FullName -DestinationPath $destMsi
            $msiCopied = $true
            Write-Output "Packaged WiX MSI installer: $destMsi"
        }
    }
}

if ($RequireDesktopBundles -and (-not $nsisCopied -or -not $msiCopied)) {
    throw "Required desktop installers missing (NSIS copied=$nsisCopied, MSI copied=$msiCopied)."
}

$stagingRoot = Join-Path $ResolvedOutputDir "_staging"
if (Test-Path -LiteralPath $stagingRoot) {
    Remove-Item -LiteralPath $stagingRoot -Recurse -Force
}

$portableStage = Join-Path $stagingRoot "portable"
$cliStage = Join-Path $stagingRoot "cli"
New-Item -ItemType Directory -Path $portableStage, $cliStage -Force | Out-Null

try {
    # Portable bundle
    Copy-Item -LiteralPath $desktopExe -Destination (Join-Path $portableStage "steamfreevault-desktop.exe") -Force
    Copy-Item -LiteralPath $cliExe -Destination (Join-Path $portableStage "steamfreevault.exe") -Force
    Set-Content -LiteralPath (Join-Path $portableStage "portable.marker") -Value "SteamFreeVault portable mode marker. Local data is stored under ./data." -Encoding ASCII
    Copy-Item -LiteralPath (Join-Path $RepoRoot "packaging\windows\README-PORTABLE.txt") -Destination (Join-Path $portableStage "README-PORTABLE.txt") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "packaging\windows\register-task.ps1") -Destination (Join-Path $portableStage "register-task.ps1") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "LICENSE") -Destination (Join-Path $portableStage "LICENSE") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "docs\THIRD_PARTY_NOTICES.md") -Destination (Join-Path $portableStage "THIRD_PARTY_NOTICES.md") -Force

    $portableZip = Join-Path $ResolvedOutputDir "SteamFreeVault-Windows-x64-Portable.zip"
    if (Test-Path -LiteralPath $portableZip) {
        Remove-Item -LiteralPath $portableZip -Force
    }
    Compress-Archive -Path (Join-Path $portableStage "*") -DestinationPath $portableZip -CompressionLevel Optimal -Force
    Write-Output "Packaged portable archive: $portableZip"

    # CLI bundle
    Copy-Item -LiteralPath $cliExe -Destination (Join-Path $cliStage "steamfreevault.exe") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "packaging\windows\register-task.ps1") -Destination (Join-Path $cliStage "register-task.ps1") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "LICENSE") -Destination (Join-Path $cliStage "LICENSE") -Force
    Copy-Item -LiteralPath (Join-Path $RepoRoot "docs\THIRD_PARTY_NOTICES.md") -Destination (Join-Path $cliStage "THIRD_PARTY_NOTICES.md") -Force

    $cliZip = Join-Path $ResolvedOutputDir "SteamFreeVault-CLI-Windows-x64.zip"
    if (Test-Path -LiteralPath $cliZip) {
        Remove-Item -LiteralPath $cliZip -Force
    }
    Compress-Archive -Path (Join-Path $cliStage "*") -DestinationPath $cliZip -CompressionLevel Optimal -Force
    Write-Output "Packaged CLI archive: $cliZip"
}
finally {
    if (Test-Path -LiteralPath $stagingRoot) {
        Remove-Item -LiteralPath $stagingRoot -Recurse -Force
    }
}

Write-Output "Windows packaging artifacts in ${ResolvedOutputDir}:"
Get-ChildItem -LiteralPath $ResolvedOutputDir -File | Sort-Object Name | ForEach-Object {
    $hash = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    [PSCustomObject]@{
        File = $_.Name
        SizeMB = [Math]::Round($_.Length / 1MB, 2)
        Sha256 = $hash
    }
} | Format-Table -AutoSize
