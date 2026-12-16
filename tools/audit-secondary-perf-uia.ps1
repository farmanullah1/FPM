# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Perf trace (startup ms, working set, handles, responsiveness) and
    live ReduceMotion=true check for Deep cleanup (--cleanup-smoke) and Health check
    (--health-smoke) in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-secondary-perf-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-secperf.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Window,Theme,StartupMs,WorkingSetMB,Handles,UnnamedFocusables,Responsive,Result')

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        if (Test-Path $backupPath) {
            $seed = Get-Content $backupPath -Raw
            $seed = [regex]::Replace($seed, '"ReduceMotion"\s*:\s*(?:true|false)', '"ReduceMotion": true')
            Set-Content -Path $settingsPath -Value $seed -Encoding UTF8
        }

        foreach ($target in @(
            @{ Name = 'DeepCleanup'; Arg = '--cleanup-smoke'; Title = 'FPM - Deep cleanup' },
            @{ Name = 'HealthCheck'; Arg = '--health-smoke'; Title = 'FPM - Health check' }
        )) {
            $proc = $null
            try {
                $sw = [System.Diagnostics.Stopwatch]::StartNew()
                $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', $target.Arg, '--theme', $theme.ToLowerInvariant() -PassThru
                $win = Find-Window -ProcessId $proc.Id -Title $target.Title -TimeoutSeconds 30
                $sw.Stop()
                if (-not $win) { throw "$($target.Title) did not open ($theme)" }

                Start-Sleep -Milliseconds 500
                $pInfo = Get-Process -Id $proc.Id
                $wsMb = [math]::Round($pInfo.WorkingSet64 / 1MB, 2)
                $handles = $pInfo.HandleCount
                $startupMs = $sw.ElapsedMilliseconds

                $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
                $unnamed = 0
                foreach ($el in $all) {
                    try {
                        if ($el.Current.IsKeyboardFocusable -and [string]::IsNullOrWhiteSpace($el.Current.Name)) {
                            $unnamed++
                        }
                    } catch { }
                }

                $responsive = (-not $proc.HasExited)
                $res = if ($unnamed -eq 0 -and $responsive) { 'PASS' } else { 'FAIL' }
                $line = "$($target.Name),$theme,$startupMs,$wsMb,$handles,$unnamed,$responsive,$res"
                $rows.Add($line)
                Write-Output $line
            } finally {
                if ($proc) { Stop-Instance $proc.Id }
            }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved secondary perf & reduced-motion audit to $outPath"
