# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Deep uninstall Refresh, Search installed apps, and empty-results state
    in Light and Dark. Read-only (no apps uninstalled or leftovers removed).
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-deep-uninstall-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DeepUninstallAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')

function Add-Row([string]$action, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$action,$theme,$result,$note"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][DeepUninstallAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][DeepUninstallAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Deep uninstall')) { throw "Deep uninstall nav not found ($theme)" }

        $refreshBtn = Wait-Control $win 'Deep uninstall: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if (-not $refreshBtn) { throw "Deep uninstall: Refresh button not found ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(10)
        while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 150 }
        $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 600
        $enDeadline2 = (Get-Date).AddSeconds(10)
        while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline2) { Start-Sleep -Milliseconds 150 }

        $appsList = Find-ByName $win 'Installed apps list'
        if (-not $appsList) { throw "Installed apps list not found ($theme)" }
        $initialCount = $appsList.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
        Add-Row 'RefreshApps' $theme $(if ($initialCount -gt 0) { 'PASS' } else { 'FAIL' }) "count=$initialCount"

        $searchBox = Find-Control $win 'Search installed apps' ([System.Windows.Automation.ControlType]::Edit)
        if (-not $searchBox) { throw "Search installed apps Edit not found ($theme)" }
        $valPat = $searchBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $valPat.SetValue('zzzz-no-such-app')
        Start-Sleep -Milliseconds 350
        $filteredCount = $appsList.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
        Add-Row 'SearchEmpty' $theme $(if ($filteredCount -eq 0) { 'PASS' } else { 'FAIL' }) "filteredCount=$filteredCount"

        $valPat.SetValue('')
        Start-Sleep -Milliseconds 350
        $restoredCount = $appsList.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
        Add-Row 'SearchClear' $theme $(if ($restoredCount -eq $initialCount) { 'PASS' } else { 'FAIL' }) "restoredCount=$restoredCount"

        # Empty-target leftover scan validation error
        $scanLeftoversBtn = Wait-Control $win 'Scan for leftovers' ([System.Windows.Automation.ControlType]::Button)
        if (-not $scanLeftoversBtn) { throw "Scan for leftovers button not found ($theme)" }
        $scanLeftoversBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $emptyErr = Wait-Control $win 'Enter an application name to scan for leftovers.' ([System.Windows.Automation.ControlType]::Text) 5000
        Add-Row 'EmptyLeftoverTarget' $theme $(if ($emptyErr) { 'PASS' } else { 'FAIL' }) "errorFound=$([bool]$emptyErr)"

        # Read-only leftover scan on the first installed app
        $scanAppBtn = Find-Control $win 'Scan app leftovers' ([System.Windows.Automation.ControlType]::Button)
        if (-not $scanAppBtn) { throw "Scan app leftovers button not found ($theme)" }
        $scanAppBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $leftoverSummary = $null
        $deadline = (Get-Date).AddSeconds(20)
        $tCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        while ((Get-Date) -lt $deadline -and -not $leftoverSummary) {
            foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
                try {
                    if ($t.Current.Name -match '^(Found \d+ leftover remnants|No orphaned remnants or leftovers detected)') {
                        $leftoverSummary = $t.Current.Name; break
                    }
                } catch { }
            }
            if (-not $leftoverSummary) { Start-Sleep -Milliseconds 150 }
        }
        Add-Row 'ScanAppLeftovers' $theme $(if ($leftoverSummary -and -not $proc.HasExited) { 'PASS' } else { 'FAIL' }) "summary='$leftoverSummary'"
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Deep uninstall actions audit to $outPath"
