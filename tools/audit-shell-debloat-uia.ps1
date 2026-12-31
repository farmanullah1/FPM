# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R4-06 UIA probe for the FPM Rust shell Windows Debloat page with isolated FPM_DATA_DIR
    values. It opens the page with Windows debloat enabled, checks tabs, controls, catalog rows,
    categories, review open/cancel, report/history hidden state, drift with no journal, refresh
    profiles, Apps tab; then checks Android-only honest unavailable note and both-off hidden nav.
    It never activates Apply, Detect or Undo and never launches the elevated helper.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r4-06-debloat-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellDebloatWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellDebloatWin32]::SetProcessDPIAware()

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

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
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

function List-Items($Window, [string]$ListName) {
    $list = Find-ByName $Window $ListName
    if ($null -eq $list) { return $null }
    if ($list.Current.ControlType -ne [System.Windows.Automation.ControlType]::List) { return $null }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::ListItem)
    return $list.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
}

function Count-ButtonsStarting($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    $count = 0
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.StartsWith($Prefix, [System.StringComparison]::Ordinal)) { $count++ }
    }
    return $count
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r4-06-' + [Guid]::NewGuid().ToString('N'))
$enabledDir = Join-Path $tempRoot 'enabled'
$androidDir = Join-Path $tempRoot 'android'
$offDir = Join-Path $tempRoot 'off'
Write-Seed $enabledDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"advanced.debloat-windows":true},"WindowsDebloatEnabled":true}'
Write-Seed $androidDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"advanced.debloat-android":true},"WindowsDebloatEnabled":false,"AndroidDebloatEnabled":true}'
Write-Seed $offDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"advanced.debloat-windows":false,"advanced.debloat-android":false},"WindowsDebloatEnabled":false,"AndroidDebloatEnabled":false}'
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    # 1. Windows debloat enabled.
    $win = Start-Shell $enabledDir
    Add-Row 'home-hides-debloat-card' ($null -eq (Find-Control $win 'Windows Debloat' 'Text')) 'Home does not show the Windows Debloat heading'
    $nav = Wait-For { Find-Control $win 'Windows extras' 'Button' } 6000
    Add-Row 'debloat-nav-shown-when-enabled' ($null -ne $nav) 'Windows extras rail button present'
    if ($nav) { [void](Activate $nav) }
    $heading = Wait-For { Find-Control $win 'Windows Debloat' 'Text' } 5000
    Add-Row 'debloat-page-heading-shown' ($null -ne $heading) 'Debloat page heading appears'
    $subtitle = Wait-For { Find-TextContaining $win 'catalog ' } 8000
    Add-Row 'catalog-subtitle-shown' ($null -ne $subtitle) 'Subtitle shows OS build and catalog status'
    Add-Row 'feature-off-card-hidden' ($null -eq (Find-ByName $win 'Debloat is turned off')) 'Feature-off card is hidden while enabled'
    Add-Row 'windows-tab-present' ($null -ne (Find-Control $win 'Windows tab' 'Button')) 'Windows tab button present'
    Add-Row 'apps-tab-present' ($null -ne (Find-Control $win 'Apps tab' 'Button')) 'Apps tab button present'
    Add-Row 'android-tab-hidden-when-off' ($null -eq (Find-Control $win 'Android tab' 'Button')) 'Android tab hidden while Android debloat is off'

    $target = Find-Control $win 'Debloat user target' 'ComboBox'
    Add-Row 'user-target-present' (($null -ne $target) -and $target.Current.IsEnabled) 'Debloat user target combo present and enabled'
    $refreshTargets = Find-Control $win 'Refresh profiles' 'Button'
    Add-Row 'refresh-profiles-present' (($null -ne $refreshTargets) -and $refreshTargets.Current.IsEnabled) 'Refresh profiles button present'
    Add-Row 'target-warning-present' ($null -ne (Find-Control $win 'Changes apply to your signed-in account.' 'Text')) 'Signed-in target warning shown'
    Add-Row 'export-preset-present' ($null -ne (Find-Control $win 'Export debloat preset' 'Button')) 'Export preset button present'
    Add-Row 'import-preset-present' ($null -ne (Find-Control $win 'Import debloat preset' 'Button')) 'Import preset button present'
    Add-Row 'drift-check-present' ($null -ne (Find-Control $win 'Check debloat drift' 'Button')) 'Check drift button present'
    Add-Row 'preset-file-path-present' ($null -ne (Find-Control $win 'Preset file path' 'Edit')) 'Preset file path input present'
    Add-Row 'preset-combo-present' ($null -ne (Find-Control $win 'Debloat preset' 'ComboBox')) 'Debloat preset combo present'
    Add-Row 'preset-description-present' ($null -ne (Find-TextContaining $win 'Every tweak rated Low risk.')) 'Recommended preset description shown'
    $restore = Find-Control $win 'Create restore point first' 'CheckBox'
    $restoreOn = $false
    if ($restore) {
        try {
            $toggle = $restore.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            $restoreOn = $toggle.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On
        } catch { }
    }
    Add-Row 'restore-point-default-on' (($null -ne $restore) -and $restoreOn) 'Create restore point first defaults to on'

    $categoryList = Find-ByName $win 'Debloat categories'
    $categoryCount = 0
    if ($categoryList -and $categoryList.Current.ControlType -eq [System.Windows.Automation.ControlType]::List) {
        $catItems = $categoryList.FindAll([System.Windows.Automation.TreeScope]::Children,
            (New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::ListItem)))
        $categoryCount = $catItems.Count
    }
    Add-Row 'categories-list-has-items' ($categoryCount -gt 0) "category items=$categoryCount"
    $categoryButtons = Count-ButtonsStarting $win 'Category '
    Add-Row 'category-buttons-present' ($categoryButtons -gt 0) "category buttons=$categoryButtons"
    Add-Row 'search-tweaks-present' ($null -ne (Find-Control $win 'Search tweaks' 'Edit')) 'Search tweaks input present'

    $tweakItems = List-Items $win 'Debloat tweaks'
    $tweakCount = -1
    if ($null -ne $tweakItems) { $tweakCount = $tweakItems.Count }
    Add-Row 'tweaks-list-has-rows' ($tweakCount -gt 0) "tweak rows=$tweakCount"
    $named = $true
    if ($tweakCount -gt 0) {
        foreach ($item in $tweakItems) {
            if (-not $item.Current.Name -or $item.Current.Name -notmatch 'risk$') { $named = $false }
        }
    }
    Add-Row 'tweak-rows-accessible-names' $named 'Every tweak row has an accessible risk-suffixed name'
    Add-Row 'plan-summary-present' ($null -ne (Find-TextContaining $win 'Plan: ')) 'Plan summary text present'
    Add-Row 'plan-caption-present' ($null -ne (Find-TextContaining $win 'Selection is turned into an ordered')) 'Plan explanation caption present'
    Add-Row 'select-all-present' ($null -ne (Find-Control $win 'Select all visible' 'Button')) 'Select all visible button present'
    $clear = Find-Control $win 'Clear' 'Button'
    $review = Find-Control $win 'Review debloat changes' 'Button'
    $detect = Find-Control $win 'Detect selected tweaks' 'Button'
    Add-Row 'clear-present' (($null -ne $clear) -and $clear.Current.IsEnabled) 'Clear button present and enabled'
    Add-Row 'review-present' (($null -ne $review) -and $review.Current.IsEnabled) 'Review debloat changes button present and enabled'
    Add-Row 'detect-present' (($null -ne $detect) -and $detect.Current.IsEnabled) 'Detect selected tweaks button present and enabled'
    Add-Row 'report-card-hidden-initially' ($null -eq (Find-Control $win 'Undo debloat run' 'Button')) 'Report card is hidden before any run'
    Add-Row 'error-card-hidden-initially' ($null -eq (Find-ByName $win 'Something went wrong')) 'Error card is hidden while catalog loads'
    Add-Row 'history-note-present' ($null -ne (Find-TextContaining $win 'No debloat runs recorded yet.')) 'Empty history text shown'
    Add-Row 'history-list-present' ($null -ne (Find-ByName $win 'Debloat history')) 'Debloat history list present'
    $undoLast = Find-Control $win 'Undo last run' 'Button'
    Add-Row 'undo-disabled-without-history' (($null -ne $undoLast) -and -not $undoLast.Current.IsEnabled) 'Undo last run disabled with no journal'

    # Read-only refresh and report-only drift with no journal.
    if ($refreshTargets) {
        [void](Activate $refreshTargets)
        $targetStatus = Wait-For { Find-TextContaining $win 'Target: This account' } 5000
        Add-Row 'refresh-profiles-status' ($null -ne $targetStatus) 'Refresh profiles reports Target: This account'
    }
    $drift = Find-Control $win 'Check debloat drift' 'Button'
    if ($drift) {
        [void](Activate $drift)
        $driftText = Wait-For { Find-TextContaining $win 'No journaled tweak run to check.' } 5000
        Add-Row 'drift-no-journal-honest' ($null -ne $driftText) 'Drift check with no journal reports nothing to check'
    }

    # Review open and cancel only; never Apply or Detect.
    if ($review) {
        [void](Activate $review)
        $apply = Wait-For { Find-Control $win 'Apply selected tweaks' 'Button' } 5000
        Add-Row 'review-opens-with-apply' ($null -ne $apply) 'Review card shows Apply selected tweaks'
        $planLines = List-Items $win 'Debloat plan lines'
        $planCount = 0
        if ($null -ne $planLines) { $planCount = $planLines.Count }
        Add-Row 'review-plan-lines-present' ($planCount -gt 0) "plan lines=$planCount"
        $notes = List-Items $win 'Debloat review notes'
        $noteCount = 0
        if ($null -ne $notes) { $noteCount = $notes.Count }
        Add-Row 'review-notes-present' ($noteCount -gt 0) "review notes=$noteCount"
        Add-Row 'review-typed-caption-present' ($null -ne (Find-TextContaining $win 'Typed changes only.')) 'Review typed-changes caption shown'
        $cancel = Find-Control $win 'Cancel' 'Button'
        if ($cancel) {
            [void](Activate $cancel)
            $closed = Wait-For { $null -eq (Find-Control $win 'Apply selected tweaks' 'Button') } 5000
            Add-Row 'review-cancel-closes-card' ($null -ne $closed) 'Cancel closes the review card'
        }
    }

    # Apps tab.
    $appsTab = Find-Control $win 'Apps tab' 'Button'
    if ($appsTab) {
        [void](Activate $appsTab)
        $appsHeading = Wait-For { Find-Control $win 'Preinstalled apps' 'Text' } 4000
        Add-Row 'apps-tab-opens' ($null -ne $appsHeading) 'Apps tab shows Preinstalled apps'
        $appsSummary = Wait-For { Find-TextContaining $win 'live installed detection is not wired yet' } 4000
        Add-Row 'apps-summary-honest' ($null -ne $appsSummary) 'Apps summary says live detection is not wired'
        Add-Row 'apps-search-present' ($null -ne (Find-Control $win 'Search debloat apps' 'Edit')) 'Search debloat apps input present'
        Add-Row 'apps-filter-present' ($null -ne (Find-Control $win 'Debloat app filter' 'ComboBox')) 'Debloat app filter combo present'
        $appItems = List-Items $win 'Debloat app catalog'
        $appCount = -1
        if ($null -ne $appItems) { $appCount = $appItems.Count }
        Add-Row 'apps-list-has-rows' ($appCount -gt 0) "app rows=$appCount"
        Add-Row 'apps-removal-note-present' ($null -ne (Find-TextContaining $win 'Removal is not enabled on this tab')) 'Removal refusal note shown'
        $winTab = Find-Control $win 'Windows tab' 'Button'
        if ($winTab) { [void](Activate $winTab) }
        $targetBack = Wait-For { Find-Control $win 'Debloat user target' 'ComboBox' } 4000
        Add-Row 'windows-tab-returns' ($null -ne $targetBack) 'Windows tab restores Windows controls'
    }

    $homeBtn = Find-Control $win 'Home' 'Button'
    if ($homeBtn) { [void](Activate $homeBtn) }
    $hidden = Wait-For { $null -eq (Find-Control $win 'Windows Debloat' 'Text') } 4000
    Add-Row 'debloat-card-hidden-off-page' ($null -ne $hidden) 'Debloat card hidden after leaving the page'
    Stop-Shell

    # 2. Android debloat enabled only: honest unavailable note; no Windows tab.
    $win = Start-Shell $androidDir
    $nav = Wait-For { Find-Control $win 'Windows extras' 'Button' } 6000
    Add-Row 'android-nav-shown' ($null -ne $nav) 'Windows extras rail button shown for Android debloat only'
    if ($nav) { [void](Activate $nav) }
    $androidTab = Wait-For { Find-Control $win 'Android tab' 'Button' } 6000
    Add-Row 'android-tab-present' ($null -ne $androidTab) 'Android tab shown when Android debloat is on'
    if ($androidTab) { [void](Activate $androidTab) }
    $note = Wait-For { Find-TextContaining $win 'does not download platform-tools' } 6000
    Add-Row 'android-onboarding-note-honest' ($null -ne $note) 'Android tab shows the honest no-download onboarding note'
    $androidRefresh = Wait-For { Find-Control $win 'Refresh Android device list' 'Button' } 6000
    Add-Row 'android-controls-loaded' ($null -ne $androidRefresh) 'Android tab loads onboarding controls'
    Add-Row 'android-windows-tab-hidden' ($null -eq (Find-Control $win 'Windows tab' 'Button')) 'Windows tab hidden while Windows debloat is off'
    Add-Row 'android-off-card-hidden' ($null -eq (Find-ByName $win 'Debloat is turned off')) 'Feature-off card hidden when Android debloat is on'
    Stop-Shell

    # 3. Both features off: page hidden from navigation.
    $win = Start-Shell $offDir
    Start-Sleep -Milliseconds 800
    Add-Row 'off-nav-hidden' ($null -eq (Find-Control $win 'Windows extras' 'Button')) 'Windows extras rail button hidden when both debloat features are off'
    Stop-Shell
}
finally {
    Stop-Shell
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
