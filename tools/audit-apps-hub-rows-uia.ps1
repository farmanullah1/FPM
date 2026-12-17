# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Apps hub Deep uninstall and Startup rows open their pages,
    and the Microsoft Store row is present without being invoked (no external
    Store launch), in Light and Dark. Dev settings are backed up and restored.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-apps-hub-rows-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AppsHubAuditWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-apps-hub.json'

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

function Find-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Wait-Named($Window, [string]$Name, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Named $Window $Name
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Invoke-Button($Button) {
    if (-not $Button) { return $false }
    $pattern = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) {
        $pattern.Invoke(); return $true
    }
    return $false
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
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$($note -replace ',', ';')"
    $rows.Add($line); Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][AppsHubAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][AppsHubAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500

            if (-not (Select-Nav $win 'Apps')) { throw "Apps nav not found ($theme)" }
            $deepRow = Wait-Control $win 'Deep uninstall' ([System.Windows.Automation.ControlType]::Button)
            if (-not $deepRow) { throw "Deep uninstall hub row not found ($theme)" }
            $deepRowEnabled = $deepRow.Current.IsEnabled
            [void](Invoke-Button $deepRow)
            $search = Wait-Control $win 'Search installed apps' ([System.Windows.Automation.ControlType]::Edit)
            $deepOk = ($null -ne $search) -and $deepRowEnabled -and (-not $proc.HasExited)
            Add-Row 'OpenDeepUninstall' $theme $deepOk $proc "searchBox=$($null -ne $search);rowEnabled=$deepRowEnabled"

            if (-not (Select-Nav $win 'Apps')) { throw "Apps nav return not found ($theme)" }
            $startupRow = Wait-Control $win 'Startup apps' ([System.Windows.Automation.ControlType]::Button)
            if (-not $startupRow) { throw "Startup apps hub row not found ($theme)" }
            [void](Invoke-Button $startupRow)
            $startupList = Wait-Named $win 'Startup apps list'
            $startupFilter = Wait-Control $win 'Filter startup apps' ([System.Windows.Automation.ControlType]::ComboBox)
            $startupOk = ($null -ne $startupList) -and ($null -ne $startupFilter) -and (-not $proc.HasExited)
            Add-Row 'OpenStartup' $theme $startupOk $proc "list=$($null -ne $startupList);filter=$($null -ne $startupFilter)"

            if (-not (Select-Nav $win 'Apps')) { throw "Apps nav return not found ($theme)" }
            $storeRow = Wait-Control $win 'Microsoft Store' ([System.Windows.Automation.ControlType]::Button)
            $storeOk = ($null -ne $storeRow) -and $storeRow.Current.IsEnabled -and (-not $proc.HasExited)
            Add-Row 'StoreRowPresentNotInvoked' $theme $storeOk $proc "present=$($null -ne $storeRow);enabled=$(if ($storeRow) { $storeRow.Current.IsEnabled } else { $false });notInvoked=external Store not launched"
        } catch {
            Add-Row 'AppsHubRows' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Apps hub rows audit to $outPath"
