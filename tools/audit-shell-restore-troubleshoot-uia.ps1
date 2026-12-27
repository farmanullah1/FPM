# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-07 UIA probe for the FPM Rust shell Restore and Troubleshoot pages with an isolated
    FPM_DATA_DIR. Checks Default settings rows, restore points and the undo timeline tab,
    restore-point cancel and missing-helper paths, Troubleshoot category filtering, preview,
    cancel and read-only FPM readiness run. Does not open System Protection/Restore, start DNS
    flush, restart Explorer or run elevated helper commands.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-07-restore-troubleshoot-uia.csv'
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
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)))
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

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-07-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR

try {
    $win = Start-Shell $dataDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        [void](Activate (Find-Control $win 'Save choices' 'Button'))
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    [void](Activate (Find-Control $win 'Restore' 'Button'))
    $restored = Wait-For { Find-TextContaining $win 'Restore and recovery data refreshed.' } 10000
    Add-Row 'restore-card-loaded' ($null -ne $restored) 'Restore card refreshed with the isolated data folder'
    $summary = Find-TextContaining $win 'No default-setting drift from the accepted baseline.'
    Add-Row 'restore-default-summary' ($null -ne $summary) 'Default settings summary shown'
    $changed = Find-TextContaining $win 'No changed rows.'
    Add-Row 'restore-changed-text' ($null -ne $changed) 'Changed-rows text shown'
    $recommendation = Find-TextContaining $win 'Recommend restoring 0 items'
    Add-Row 'restore-recommendation' ($null -ne $recommendation) 'Recommendation text shown'
    $rowTitles = @('Default browser', 'PDF handler', 'Image handler', 'Mail handler',
        'Proxy', 'Startup entries', 'Hosts block', 'Explorer and taskbar')
    $foundRows = 0
    foreach ($title in $rowTitles) {
        if (Find-TextContaining $win $title) { $foundRows++ }
    }
    Add-Row 'restore-default-rows' ($foundRows -eq 8) ("rows=$foundRows/8")
    $applyButton = Find-Control $win 'Open Default apps' 'Button'
    Add-Row 'restore-row-action-disabled' (($null -ne $applyButton) -and (-not $applyButton.Current.IsEnabled)) 'Unavailable baseline action is disabled'
    $lastPoint = Find-TextContaining $win 'No restore point created through FPM.'
    Add-Row 'restore-last-point-text' ($null -ne $lastPoint) 'Last restore-point request text shown'
    $pointStatus = Find-TextContaining $win 'System Protection'
    Add-Row 'restore-point-status' ($null -ne $pointStatus) ("status=" + $(if ($pointStatus) { $pointStatus.Current.Name } else { '' }))

    [void](Activate (Find-Control $win 'Undo & recovery' 'Button'))
    $timelineFilter = Wait-For { Find-Control $win 'Restore timeline filter' 'ComboBox' } 4000
    Add-Row 'restore-timeline-tab' ($null -ne $timelineFilter) 'Undo and recovery tab shows the timeline filters'
    $dateFilter = Find-Control $win 'Restore timeline date filter' 'ComboBox'
    Add-Row 'restore-timeline-date-filter' ($null -ne $dateFilter) 'Timeline date filter shown'
    $timelineSummary = Find-TextContaining $win 'timeline entries match this filter.'
    Add-Row 'restore-timeline-empty-state' ($null -ne $timelineSummary) ("summary=" + $(if ($timelineSummary) { $timelineSummary.Current.Name } else { '' }))
    [void](Activate (Find-Control $win 'Default settings' 'Button'))
    $defaultsBack = Wait-For { Find-TextContaining $win 'No default-setting drift' } 4000
    Add-Row 'restore-tab-back' ($null -ne $defaultsBack) 'Default settings tab returns cleanly'

    [void](Activate (Find-Control $win 'Create restore point now' 'Button'))
    $confirmShown = Wait-For { Find-TextContaining $win 'Create a restore point?' } 4000
    Add-Row 'restore-create-confirm-shown' ($null -ne $confirmShown) 'Create restore point confirmation shown'
    [void](Activate (Find-Control $win 'Cancel' 'Button'))
    $cancelled = Wait-For { Find-TextContaining $win 'Cancelled before requesting a restore point.' } 4000
    Add-Row 'restore-create-cancel' ($null -ne $cancelled) 'Cancel shows the cancelled status'
    [void](Activate (Find-Control $win 'Create restore point now' 'Button'))
    [void](Wait-For { Find-TextContaining $win 'Create a restore point?' } 4000)
    [void](Activate (Find-Control $win 'Confirm' 'Button'))
    $failedPoint = Wait-For { Find-TextContaining $win 'Restore point request failed: The elevated helper is not available.' } 6000
    Add-Row 'restore-create-missing-helper' ($null -ne $failedPoint) ("status=" + $(if ($failedPoint) { $failedPoint.Current.Name } else { '' }))
    [void](Activate (Find-Control $win 'Refresh' 'Button'))
    $refreshed = Wait-For { Find-TextContaining $win 'Restore and recovery data refreshed.' } 6000
    Add-Row 'restore-refresh-button' ($null -ne $refreshed) 'Refresh reloads the Restore payload'

    [void](Activate (Find-Control $win 'Troubleshoot' 'Button'))
    $internetFixes = Wait-For { Find-Control $win 'Diagnose network' 'Button' } 8000
    Add-Row 'troubleshoot-internet-fixes' ($null -ne $internetFixes) 'Internet category lists Diagnose network by default'
    $flushFix = Find-Control $win 'Flush DNS' 'Button'
    Add-Row 'troubleshoot-flush-fix' ($null -ne $flushFix) 'Flush DNS fix listed'
    $statusHint = Find-TextContaining $win 'Choose a fix to see exactly what it will run.'
    Add-Row 'troubleshoot-status-hint' ($null -ne $statusHint) 'Initial Troubleshoot status hint shown'

    [void](Activate (Find-Control $win 'System files' 'Button'))
    $sfcFix = Wait-For { Find-Control $win 'Check system files' 'Button' } 5000
    Add-Row 'troubleshoot-category-filter' ($null -ne $sfcFix) 'System files category shows Check system files'
    [void](Activate (Find-Control $win 'FPM' 'Button'))
    $fpmFix = Wait-For { Find-Control $win 'Check FPM readiness' 'Button' } 5000
    Add-Row 'troubleshoot-fpm-category' ($null -ne $fpmFix) 'FPM category shows Check FPM readiness'
    [void](Activate $fpmFix)
    $preview = Wait-For { Find-TextContaining $win 'Run the read-only maintenance readiness check.' } 4000
    Add-Row 'troubleshoot-preview-shown' ($null -ne $preview) 'Fix preview and confirmation shown'
    $confirmRun = Find-Control $win 'Confirm and run' 'Button'
    Add-Row 'troubleshoot-confirm-button' ($null -ne $confirmRun) 'Confirm and run button shown'
    [void](Activate (Find-Control $win 'Cancel' 'Button'))
    $fixCancelled = Wait-For { Find-TextContaining $win 'Fix cancelled. Nothing was run.' } 4000
    Add-Row 'troubleshoot-cancel' ($null -ne $fixCancelled) 'Cancel shows the cancelled result'

    [void](Activate (Find-Control $win 'Check FPM readiness' 'Button'))
    [void](Wait-For { Find-Control $win 'Confirm and run' 'Button' } 4000)
    [void](Activate (Find-Control $win 'Confirm and run' 'Button'))
    $readiness = Wait-For { Find-TextContaining $win 'Readiness check: local app data' } 6000
    Add-Row 'troubleshoot-readiness-run' ($null -ne $readiness) ("result=" + $(if ($readiness) { $readiness.Current.Name } else { '' }))
    [void](Activate (Find-Control $win 'Refresh' 'Button'))
    $reset = Wait-For { Find-TextContaining $win 'Choose a fix to see exactly what it will run.' } 5000
    Add-Row 'troubleshoot-refresh' ($null -ne $reset) 'Refresh reloads the category and resets the hint'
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
