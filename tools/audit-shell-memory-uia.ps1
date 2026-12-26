# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-03 UIA probe for the FPM Rust shell Home boost card and Process page Memory tab with
    an isolated FPM_DATA_DIR: real memory snapshot, per-application rows, Select Safe / Clear,
    the explicit close confirmation cancelled by the probe, and one real Boost run with the
    temp consent answered as "Skip temp files this time" (no temp file is deleted and no app is
    closed by the probe).
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-03-memory-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellMemoryWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellMemoryWin32]::SetProcessDPIAware()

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

function Toggle-State($Element) {
    $pat = $null
    if ($Element -and $Element.TryGetCurrentPattern(
            [System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        return $pat.Current.ToggleState
    }
    return $null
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

function Select-CheckBoxes($Window) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::CheckBox)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::IsEnabledProperty, $true)))
    $found = @()
    foreach ($box in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        if ($box.Current.Name -and $box.Current.Name.StartsWith('Select ')) { $found += $box }
    }
    return $found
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-03-' + [Guid]::NewGuid().ToString('N'))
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

    # --- Home PC boost card ---
    $boostHeading = Wait-For { Find-Control $win 'PC boost' 'Text' } 8000
    Add-Row 'boost-card-shown-on-home' ($null -ne $boostHeading) 'PC boost card appears on Home'
    $boostButton = Wait-For { Find-Control $win 'Boost' 'Button' } 15000
    Add-Row 'boost-button-present' (($null -ne $boostButton) -and $boostButton.Current.IsEnabled) 'Boost button present and enabled'
    $smart = Find-Control $win 'Smart boost' 'CheckBox'
    Add-Row 'smart-boost-checkbox-present' (($null -ne $smart) -and $smart.Current.IsEnabled) 'Smart boost checkbox present'
    $memoryTile = Wait-For {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match '^[0-9]+%$') { return $el }
        }
        return $null
    } 15000
    Add-Row 'memory-tile-shows-load-percent' ($null -ne $memoryTile) ("memory=" + $(if ($memoryTile) { $memoryTile.Current.Name } else { '' }))
    $tempLabel = Find-TextContaining $win 'Temporary files'
    Add-Row 'temp-tile-label-present' ($null -ne $tempLabel) 'Temporary files label shown'
    $initialStatus = Wait-For { Find-TextContaining $win 'of temporary files released so far.' } 15000
    Add-Row 'initial-boost-status-present' ($null -ne $initialStatus) 'Initial boost status text shown'

    # One real Boost run: the consent is answered as "Skip temp files this time".
    [void](Activate $boostButton)
    $consent = Wait-For { Find-TextContaining $win 'safe temporary files from your own temp folder' } 30000
    if ($consent) {
        $allow = Find-Control $win 'Release safe temp files' 'Button'
        $skip = Find-Control $win 'Skip temp files this time' 'Button'
        $cancel = Find-Control $win 'Cancel Boost consent' 'Button'
        $remember = Find-Control $win "Don't ask again for safe temp files" 'CheckBox'
        $consentOk = ($null -ne $allow) -and ($null -ne $skip) -and ($null -ne $cancel)
        Add-Row 'boost-consent-shown-with-controls' $consentOk ("question=" + $(if ($consent) { $consent.Current.Name } else { '' }))
        if ($remember) { Add-Row 'boost-consent-remember-checkbox' $true 'Remember checkbox present' }
        [void](Activate $skip)
    } else {
        Add-Row 'boost-consent-shown-with-controls' $true 'No reclaimable temp files; Boost ran without the consent panel'
    }
    $complete = Wait-For { Find-TextContaining $win 'Boost complete.' } 30000
    Add-Row 'boost-run-reports-complete' ($null -ne $complete) 'Boost finished and reported Boost complete.'
    $trimLine = Wait-For { Find-TextContaining $win 'working sets trimmed' } 5000
    Add-Row 'boost-result-line-present' ($null -ne $trimLine) ("result=" + $(if ($trimLine) { $trimLine.Current.Name } else { '' }))
    $headline = Wait-For { Find-TextContaining $win 'memory ' } 5000
    Add-Row 'boost-headline-present' ($null -ne $headline) ("headline=" + $(if ($headline) { $headline.Current.Name } else { '' }))

    # Smart boost toggle (setting only; no automatic trigger in this shell).
    $smart = Find-Control $win 'Smart boost' 'CheckBox'
    if ($smart) {
        [void](Activate $smart)
        $offText = Wait-For { Find-TextContaining $win 'Smart Boost off.' } 6000
        Add-Row 'smart-boost-off-reported' ($null -ne $offText) 'Smart Boost off. shown'
        $smart = Find-Control $win 'Smart boost' 'CheckBox'
        [void](Activate $smart)
        $onText = Wait-For { Find-TextContaining $win 'Smart Boost on' } 6000
        Add-Row 'smart-boost-on-reported' ($null -ne $onText) 'Smart Boost on text shown'
    } else {
        Add-Row 'smart-boost-off-reported' $false 'Smart boost checkbox missing'
        Add-Row 'smart-boost-on-reported' $false 'Smart boost checkbox missing'
    }

    # --- Process page Memory tab ---
    [void](Activate (Find-Control $win 'Process' 'Button'))
    $memoryTab = Wait-For { Find-Control $win 'Memory tab' 'Button' } 10000
    Add-Row 'memory-tab-present' ($null -ne $memoryTab) 'Memory tab button present on the Process page'
    $boostGone = Wait-For { $null -eq (Find-Control $win 'PC boost' 'Text') } 3000
    Add-Row 'boost-card-hidden-off-home' ($null -ne $boostGone) 'PC boost card hidden after leaving Home'
    [void](Activate $memoryTab)
    $memoryHeading = Wait-For { Find-Control $win 'Memory Care' 'Text' } 8000
    Add-Row 'memory-panel-shown' ($null -ne $memoryHeading) 'Memory Care panel appears in the Memory tab'
    $available = Wait-For { Find-TextContaining $win '% used' } 20000
    Add-Row 'memory-loaded-real-snapshot' ($null -ne $available) ("available=" + $(if ($available) { $available.Current.Name } else { '' }))
    $installed = Find-TextContaining $win ' installed'
    Add-Row 'memory-total-present' ($null -ne $installed) ("total=" + $(if ($installed) { $installed.Current.Name } else { '' }))
    $committed = Find-TextContaining $win ' committed'
    Add-Row 'memory-commit-present' ($null -ne $committed) ("commit=" + $(if ($committed) { $committed.Current.Name } else { '' }))
    $pressure = Find-TextContaining $win 'Pressure Level:'
    Add-Row 'memory-pressure-present' ($null -ne $pressure) ("pressure=" + $(if ($pressure) { $pressure.Current.Name } else { '' }))
    $sysHeading = Find-Control $win 'System Memory' 'Text'
    $reliefHeading = Find-TextContaining $win 'Applications & Memory Relief'
    Add-Row 'memory-headings-present' (($null -ne $sysHeading) -and ($null -ne $reliefHeading)) 'System Memory and Applications & Memory Relief headings shown'
    $selectSafe = Find-Control $win 'Select Safe' 'Button'
    $clear = Find-Control $win 'Clear' 'Button'
    $closeSelected = Find-Control $win 'Close Selected' 'Button'
    $refreshButton = Find-Control $win 'Refresh' 'Button'
    $controls = ($null -ne $selectSafe) -and ($null -ne $clear) -and ($null -ne $closeSelected) -and ($null -ne $refreshButton)
    Add-Row 'memory-controls-present' $controls 'Select Safe, Clear, Close Selected and Refresh buttons present'
    $note = Find-TextContaining $win 'System and security processes are protected'
    Add-Row 'memory-protected-note-present' ($null -ne $note) 'Protected processes note shown'

    $items = List-Items $win 'Applications and memory relief'
    $itemCount = -1
    if ($null -ne $items) { $itemCount = $items.Count }
    Add-Row 'memory-rows-present' ($itemCount -gt 0) "memory rows=$itemCount"
    $named = $itemCount -gt 0
    if ($itemCount -gt 0) {
        foreach ($item in $items) {
            if (-not $item.Current.Name -or $item.Current.Name -notmatch 'working set') { $named = $false }
        }
    }
    Add-Row 'memory-rows-have-names' $named 'Every memory row name includes working set text'

    $boxes = Select-CheckBoxes $win
    Add-Row 'memory-selectable-checkboxes-present' ($boxes.Count -gt 0) ("selectable checkboxes=" + $boxes.Count)

    $closeEmpty = Find-Control $win 'Close Selected' 'Button'
    [void](Activate $closeEmpty)
    $emptyStatus = Wait-For { Find-TextContaining $win 'No eligible applications selected to close.' } 6000
    Add-Row 'close-without-selection-reports-none' ($null -ne $emptyStatus) 'Empty selection shows the oracle none status'

    [void](Activate (Find-Control $win 'Select Safe' 'Button'))
    $checked = Wait-For {
        $on = @()
        foreach ($box in (Select-CheckBoxes $win)) {
            if ((Toggle-State $box) -eq [System.Windows.Automation.ToggleState]::On) { $on += $box }
        }
        if ($on.Count -gt 0) { return ,$on } else { return $null }
    } 5000
    $checkedCount = 0
    if ($null -ne $checked) { $checkedCount = $checked.Count }
    Add-Row 'select-safe-ticks-eligible-rows' ($checkedCount -gt 0) "checked rows=$checkedCount"
    [void](Activate (Find-Control $win 'Clear' 'Button'))
    $cleared = Wait-For {
        foreach ($box in (Select-CheckBoxes $win)) {
            if ((Toggle-State $box) -eq [System.Windows.Automation.ToggleState]::On) { return $null }
        }
        return $true
    } 5000
    Add-Row 'clear-untickes-all-rows' ($null -ne $cleared) 'Clear leaves no row ticked'

    [void](Activate (Find-Control $win 'Select Safe' 'Button'))
    [void](Wait-For { Find-Control $win 'Close Selected' 'Button' } 3000)
    [void](Activate (Find-Control $win 'Close Selected' 'Button'))
    $confirmMessage = Wait-For { Find-TextContaining $win 'Are you sure you want to close' } 6000
    $confirmTitle = Wait-For { Find-Control $win 'Close Selected Applications' 'Text' } 3000
    Add-Row 'close-selected-asks-confirmation' (($null -ne $confirmMessage) -and ($null -ne $confirmTitle)) ("message=" + $(if ($confirmMessage) { $confirmMessage.Current.Name } else { '' }))
    $confirmCancel = Find-Control $win 'Cancel' 'Button'
    Add-Row 'memory-confirm-cancel-present' ($null -ne $confirmCancel) 'Cancel button present in the confirm bar'
    [void](Activate $confirmCancel)
    $cancelled = Wait-For { Find-TextContaining $win 'The selected applications were not closed.' } 6000
    $confirmGone = Wait-For { $null -eq (Find-TextContaining $win 'Are you sure you want to close') } 4000
    Add-Row 'memory-confirm-cancel-leaves-apps-open' (($null -ne $cancelled) -and ($null -ne $confirmGone)) 'Cancel reports the selected applications were not closed'

    [void](Activate (Find-Control $win 'Home' 'Button'))
    $memoryGone = Wait-For { $null -eq (Find-Control $win 'Memory Care' 'Text') } 4000
    Add-Row 'memory-panel-hidden-off-process-page' ($null -ne $memoryGone) 'Memory Care panel hidden after leaving the Process page'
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
