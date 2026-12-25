# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-02 UIA probe for the FPM Rust shell Startup and Boot time page with an isolated
    FPM_DATA_DIR: real read-only startup rows, baseline, filters control, read-only note and
    the honest boot-time card (measured, nothing recorded or unavailable). No startup entry
    is toggled and no system state is changed.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-02-startup-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellStartupWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellStartupWin32]::SetProcessDPIAware()

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Result,Detail')
$failed = 0

function Add-Row([string]$check, [bool]$ok, [string]$detail) {
    $res = if ($ok) { 'PASS' } else { 'FAIL' }
    if (-not $ok) { $script:failed++ }
    $line = "$check,$res,$detail"
    $script:rows.Add($line)
    Write-Output $line
}

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-Control($Window, [string]$Name, [string]$TypeName) {
    $type = [System.Windows.Automation.ControlType]::$TypeName
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextContaining($Window, [string]$Text) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Text, [System.StringComparison]::Ordinal) -ge 0) {
            return $el
        }
    }
    return $null
}

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Activate($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        $pat.Toggle()
        return $true
    }
    return $false
}

function List-Items($Window, [string]$ListName) {
    $list = Find-ByName $Window $ListName
    if ($null -eq $list) { return $null }
    if ($list.Current.ControlType -ne [System.Windows.Automation.ControlType]::List) { return $null }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::ListItem)
    return $list.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
}

function Start-Shell([string]$DataDir) {
    $env:FPM_DATA_DIR = $DataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw "window FPM did not appear for $DataDir" }
    $ready = Wait-For { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw "shell did not load for $DataDir" }
    return $win
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-02-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR

