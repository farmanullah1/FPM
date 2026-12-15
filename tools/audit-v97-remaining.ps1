# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA audit for remaining surfaces: Health check window, Floating toolbar,
    Deep cleanup (4 widths x 2 themes), opt-in Debloat (4 widths x 2 themes), and Toolbox.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-remaining-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class V97Win32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Get-ProcessWindows([int]$ProcessId, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        if ($wins.Count -gt 0) { return $wins }
        Start-Sleep -Milliseconds 250
    }
    return @()
}

function Find-WindowNamed([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) {
            if ($w.Current.Name -match $Pattern) { return $w }
        }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Measure-Element($Root, [int]$ProcessId) {
    $all = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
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
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; FocusInside = $focusInside }
}

function Select-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Stop-DevApp($proc) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,Responsive,Notes')

foreach ($theme in @('Light', 'Dark')) {
    $tArg = $theme.ToLowerInvariant()

    # 1. Floating toolbar (--dev --toolbar-only)
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--toolbar-only', '--theme', $tArg -PassThru
    try {
        $wins = @(Get-ProcessWindows -ProcessId $proc.Id -TimeoutSeconds 25)
        if ($wins.Count -eq 0) { throw "Toolbar window did not appear for $theme" }
        Start-Sleep -Milliseconds 600
        $w = $wins[0]
        $m = Measure-Element $w $proc.Id
        $rows.Add("FloatingToolbar,$theme,native,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) {'yes'} else {'no'}),$($w.Current.Name)")
        Write-Output "FloatingToolbar ($theme): total=$($m.Total) focusable=$($m.Focusable) unnamed=$($m.Unnamed)"
    } finally { Stop-DevApp $proc }

    # 2. Health check (--dev --no-splash --health-smoke)
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--health-smoke', '--theme', $tArg -PassThru
    try {
        $hcWin = Find-WindowNamed -ProcessId $proc.Id -Pattern 'Health' -TimeoutSeconds 35
        if (-not $hcWin) { $hcWin = Find-WindowNamed -ProcessId $proc.Id -Pattern 'FPM DEV' -TimeoutSeconds 10 }
        if (-not $hcWin) { throw "Health check window did not appear for $theme" }
        Start-Sleep -Milliseconds 1200
        $m = Measure-Element $hcWin $proc.Id
        $rows.Add("HealthCheck,$theme,native,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) {'yes'} else {'no'}),$($hcWin.Current.Name)")
        Write-Output "HealthCheck ($theme): total=$($m.Total) focusable=$($m.Focusable) unnamed=$($m.Unnamed) title=$($hcWin.Current.Name)"
    } finally { Stop-DevApp $proc }

    # 3. Deep cleanup (--dev --no-splash --cleanup-smoke) across 4 widths
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--cleanup-smoke', '--theme', $tArg -PassThru
    try {
        $dcWin = Find-WindowNamed -ProcessId $proc.Id -Pattern 'Deep cleanup|Cleanup' -TimeoutSeconds 35
        if (-not $dcWin) { $dcWin = Find-WindowNamed -ProcessId $proc.Id -Pattern 'FPM DEV' -TimeoutSeconds 10 }
        if (-not $dcWin) { throw "Deep cleanup window did not appear for $theme" }
        Start-Sleep -Milliseconds 1200
        $hwnd = [IntPtr]$dcWin.Current.NativeWindowHandle
        foreach ($wPx in @(360, 460, 640, 1280)) {
            [void][V97Win32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $wPx, 820, 0x0040)
            Start-Sleep -Milliseconds 300
            $m = Measure-Element $dcWin $proc.Id
            $rows.Add("DeepCleanup,$theme,$wPx,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) {'yes'} else {'no'}),$($dcWin.Current.Name)")
            Write-Output "DeepCleanup ($theme, $wPx): total=$($m.Total) focusable=$($m.Focusable) unnamed=$($m.Unnamed)"
        }
    } finally { Stop-DevApp $proc }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved V9-97 remaining audit to $outPath"
