<#
.SYNOPSIS
Registers or removes an unprivileged per-user Windows Task Scheduler job
that runs `steamfreevault.exe scan --notify` every two hours.

.EXAMPLE
.\register-task.ps1 -Action Register
.\register-task.ps1 -Action Register -ExePath "C:\Tools\SteamFreeVault\steamfreevault.exe"
.\register-task.ps1 -Action Status
.\register-task.ps1 -Action Unregister
#>
[CmdletBinding()]
param(
    [ValidateSet("Register", "Unregister", "Status")]
    [string]$Action = "Register",

    [string]$ExePath = "",

    [string]$TaskName = "SteamFreeVaultScan",

    [ValidateRange(1, 24)]
    [int]$IntervalHours = 2
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Resolve-CliExecutable {
    param([string]$RequestedPath)

    if (-not [string]::IsNullOrWhiteSpace($RequestedPath)) {
        $resolved = Resolve-Path -LiteralPath $RequestedPath -ErrorAction Stop
        return $resolved.Path
    }

    $candidates = @(
        (Join-Path $PSScriptRoot "steamfreevault.exe"),
        (Join-Path $env:LOCALAPPDATA "SteamFreeVault\steamfreevault.exe"),
        (Join-Path $env:LOCALAPPDATA "Programs\SteamFreeVault\steamfreevault.exe"),
        (Join-Path $env:ProgramFiles "SteamFreeVault\steamfreevault.exe")
    )

    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }

    $fromPath = Get-Command "steamfreevault.exe" -ErrorAction SilentlyContinue
    if ($fromPath) {
        return $fromPath.Source
    }

    throw "Could not locate steamfreevault.exe. Pass -ExePath with the full path to steamfreevault.exe."
}

function Get-CurrentUserPrincipalId {
    if (-not [string]::IsNullOrWhiteSpace($env:USERDOMAIN) -and -not [string]::IsNullOrWhiteSpace($env:USERNAME)) {
        return "$($env:USERDOMAIN)\$($env:USERNAME)"
    }
    return $env:USERNAME
}

switch ($Action) {
    "Register" {
        $resolvedExe = Resolve-CliExecutable -RequestedPath $ExePath
        $workingDir = Split-Path -Parent $resolvedExe
        $principalId = Get-CurrentUserPrincipalId

        $taskAction = New-ScheduledTaskAction `
            -Execute $resolvedExe `
            -Argument "scan --notify" `
            -WorkingDirectory $workingDir

        $startTime = (Get-Date).AddMinutes(5)
        $repetition = New-TimeSpan -Hours $IntervalHours
        $trigger = New-ScheduledTaskTrigger -Once -At $startTime -RepetitionInterval $repetition

        $principal = New-ScheduledTaskPrincipal `
            -UserId $principalId `
            -LogonType Interactive `
            -RunLevel Limited

        $settings = New-ScheduledTaskSettingsSet `
            -AllowStartIfOnBatteries `
            -DontStopIfGoingOnBatteries `
            -StartWhenAvailable `
            -ExecutionTimeLimit (New-TimeSpan -Minutes 10) `
            -MultipleInstances IgnoreNew

        Register-ScheduledTask `
            -TaskName $TaskName `
            -Action $taskAction `
            -Trigger $trigger `
            -Principal $principal `
            -Settings $settings `
            -Description "Unprivileged SteamFreeVault background offer scan (runs every $IntervalHours hours)." `
            -Force | Out-Null

        Write-Output "Registered per-user scheduled task '$TaskName' for '$resolvedExe' (every $IntervalHours hours, limited privileges)."
    }
    "Unregister" {
        $existing = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
        if ($null -eq $existing) {
            Write-Output "Scheduled task '$TaskName' is not registered."
            return
        }
        Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
        Write-Output "Removed scheduled task '$TaskName'."
    }
    "Status" {
        $existing = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
        if ($null -eq $existing) {
            Write-Output "Scheduled task '$TaskName': not registered."
            return
        }
        $info = Get-ScheduledTaskInfo -TaskName $TaskName
        [PSCustomObject]@{
            TaskName       = $existing.TaskName
            State          = $existing.State.ToString()
            LastRunTime    = $info.LastRunTime
            LastTaskResult = $info.LastTaskResult
            NextRunTime    = $info.NextRunTime
            Execute        = $existing.Actions[0].Execute
            Arguments      = $existing.Actions[0].Arguments
        } | Format-List
    }
}
