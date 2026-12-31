# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R4-08 UIA probe for the FPM Rust shell Android tab with isolated FPM_DATA_DIR values.
    Checks that the tab is shown only when Android extras is enabled, verifies honest no-download
    and no-wireless notes, built-in package catalog loading, ADB status/onboarding controls,
    device/user/snapshot/package filters, disabled-by-default mutation buttons without an
    authorized device, safety acknowledgement toggle, review/cancel and selection/log controls.
    Never applies packages, restores snapshots, runs network downloads or modifies a phone.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r4-08-android-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellAndroidWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellAndroidWin32]::SetProcessDPIAware()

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

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($null -ne $value -and $value -ne $false) { return $value }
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

function Stop-Shell {
    try {
        if ($script:launched -and -not $script:launched.HasExited) {
            $script:launched.Kill()
            $script:launched.WaitForExit(3000) | Out-Null
        }
    } catch { }
    Start-Sleep -Milliseconds 500
    $script:launched = $null
}

function Write-Seed([string]$Dir, [string]$Json) {
    New-Item -ItemType Directory -Force $Dir | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $Dir 'settings.json'), $Json,
        (New-Object System.Text.UTF8Encoding($false)))
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r4-08-' + [Guid]::NewGuid().ToString('N'))
$androidDir = Join-Path $tempRoot 'android'
$offDir = Join-Path $tempRoot 'off'
Write-Seed $androidDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"advanced.debloat-android":true},"WindowsDebloatEnabled":false,"AndroidDebloatEnabled":true}'
Write-Seed $offDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"advanced.debloat-windows":true,"advanced.debloat-android":false},"WindowsDebloatEnabled":true,"AndroidDebloatEnabled":false}'
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    # 1. Android extras enabled.
    $win = Start-Shell $androidDir
    $nav = Wait-For { Find-Control $win 'Windows extras' 'Button' } 6000
    Add-Row 'nav-shown-when-android-enabled' ($null -ne $nav) 'Windows extras rail button present'
    if ($nav) { [void](Activate $nav) }

    $androidTab = Wait-For { Find-Control $win 'Android tab' 'Button' } 5000
    Add-Row 'android-tab-present' ($null -ne $androidTab) 'Android tab button present when enabled'
    if ($androidTab) { [void](Activate $androidTab) }

    $downloadNote = Wait-For { Find-TextContaining $win 'does not download platform-tools' } 6000
    Add-Row 'no-download-note-present' ($null -ne $downloadNote) 'Honest platform-tools no-download note shown'
    Add-Row 'no-wireless-note-present' ($null -ne (Find-TextContaining $win 'Wireless ADB is not offered')) 'Honest wireless-not-offered note shown'
    Add-Row 'adb-status-present' ($null -ne (Find-TextContaining $win 'ADB status:')) 'ADB status line shown'
    Add-Row 'refresh-adb-button-present' ($null -ne (Find-Control $win 'Refresh Android device list' 'Button')) 'Refresh ADB button present'
    Add-Row 'adb-path-input-present' ($null -ne (Find-Control $win 'adb.exe path override' 'Edit')) 'adb.exe path override input present'
    Add-Row 'use-path-button-present' ($null -ne (Find-Control $win 'Use this adb.exe path' 'Button')) 'Use path button present'

    $deviceCombo = Find-Control $win 'Android device' 'ComboBox'
    Add-Row 'device-combo-present-disabled' (($null -ne $deviceCombo) -and (-not $deviceCombo.Current.IsEnabled)) 'Device selector present and disabled with no device'

    $listReady = Wait-For { Find-TextContaining $win 'package entries ready.' } 6000
    Add-Row 'embedded-catalog-loaded' ($null -ne $listReady) 'Built-in first-party package list loaded'
    Add-Row 'oem-note-present' ($null -ne (Find-TextContaining $win 'Chinese OEM note:')) 'Chinese OEM caution note shown'
    Add-Row 'list-path-input-present' ($null -ne (Find-Control $win 'UAD list file path' 'Edit')) 'UAD list file path input present'
    Add-Row 'import-list-button-present' ($null -ne (Find-Control $win 'Import UAD package list' 'Button')) 'Import list button present'

    $safety = Find-Control $win 'Android safety acknowledgement' 'CheckBox'
    Add-Row 'safety-checkbox-present' ($null -ne $safety) 'Safety acknowledgement checkbox present'
    $refreshPkgs = Find-Control $win 'Refresh Android packages' 'Button'
    Add-Row 'refresh-packages-disabled' (($null -ne $refreshPkgs) -and (-not $refreshPkgs.Current.IsEnabled)) 'Refresh packages disabled without authorized device'
    $userCombo = Find-Control $win 'Android user profile' 'ComboBox'
    Add-Row 'user-combo-disabled' (($null -ne $userCombo) -and (-not $userCombo.Current.IsEnabled)) 'User profile selector disabled without device'

    Add-Row 'search-input-present' ($null -ne (Find-Control $win 'Search Android packages' 'Edit')) 'Search packages input present'
    Add-Row 'list-filter-present' ($null -ne (Find-Control $win 'Package list filter' 'ComboBox')) 'List filter selector present'
    Add-Row 'tier-filter-present' ($null -ne (Find-Control $win 'Package risk tier filter' 'ComboBox')) 'Tier filter selector present'
    Add-Row 'state-filter-present' ($null -ne (Find-Control $win 'Package state filter' 'ComboBox')) 'State filter selector present'
    Add-Row 'selected-only-present' ($null -ne (Find-Control $win 'Show selected packages only' 'CheckBox')) 'Selected only checkbox present'

    $reviewBtn = Find-Control $win 'Review Android package changes' 'Button'
    $applyBtn = Find-Control $win 'Apply Android package changes' 'Button'
    $undoBtn = Find-Control $win 'Undo last Android package batch' 'Button'
    Add-Row 'review-disabled-no-selection' (($null -ne $reviewBtn) -and (-not $reviewBtn.Current.IsEnabled)) 'Review changes disabled without packages'
    Add-Row 'apply-disabled-no-selection' (($null -ne $applyBtn) -and (-not $applyBtn.Current.IsEnabled)) 'Apply selected disabled without review'
    Add-Row 'undo-disabled-no-batch' (($null -ne $undoBtn) -and (-not $undoBtn.Current.IsEnabled)) 'Undo last batch disabled without batch'

    Add-Row 'disable-instead-present' ($null -ne (Find-Control $win 'Disable instead of uninstall' 'CheckBox')) 'Disable instead of uninstall checkbox present'
    Add-Row 'expert-mode-present' ($null -ne (Find-Control $win 'Expert mode' 'CheckBox')) 'Expert mode checkbox present'
    Add-Row 'expert-confirm-present' ($null -ne (Find-Control $win 'Exact package id confirmation' 'Edit')) 'Expert package id confirmation input present'

    Add-Row 'selection-path-present' ($null -ne (Find-Control $win 'Android selection file path' 'Edit')) 'Selection file path input present'
    Add-Row 'export-text-present' ($null -ne (Find-Control $win 'Export Android selection as text' 'Button')) 'Export text button present'
    Add-Row 'export-json-present' ($null -ne (Find-Control $win 'Export Android selection as JSON' 'Button')) 'Export JSON button present'
    Add-Row 'import-selection-present' ($null -ne (Find-Control $win 'Import Android package selection' 'Button')) 'Import selection button present'
    Add-Row 'open-log-present' ($null -ne (Find-Control $win 'Open Android action log' 'Button')) 'Open log button present'

    $snapshotCombo = Find-Control $win 'Android package snapshot' 'ComboBox'
    $createSnap = Find-Control $win 'Create Android package snapshot' 'Button'
    $restoreSnap = Find-Control $win 'Restore Android package snapshot' 'Button'
    Add-Row 'snapshot-combo-disabled' (($null -ne $snapshotCombo) -and (-not $snapshotCombo.Current.IsEnabled)) 'Snapshot selector disabled when no snapshots'
    Add-Row 'create-snapshot-disabled' (($null -ne $createSnap) -and (-not $createSnap.Current.IsEnabled)) 'Create snapshot disabled without device'
    Add-Row 'restore-snapshot-disabled' (($null -ne $restoreSnap) -and (-not $restoreSnap.Current.IsEnabled)) 'Restore snapshot disabled without snapshot'

    # Toggle safety checkbox on and back off (no device command runs).
    if ($safety) {
        [void](Activate $safety)
        Start-Sleep -Milliseconds 300
        $checked = $false
        $tp = $null
        if ($safety.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
            $checked = ($tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On)
        }
        Add-Row 'safety-toggle-on' $checked 'Safety acknowledgement toggles on'
        [void](Activate $safety)
        Start-Sleep -Milliseconds 300
    }

    # Verify zero unnamed focusables inside the window.
    $focusCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::IsKeyboardFocusableProperty, $true)
    $unnamed = 0
    $unnamedDetails = New-Object System.Collections.Generic.List[string]
    foreach ($el in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $focusCond)) {
        if ([string]::IsNullOrWhiteSpace($el.Current.Name)) {
            $b = $el.Current.BoundingRectangle
            if ($b.Width -gt 0 -and $b.Height -gt 0) {
                $unnamed++
                $unnamedDetails.Add(("{0}:{1}" -f $el.Current.ControlType.ProgrammaticName, $el.Current.ClassName))
            }
        }
    }
    Add-Row 'zero-unnamed-focusables' ($unnamed -eq 0) ("unnamed focusables: $unnamed (" + ($unnamedDetails -join ';') + ")")
    Stop-Shell

    # 2. Android extras disabled (Windows debloat enabled).
    $winOff = Start-Shell $offDir
    $navOff = Wait-For { Find-Control $winOff 'Windows extras' 'Button' } 6000
    if ($navOff) { [void](Activate $navOff) }
    Start-Sleep -Milliseconds 500
    Add-Row 'android-tab-hidden-when-off' ($null -eq (Find-Control $winOff 'Android tab' 'Button')) 'Android tab hidden when Android extras is off'
    Stop-Shell
}
finally {
    Stop-Shell
    $env:FPM_DATA_DIR = $savedEnv
    if (Test-Path $tempRoot) {
        Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
    }
    [System.IO.File]::WriteAllLines($outPath, $rows, (New-Object System.Text.UTF8Encoding($false)))
}

Write-Output ("Summary: {0} failed, {1} checks" -f $failed, ($rows.Count - 1))
exit $(if ($failed -eq 0) { 0 } else { 1 })
