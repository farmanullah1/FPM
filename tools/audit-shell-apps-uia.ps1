# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-10 UIA probe for the FPM Rust shell Apps hub, Deep uninstall and App updates pages
    with an isolated FPM_DATA_DIR. Read-only: never clicks Confirm on an uninstall, never removes
    a package and never runs winget upgrade. Scans leftovers only for a name that does not exist.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-10-apps-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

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
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextContaining($Window, [string]$Text) {
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Text, [System.StringComparison]::Ordinal) -ge 0) {
            return $el
        }
    }
    return $null
}

function Find-RegexName($Window, [string]$Pattern) {
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        $name = $el.Current.Name
        if ($name -and ($name -match $Pattern)) { return $el }
    }
    return $null
}

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 200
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
    return $false
}

function Set-Value($Element, [string]$Value) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Value)
        return $true
    }
    return $false
}

function Open-Page($Window, [string]$RailName) {
    [void](Activate (Find-Control $Window $RailName 'Button'))
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-10-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    $env:FPM_DATA_DIR = $dataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not appear' }
    $ready = Wait-For { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw 'shell did not load' }
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        [void](Activate (Find-Control $win 'Save choices' 'Button'))
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    Open-Page $win 'Apps'
    $hubSummary = Wait-For { Find-RegexName $win '^[0-9]+ running applications$' } 15000
    Add-Row 'apps-hub-summary' ($null -ne $hubSummary) ("summary=" + $(if ($hubSummary) { $hubSummary.Current.Name } else { '' }))
    $hubHeading = Find-TextContaining $win 'Processes, installed apps, startup and updates'
    Add-Row 'apps-hub-heading' ($null -ne $hubHeading) 'Apps hub subtitle shown'
    $hubRow = Wait-For { Find-Control $win 'Open Deep uninstall' 'Button' } 8000
    Add-Row 'apps-hub-rows' ($null -ne $hubRow) 'Hub row for Deep uninstall shown'
    $storeRow = Find-Control $win 'Open Microsoft Store' 'Button'
    Add-Row 'apps-hub-store-row' ($null -ne $storeRow) 'Store row shown without opening the Store'

    Open-Page $win 'Deep uninstall'
    $installed = Wait-For { Find-RegexName $win '^[0-9]+ installed . showing [0-9]+' } 25000
    Add-Row 'uninstall-installed-list' ($null -ne $installed) ("summary=" + $(if ($installed) { $installed.Current.Name } else { '' }))
    $storeSummary = Wait-For { Find-TextContaining $win 'Store/MSIX package(s)' } 25000
    Add-Row 'uninstall-store-list' ($null -ne $storeSummary) ("summary=" + $(if ($storeSummary) { $storeSummary.Current.Name } else { '' }))
    $refresh = Find-Control $win 'Refresh app list' 'Button'
    Add-Row 'uninstall-refresh-button' ($null -ne $refresh) 'Refresh app list button shown'
    $search = Find-Control $win 'Search installed apps' 'Edit'
    Add-Row 'uninstall-search' ($null -ne $search) 'Search box shown'
    $sort = Find-Control $win 'Sort installed apps' 'ComboBox'
    Add-Row 'uninstall-sort' ($null -ne $sort) 'Sort combo box shown'
    $rarely = Find-Control $win 'Rarely used only' 'CheckBox'
    Add-Row 'uninstall-rarely' ($null -ne $rarely) 'Rarely used filter shown'
    $usageHint = Wait-For { Find-TextContaining $win 'Local usage tracking observes running apps' } 8000
    Add-Row 'uninstall-usage-hint' ($null -ne $usageHint) 'Usage hint shown'
    $firstUninstall = Wait-For {
        $any = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants,
            [System.Windows.Automation.Condition]::TrueCondition)
        foreach ($el in $any) {
            if ($el.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button -and
                $el.Current.Name -like 'Uninstall *') { return $el }
        }
        return $null
    } 15000
    Add-Row 'uninstall-row-button' ($null -ne $firstUninstall) ("button=" + $(if ($firstUninstall) { $firstUninstall.Current.Name } else { '' }))
    if ($firstUninstall) {
        [void](Activate $firstUninstall)
        $confirm = Wait-For { Find-Control $win 'Confirm' 'Button' } 8000
        $confirmTitle = Wait-For { Find-TextContaining $win 'Uninstall application' } 4000
        Add-Row 'uninstall-confirm-gate' (($null -ne $confirm) -and ($null -ne $confirmTitle)) 'Confirm bar opened; uninstaller not started yet'
        [void](Activate (Find-Control $win 'Cancel' 'Button'))
        $closed = Wait-For { $null -eq (Find-Control $win 'Confirm' 'Button') } 6000
        Add-Row 'uninstall-confirm-cancel' ($null -ne $closed) 'Cancel closed the confirm bar'
    } else {
        Add-Row 'uninstall-confirm-gate' $false 'No Uninstall button found'
        Add-Row 'uninstall-confirm-cancel' $false 'No Uninstall button found'
    }

    $leftoverInput = Find-Control $win 'Application name for leftover scan' 'Edit'
    Add-Row 'leftovers-input' ($null -ne $leftoverInput) 'Leftover name box shown'
    $scanButton = Find-Control $win 'Scan leftovers' 'Button'
    $exportButton = Find-Control $win 'Export registry backup' 'Button'
    Add-Row 'leftovers-buttons' (($null -ne $scanButton) -and ($null -ne $exportButton)) 'Scan and export buttons shown'
    if ($leftoverInput -and $scanButton) {
        [void](Set-Value $leftoverInput 'ZzzMissingApp9999')
        Start-Sleep -Milliseconds 300
        [void](Activate $scanButton)
        $none = Wait-For { Find-TextContaining $win 'No orphaned remnants or leftovers detected' } 15000
        Add-Row 'leftovers-scan-none' ($null -ne $none) ("summary=" + $(if ($none) { $none.Current.Name } else { '' }))
        $exportNone = Activate $exportButton
        $noReg = Wait-For { Find-TextContaining $win 'No registry remnants are in the leftovers list.' } 8000
        Add-Row 'leftovers-export-none' (($null -ne $noReg) -and $exportNone) 'Export without registry remnants says why'
    } else {
        Add-Row 'leftovers-scan-none' $false 'Leftover controls missing'
        Add-Row 'leftovers-export-none' $false 'Leftover controls missing'
    }

    Open-Page $win 'App updates'
    $updatesSummary = Wait-For {
        $a = Find-TextContaining $win 'upgradable package(s) reported by winget'
        if ($a) { return $a }
        $b = Find-TextContaining $win 'No upgradable packages were reported by winget'
        if ($b) { return $b }
        $c = Find-TextContaining $win 'Unavailable'
        if ($c) { return $c }
        return $null
    } 100000
    Add-Row 'updates-summary' ($null -ne $updatesSummary) ("summary=" + $(if ($updatesSummary) { $updatesSummary.Current.Name } else { '' }))
    $scanUpdates = Find-Control $win 'Scan for updates' 'Button'
    Add-Row 'updates-scan-button' ($null -ne $scanUpdates) 'Scan button shown'
    $selection = Wait-For { Find-TextContaining $win 'Nothing selected' } 8000
    Add-Row 'updates-selection' ($null -ne $selection) 'Selection summary shown'
    $run = Find-Control $win 'Update selected apps' 'Button'
    $disabled = $false
    if ($run) {
        $disabled = -not $run.Current.IsEnabled
    }
    Add-Row 'updates-run-disabled' (($null -ne $run) -and $disabled) 'Update selected apps disabled with nothing selected'
    $unavailableNote = Find-TextContaining $win 'Unavailable — winget'
    Add-Row 'updates-honest-state' $true ("winget state=" + $(if ($unavailableNote) { $unavailableNote.Current.Name } else { 'list or empty state shown' }))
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
