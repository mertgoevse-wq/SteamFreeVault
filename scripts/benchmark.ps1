<#
.SYNOPSIS
Measures real performance metrics on compiled SteamFreeVault Windows release binaries.

.DESCRIPTION
Runs real compiled release binaries inside an isolated temporary SFV_DATA_DIR and writes
dist/reports/benchmark-results.json and dist/reports/benchmark-results.md:
  1. steamfreevault.exe cold startup latency across N runs (default 10).
  2. steamfreevault.exe daemon idle CPU % and Working Set RAM MB over 15 seconds.
  3. steamfreevault-desktop.exe window-ready startup ms and idle Working Set RAM MB (main + WebView2 children).
#>
[CmdletBinding()]
param(
    [string]$CliBinary = "",
    [string]$DesktopBinary = "",
    [ValidateRange(3, 50)]
    [int]$Runs = 10,
    [ValidateRange(5, 60)]
    [int]$DaemonSampleSeconds = 15,
    [ValidateRange(3, 30)]
    [int]$DesktopSampleSeconds = 10,
    [string]$OutDir = "dist/reports",
    [switch]$AllowMissingDesktop
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Split-Path -Parent $PSScriptRoot)).Path

function Resolve-BinaryPath {
    param(
        [string]$Override,
        [string[]]$Candidates
    )
    if (-not [string]::IsNullOrWhiteSpace($Override)) {
        return (Resolve-Path -LiteralPath $Override -ErrorAction Stop).Path
    }
    foreach ($candidate in $Candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
    return $null
}

function Get-Percentile {
    param(
        [double[]]$SortedValues,
        [double]$Percentile
    )
    if ($SortedValues.Count -eq 0) {
        return 0.0
    }
    $index = [Math]::Ceiling(($Percentile / 100.0) * $SortedValues.Count) - 1
    $clamped = [Math]::Max(0, [Math]::Min($SortedValues.Count - 1, [int]$index))
    return [Math]::Round($SortedValues[$clamped], 2)
}

function Get-ChildProcessIds {
    param([int]$ParentPid)
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
    $queue = New-Object System.Collections.Generic.Queue[int]
    $visited = New-Object System.Collections.Generic.HashSet[int]
    $queue.Enqueue($ParentPid)
    [void]$visited.Add($ParentPid)

    while ($queue.Count -gt 0) {
        $current = $queue.Dequeue()
        foreach ($proc in $all) {
            if ($proc.ParentProcessId -eq $current -and $visited.Add([int]$proc.ProcessId)) {
                $queue.Enqueue([int]$proc.ProcessId)
            }
        }
    }
    return @($visited)
}

function Get-WebView2Version {
    $regPaths = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    )
    foreach ($path in $regPaths) {
        if (Test-Path -LiteralPath $path) {
            $props = Get-ItemProperty -LiteralPath $path -ErrorAction SilentlyContinue
            if ($props -and $props.pv) {
                return [string]$props.pv
            }
        }
    }
    return "unavailable"
}

$cliPath = Resolve-BinaryPath -Override $CliBinary -Candidates @(
    (Join-Path $RepoRoot "target\release\steamfreevault.exe"),
    (Join-Path $RepoRoot "target\x86_64-pc-windows-msvc\release\steamfreevault.exe")
)
if (-not $cliPath) {
    throw "Release CLI binary not found. Run 'cargo build --release --bin steamfreevault' first."
}

$desktopPath = Resolve-BinaryPath -Override $DesktopBinary -Candidates @(
    (Join-Path $RepoRoot "apps\desktop\src-tauri\target\release\steamfreevault-desktop.exe"),
    (Join-Path $RepoRoot "apps\desktop\src-tauri\target\x86_64-pc-windows-msvc\release\steamfreevault-desktop.exe"),
    (Join-Path $RepoRoot "target\release\steamfreevault-desktop.exe")
)
if (-not $desktopPath -and -not $AllowMissingDesktop) {
    throw "Release desktop binary not found. Build apps/desktop with 'pnpm --dir apps/desktop tauri build' or pass -AllowMissingDesktop."
}

$resolvedOutDir = if ([System.IO.Path]::IsPathRooted($OutDir)) {
    $OutDir
} else {
    Join-Path $RepoRoot $OutDir
}
New-Item -ItemType Directory -Path $resolvedOutDir -Force | Out-Null