try {
    $win = Start-Shell $dataDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        $save = Find-Control $win 'Save choices' 'Button'
        [void](Activate $save)
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    $homeStartup = Find-Control $win 'Startup' 'Text'
    Add-Row 'startup-card-only-on-startup-page' ($null -eq $homeStartup) 'Home does not show the Startup card'
    $nav = Find-Control $win 'Startup' 'Button'
    Add-Row 'startup-page-in-rail' ($null -ne $nav) 'Startup rail button present'
    [void](Activate $nav)
    $heading = Wait-For { Find-Control $win 'Startup' 'Text' } 4000
    Add-Row 'startup-card-shown' ($null -ne $heading) 'Startup card appears on the Startup page'
    $bootHeading = Wait-For { Find-Control $win 'Boot time' 'Text' } 4000
    Add-Row 'boot-card-shown' ($null -ne $bootHeading) 'Boot time card appears on the Startup page'
    $header = Wait-For { Find-TextContaining $win 'apps start with Windows' } 8000
    Add-Row 'header-loads-with-boot-text' ($null -ne $header) ("header=" + $(if ($header) { $header.Current.Name } else { '' }))
    $status = Wait-For { Find-TextContaining $win 'Startup list refreshed.' } 5000
    Add-Row 'refresh-status-shown' ($null -ne $status) 'Status says the startup list refreshed'
    $refresh = Find-Control $win 'Refresh startup apps' 'Button'
    Add-Row 'refresh-button-present' (($null -ne $refresh) -and $refresh.Current.IsEnabled) 'Refresh startup apps button present'
    $filterControl = Find-Control $win 'Filter startup apps' 'ComboBox'
    Add-Row 'filter-control-present' (($null -ne $filterControl) -and $filterControl.Current.IsEnabled) 'Startup filter combo box present and enabled'
    $baseline = Find-Control $win 'Set baseline' 'Button'
    Add-Row 'baseline-button-enabled' (($null -ne $baseline) -and $baseline.Current.IsEnabled) 'Set baseline button enabled after refresh'

    $apps = List-Items $win 'Startup apps'
    $appsCount = -1
    if ($null -ne $apps) { $appsCount = $apps.Count }
    Add-Row 'startup-list-has-rows' ($appsCount -gt 0) "startup rows=$appsCount"
    $named = $true
    if ($appsCount -gt 0) {
        foreach ($item in $apps) {
            if (-not $item.Current.Name -or $item.Current.Name -notmatch 'startup entry$') { $named = $false }
        }
    }
    Add-Row 'rows-have-accessible-names' $named 'Every startup row name ends with startup entry'
    $sourceLabel = Wait-For { Find-TextContaining $win 'User registry (Run)' } 3000
    if (-not $sourceLabel) { $sourceLabel = Find-TextContaining $win 'System registry (Run)' }
    Add-Row 'rows-show-source-label' ($null -ne $sourceLabel) 'A row shows its registry source label'
    $readOnlyNote = Find-TextContaining $win 'Reading only: turning startup entries on or off'
    Add-Row 'read-only-note-present' ($null -ne $readOnlyNote) 'Page states that startup entries are read-only'

    [void](Activate $baseline)
    $baselineStatus = Wait-For { Find-TextContaining $win 'New baseline set.' } 4000
    Add-Row 'baseline-reports-new-baseline' ($null -ne $baselineStatus) 'Set baseline reports the new baseline status'

    $bootStatus = Wait-For {
        $found = Find-TextContaining $win 'boot measurement(s)'
        if ($found) { return $found }
        $found = Find-TextContaining $win 'Windows has not recorded'
        if ($found) { return $found }
        return Find-TextContaining $win 'Windows did not expose boot diagnostics events'
    } 6000
    Add-Row 'boot-status-honest' ($null -ne $bootStatus) ("boot status=" + $(if ($bootStatus) { $bootStatus.Current.Name } else { '' }))
    $availability = $null
    foreach ($label in @('Measured', 'Nothing recorded yet', 'Unavailable')) {
        $candidate = Find-Control $win $label 'Text'
        if ($candidate) { $availability = $label; break }
    }
    Add-Row 'boot-availability-present' ($null -ne $availability) ("availability=" + $availability)
    $lastBoot = Wait-For {
        $textCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $textCond)) {
            $n = $el.Current.Name
            if ($n -and $n -match '^(Last boot |No boot measurement available\.$)') { return $el }
        }
        return $null
    } 3000
    Add-Row 'boot-last-text-present' ($null -ne $lastBoot) ("last=" + $(if ($lastBoot) { $lastBoot.Current.Name } else { '' }))
    $average = Wait-For {
        $el = Find-TextContaining $win 'Average '
        if ($el) { $el } else { Find-TextContaining $win 'No average yet.' }
    } 3000
    Add-Row 'boot-average-text-present' ($null -ne $average) 'Average or No average yet shown'
    $trend = Wait-For {
        $el = Find-TextContaining $win 'First measured boot'
        if ($el) { $el }
        elseif (Find-TextContaining $win 'slower than the earlier boot average') { Find-TextContaining $win 'slower than the earlier boot average' }
        elseif (Find-TextContaining $win 'faster than the earlier boot average') { Find-TextContaining $win 'faster than the earlier boot average' }
        else { Find-TextContaining $win 'matched the earlier boots' }
    } 3000
    Add-Row 'boot-trend-text-present' ($null -ne $trend) 'Trend sentence present'
    $source = Find-TextContaining $win 'Per-app startup impact is not measured'
    Add-Row 'boot-source-note-present' ($null -ne $source) 'Source note says per-app impact is not measured'
    $bootRefresh = Find-Control $win 'Refresh boot time' 'Button'
    Add-Row 'boot-refresh-button-present' (($null -ne $bootRefresh) -and $bootRefresh.Current.IsEnabled) 'Refresh boot time button present'
    [void](Activate $bootRefresh)
    $bootAfter = Wait-For {
        $el = Find-TextContaining $win 'Windows did not expose boot diagnostics events'
        if ($el) { $el }
        elseif (Find-TextContaining $win 'Windows has not recorded') { Find-TextContaining $win 'Windows has not recorded' }
        else { Find-TextContaining $win 'boot measurement(s)' }
    } 7000
    Add-Row 'boot-refresh-keeps-honest-state' ($null -ne $bootAfter) 'Boot refresh still shows a measured or explained state'

    [void](Activate (Find-Control $win 'Home' 'Button'))
    $startupGone = Wait-For { $null -eq (Find-Control $win 'Startup' 'Text') } 3000
    $bootGone = Wait-For { $null -eq (Find-Control $win 'Boot time' 'Text') } 3000
    Add-Row 'startup-cards-hidden-off-page' (($null -ne $startupGone) -and ($null -ne $bootGone)) 'Both cards are hidden after leaving the Startup page'
}
finally {
    try { if ($script:launched -and -not $script:launched.HasExited) { $script:launched.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
