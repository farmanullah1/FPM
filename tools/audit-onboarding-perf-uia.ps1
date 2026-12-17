# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Perf trace (open latency ms, working set MB, handles, unnamed
    focusables, responsiveness) for the first-run Onboarding window in Light and Dark.
    Uses a temporary first-run profile; the dev settings file is backed up and restored.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-onboarding-perf-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class OnboardingPerfWin32 {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public static List<IntPtr> Handles(uint pid) {
        var list = new List<IntPtr>();
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h)) { list.Add(h); }
            return true;
        }, IntPtr.Zero);
        return list;
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts\settings-dev-backup-onboarding-perf.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($h in [OnboardingPerfWin32]::Handles([uint32]$ProcessId)) {
            try {
                $w = [System.Windows.Automation.AutomationElement]::FromHandle($h)
                if ($w -and $w.Current.Name -eq $Title) { return $w }
            } catch { }
        }
        Start-Sleep -Milliseconds 100
    }
    return $null
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Get-WindowMetrics($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) { $unnamed++ }
            }
        } catch { }
    }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,OpenMs,WorkingSetMB,Handles,TotalElements,Focusable,UnnamedFocusable,Responsive,Result,Note')

function Record-Row([string]$surface, [string]$theme, [long]$ms, [int]$procId, $metrics, [bool]$ok) {
    $pInfo = Get-Process -Id $procId
    $wsMb = [math]::Round($pInfo.WorkingSet64 / 1MB, 2)
    $handles = $pInfo.HandleCount
    $resp = (-not $pInfo.HasExited)
    $res = if ($ok -and $resp -and $metrics.Unnamed -eq 0) { 'PASS' } else { 'FAIL' }
    $line = "$surface,$theme,$ms,$wsMb,$handles,$($metrics.Total),$($metrics.Focusable),$($metrics.Unnamed),$resp,$res,"
    $rows.Add($line)
    Write-Output $line
}

try {
    if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (Test-Path $backupPath) {
                $json = Get-Content $backupPath -Raw | ConvertFrom-Json
                $json.OnboardingCompleted = $false
                $json | ConvertTo-Json -Depth 8 | Set-Content $settingsPath -Encoding UTF8
            } elseif (Test-Path $settingsPath) {
                Remove-Item $settingsPath -Force
            }

            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $welcome = Find-Window -ProcessId $proc.Id -Title 'First-run onboarding' -TimeoutSeconds 45
            $sw.Stop()
            if (-not $welcome) { throw "Onboarding window did not appear ($theme)" }
            Start-Sleep -Milliseconds 400
            [void][OnboardingPerfWin32]::SetForegroundWindow([IntPtr]$welcome.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 250

            $m = Get-WindowMetrics $welcome
            $skip = Find-ByName $welcome 'Skip onboarding'
            $skipOk = $false
            if ($skip) {
                $ip = $null
                if ($skip.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
                    $ip.Invoke()
                    $skipOk = $true
                }
            }
            Record-Row 'Onboarding' $theme $sw.ElapsedMilliseconds $proc.Id $m $skipOk
            Start-Sleep -Milliseconds 700
            $closed = if (Find-Window -ProcessId $proc.Id -Title 'First-run onboarding' -TimeoutSeconds 1) { 'no' } else { 'yes' }
            $main = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 10
            $rows[$rows.Count - 1] = $rows[$rows.Count - 1] + "skipClicked=$skipOk;closed=$closed;mainShown=$([bool]$main)"
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) { Copy-Item $backupPath $settingsPath -Force }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved onboarding perf audit to $outPath"