$benchDataDir = Join-Path ([System.IO.Path]::GetTempPath()) ("sfv-bench-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $benchDataDir -Force | Out-Null

$prevDataDir = $env:SFV_DATA_DIR
$env:SFV_DATA_DIR = $benchDataDir

try {
    $osInfo = Get-CimInstance Win32_OperatingSystem
    $cpuInfo = Get-CimInstance Win32_Processor | Select-Object -First 1
    $logicalCores = [Environment]::ProcessorCount
    $totalRamGb = [Math]::Round($osInfo.TotalVisibleMemorySize / 1MB, 2)

    # 1. CLI cold startup latency across N runs
    $cliStartupRuns = New-Object System.Collections.Generic.List[double]
    for ($i = 1; $i -le $Runs; $i++) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $proc = Start-Process -FilePath $cliPath -ArgumentList "version --json" -NoNewWindow -PassThru -Wait
        $sw.Stop()
        if ($proc.ExitCode -ne 0) {
            throw "CLI benchmark run $i failed with exit code $($proc.ExitCode)"
        }
        $cliStartupRuns.Add([Math]::Round($sw.Elapsed.TotalMilliseconds, 2))
    }

    $sortedCli = @($cliStartupRuns | Sort-Object)
    $cliMean = [Math]::Round(($sortedCli | Measure-Object -Average).Average, 2)
    $cliMedian = Get-Percentile -SortedValues $sortedCli -Percentile 50
    $cliP95 = Get-Percentile -SortedValues $sortedCli -Percentile 95

    # 2. CLI daemon idle CPU % and Working Set RAM MB over $DaemonSampleSeconds
    $daemonProc = Start-Process -FilePath $cliPath -ArgumentList "daemon --interval-minutes 120" -NoNewWindow -PassThru
    $daemonResult = $null
    try {
        Start-Sleep -Seconds 2
        if ($daemonProc.HasExited) {
            throw "Daemon exited prematurely with code $($daemonProc.ExitCode)"
        }
        $daemonProc.Refresh()
        $cpuStart = $daemonProc.TotalProcessorTime.TotalMilliseconds
        $wsSamples = New-Object System.Collections.Generic.List[double]
        $swDaemon = [System.Diagnostics.Stopwatch]::StartNew()

        for ($s = 0; $s -lt $DaemonSampleSeconds; $s++) {
            Start-Sleep -Seconds 1
            $daemonProc.Refresh()
            if ($daemonProc.HasExited) {
                throw "Daemon exited during sampling with code $($daemonProc.ExitCode)"
            }
            $wsSamples.Add([Math]::Round($daemonProc.WorkingSet64 / 1MB, 2))
        }

        $swDaemon.Stop()
        $daemonProc.Refresh()
        $cpuEnd = $daemonProc.TotalProcessorTime.TotalMilliseconds
        $deltaCpuMs = [Math]::Max(0.0, $cpuEnd - $cpuStart)
        $elapsedMs = $swDaemon.Elapsed.TotalMilliseconds
        $cpuTotalPct = [Math]::Round(($deltaCpuMs / ($elapsedMs * $logicalCores)) * 100.0, 3)
        $cpuSingleCorePct = [Math]::Round(($deltaCpuMs / $elapsedMs) * 100.0, 3)

        $daemonResult = [ordered]@{
            sample_seconds        = $DaemonSampleSeconds
            idle_cpu_percent_total = $cpuTotalPct
            idle_cpu_percent_core  = $cpuSingleCorePct
            working_set_avg_mb    = [Math]::Round(($wsSamples | Measure-Object -Average).Average, 2)
            working_set_peak_mb   = [Math]::Round(($wsSamples | Measure-Object -Maximum).Maximum, 2)
            working_set_final_mb  = $wsSamples[$wsSamples.Count - 1]
        }
    }
    finally {
        if (-not $daemonProc.HasExited) {
            Stop-Process -Id $daemonProc.Id -Force -ErrorAction SilentlyContinue
            $daemonProc.WaitForExit(3000) | Out-Null
        }
    }

    # 3. Desktop app window startup ms and idle RAM MB
    $desktopResult = [ordered]@{
        measured = $false
        reason   = "Desktop binary not present (-AllowMissingDesktop used)."
    }

    if ($desktopPath) {
        $swDesktop = [System.Diagnostics.Stopwatch]::StartNew()
        $desktopProc = Start-Process -FilePath $desktopPath -PassThru
        try {
            $windowReadyMs = $null
            while ($swDesktop.Elapsed.TotalSeconds -lt 20) {
                $desktopProc.Refresh()
                if ($desktopProc.HasExited) {
                    throw "Desktop process exited during startup with code $($desktopProc.ExitCode)"
                }
                if ($desktopProc.MainWindowHandle -ne [IntPtr]::Zero) {
                    $swDesktop.Stop()
                    $windowReadyMs = [Math]::Round($swDesktop.Elapsed.TotalMilliseconds, 2)
                    break
                }
                Start-Sleep -Milliseconds 50
            }
            if ($null -eq $windowReadyMs) {
                throw "Desktop main window did not appear within 20 seconds."
            }

            Start-Sleep -Seconds $DesktopSampleSeconds
            $treePids = Get-ChildProcessIds -ParentPid $desktopProc.Id
            $treeProcs = @(Get-Process -Id $treePids -ErrorAction SilentlyContinue)
            $mainWsMb = [Math]::Round((($treeProcs | Where-Object { $_.Id -eq $desktopProc.Id } | Measure-Object WorkingSet64 -Sum).Sum) / 1MB, 2)
            $totalTreeWsMb = [Math]::Round((($treeProcs | Measure-Object WorkingSet64 -Sum).Sum) / 1MB, 2)
            $webview2ChildCount = @($treeProcs | Where-Object { $_.Id -ne $desktopProc.Id -and $_.ProcessName -match "webview2|msedge" }).Count

            $desktopResult = [ordered]@{
                measured                 = $true
                binary_size_mb           = [Math]::Round((Get-Item -LiteralPath $desktopPath).Length / 1MB, 2)
                startup_window_ready_ms  = $windowReadyMs
                idle_sample_seconds      = $DesktopSampleSeconds
                idle_main_process_ram_mb = $mainWsMb
                idle_total_with_webview2_mb = $totalTreeWsMb
                webview2_child_processes = $webview2ChildCount
            }
        }
        finally {
            $treeToStop = Get-ChildProcessIds -ParentPid $desktopProc.Id
            if (-not $desktopProc.HasExited) {
                [void]$desktopProc.CloseMainWindow()
                Start-Sleep -Milliseconds 500
            }
            foreach ($procId in $treeToStop) {
                $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
                if ($p -and -not $p.HasExited) {
                    Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue
                }
            }
        }
    }

    $report = [ordered]@{
        schema_version  = "1.0"
        measured_at_utc = (Get-Date).ToUniversalTime().ToString("o")
        host            = [ordered]@{
            os               = $osInfo.Caption.Trim()
            os_version       = $osInfo.Version
            cpu              = $cpuInfo.Name.Trim()
            logical_cores    = $logicalCores
            total_ram_gb     = $totalRamGb
            webview2_version = Get-WebView2Version
        }
        cli             = [ordered]@{
            binary_path     = $cliPath
            binary_size_mb  = [Math]::Round((Get-Item -LiteralPath $cliPath).Length / 1MB, 2)
            runs            = $Runs
            cold_startup_ms = [ordered]@{
                min     = $sortedCli[0]
                median  = $cliMedian
                mean    = $cliMean
                p95     = $cliP95
                max     = $sortedCli[$sortedCli.Count - 1]
                samples = @($cliStartupRuns)
            }
            daemon_idle     = $daemonResult
        }
        desktop         = $desktopResult
    }

    $jsonPath = Join-Path $resolvedOutDir "benchmark-results.json"
    $mdPath = Join-Path $resolvedOutDir "benchmark-results.md"

    $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $jsonPath -Encoding UTF8

    $desktopRow = if ($desktopResult.measured) {
        "| Desktop startup (`steamfreevault-desktop.exe`) | $($desktopResult.startup_window_ready_ms) ms |`n| Desktop idle RAM (app / app + WebView2) | $($desktopResult.idle_main_process_ram_mb) MB / $($desktopResult.idle_total_with_webview2_mb) MB |"
    } else {
        "| Desktop benchmark | Not measured ($($desktopResult.reason)) |"
    }

    $md = @"
# SteamFreeVault benchmark results

Measured at: $($report.measured_at_utc)
Host: $($report.host.os) ($($report.host.os_version)), $($report.host.cpu) ($($report.host.logical_cores) logical cores, $($report.host.total_ram_gb) GB RAM)
WebView2 runtime: $($report.host.webview2_version)

| Metric | Measured value |
|---|---|
| CLI binary size (`steamfreevault.exe`) | $($report.cli.binary_size_mb) MB |
| CLI cold startup ($Runs runs, median / p95) | $cliMedian ms / $cliP95 ms |
| CLI cold startup (min / mean / max) | $($sortedCli[0]) ms / $cliMean ms / $($sortedCli[$sortedCli.Count - 1]) ms |
| Daemon idle CPU ($DaemonSampleSeconds s, total / single core) | $($daemonResult.idle_cpu_percent_total)% / $($daemonResult.idle_cpu_percent_core)% |
| Daemon idle Working Set RAM (avg / peak) | $($daemonResult.working_set_avg_mb) MB / $($daemonResult.working_set_peak_mb) MB |
$desktopRow
"@
    Set-Content -LiteralPath $mdPath -Encoding UTF8 -Value $md

    Write-Output "Benchmark results written to:"
    Write-Output "  JSON: $jsonPath"
    Write-Output "  Markdown: $mdPath"
}
finally {
    if ($null -eq $prevDataDir) {
        Remove-Item Env:SFV_DATA_DIR -ErrorAction SilentlyContinue
    } else {
        $env:SFV_DATA_DIR = $prevDataDir
    }
    if (Test-Path -LiteralPath $benchDataDir) {
        Remove-Item -LiteralPath $benchDataDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
