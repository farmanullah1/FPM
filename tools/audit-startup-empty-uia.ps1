# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Startup page empty New filter after setting a fresh
    baseline, in Light and Dark. Backs up and restores the dev settings file.
    No startup item is toggled.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-startup-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class StartupEmptyWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-startup-empty.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
    }
    return $false
}

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    while ((Get-Date) -lt $deadline) {
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            try {
                if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
            } catch { }
        }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Theme,Result,Responsive,Note')

function Add-Row([string]$check, [string]$theme, [bool]$ok, $proc, [string]$note) {
    $resp = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$note"
    $rows.Add($line); Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (Test-Path $backupPath) {
                Copy-Item $backupPath $settingsPath -Force
            }
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][StartupEmptyWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][StartupEmptyWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            if (-not (Select-Nav $win 'Startup')) { throw "Startup nav not found ($theme)" }

            $refreshBtn = Wait-Control $win 'Startup: Refresh' ([System.Windows.Automation.ControlType]::Button)
            if (-not $refreshBtn) { throw "Startup: Refresh not found ($theme)" }
            $deadline = (Get-Date).AddSeconds(15)
            while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }

            $baselineBtn = Wait-Control $win 'Set startup New baseline' ([System.Windows.Automation.ControlType]::Button)
            if (-not $baselineBtn -or -not $baselineBtn.Current.IsEnabled) { throw "Set startup New baseline not enabled ($theme)" }
            $baselineBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 500

            $filterBox = Find-Control $win 'Filter startup apps' ([System.Windows.Automation.ControlType]::ComboBox)
            if (-not $filterBox) { throw "Filter startup apps ComboBox not found ($theme)" }
            $expPat = $filterBox.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
            $expPat.Expand()
            Start-Sleep -Milliseconds 250
            $newItem = Find-Control $filterBox 'New' ([System.Windows.Automation.ControlType]::ListItem)
            if (-not $newItem) { throw "New filter item not found ($theme)" }
            $newItem.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
            Start-Sleep -Milliseconds 400

            $appsList = Wait-Control $win 'Startup apps list' ([System.Windows.Automation.ControlType]::List)
            if (-not $appsList) { throw "Startup apps list not found ($theme)" }
            $count = -1
            $deadline = (Get-Date).AddSeconds(5)
            while ((Get-Date) -lt $deadline) {
                $count = $appsList.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
                if ($count -eq 0) { break }
                Start-Sleep -Milliseconds 200
            }
            $ok = ($count -eq 0) -and (-not $proc.HasExited)
            Add-Row 'Startup New filter empty after baseline' $theme $ok $proc "baselineSet=True;newRows=$count"
        } catch {
            Add-Row 'Startup New filter empty after baseline' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Startup empty audit to $outPath"
