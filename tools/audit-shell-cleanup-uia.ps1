# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R2-03 UIA probe for the FPM Rust shell Storage cleanup page with an isolated
    FPM_DATA_DIR: scan, approval gate, review sheet and a dry run on a real scan. The
    Delete action is never clicked, so the probe does not remove user files.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r2-03-cleanup-uia.csv',
    [int]$ScanTimeoutSeconds = 240
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellCleanupWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellCleanupWin32]::SetProcessDPIAware()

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

function Find-TextContaining($Window, [string]$Prefix, [string]$TypeName) {
    $type = [System.Windows.Automation.ControlType]::$TypeName
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Prefix, [System.StringComparison]::Ordinal) -ge 0) {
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

function Set-Text($Element, [string]$Text) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Text)
        return $true
    }
    return $false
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

function Stop-Shell($Process) {
    try { if ($Process -and -not $Process.HasExited) { $Process.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r2-02-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR
$proc = $null

try {
    $win = Start-Shell $dataDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        $save = Find-Control $win 'Save choices' 'Button'
        [void](Activate $save)
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    $cleanupHeadingHidden = $null -eq (Find-ByName $win 'Cleanup scan')
    Add-Row 'cleanup-card-only-on-storage' $cleanupHeadingHidden 'Home does not show the cleanup card'

    $storage = Find-Control $win 'Storage' 'Button'
    Add-Row 'storage-page-in-rail' ($null -ne $storage) 'Storage rail button present'
    [void](Activate $storage)
    $heading = Wait-For { Find-Control $win 'Cleanup scan' 'Text' } 4000
    Add-Row 'cleanup-card-shown' ($null -ne $heading) 'Cleanup scan card appears on Storage'
    $intro = Find-TextContaining $win 'Reads temporary files' 'Text'
    $introOk = ($null -ne $intro) -and $intro.Current.Name.Contains('does not delete anything') -and $intro.Current.Name.Contains('approve a plan')
    Add-Row 'cleanup-intro-explains-approval' $introOk 'Intro says the scan does not delete and approval is required'

    $scanButton = Find-Control $win 'Scan for cleanable files' 'Button'
    $buttonOk = ($null -ne $scanButton) -and $scanButton.Current.IsEnabled
    Add-Row 'scan-button-present-enabled' $buttonOk 'Scan button exists and is enabled'
    $statusBefore = Find-Control $win 'Not scanned yet' 'Text'
    Add-Row 'status-starts-empty' ($null -ne $statusBefore) 'Status says Not scanned yet before scanning'

    $reviewBefore = Find-ByName $win 'Approved plan'
    $deleteBefore = Find-Control $win 'Delete approved files' 'Button'
    Add-Row 'no-delete-before-approval' (($null -eq $reviewBefore) -and ($null -eq $deleteBefore)) 'Approved plan and Delete are hidden before approval'

    [void](Activate $scanButton)
    $started = Wait-For {
        $el = Find-TextContaining $win 'Scanning' 'Text'
        if ($el) { $el } else { Find-TextContaining $win 'Scan complete' 'Text' }
    } 4000
    Add-Row 'scan-starts-immediately' ($null -ne $started) 'Status changes to Scanning or completes right after the click'

    $done = Wait-For {
        $el = Find-TextContaining $win 'Scan complete' 'Text'
        if ($el) { $el } else { Find-TextContaining $win 'Unavailable' 'Text' }
    } ($ScanTimeoutSeconds * 1000)
    $status = ''
    if ($done) { $status = $done.Current.Name }
    $completed = $status.StartsWith('Scan complete', [System.StringComparison]::Ordinal)
    Add-Row 'scan-completes' $completed ("status=" + $status)

    $list = Find-ByName $win 'Cleanup scan results'
    $isList = ($null -ne $list) -and ($list.Current.ControlType -eq [System.Windows.Automation.ControlType]::List)
    Add-Row 'results-list-present' $isList 'Named results list present'
    $itemCount = -1
    if ($status -match '^Scan complete: (\d+) row') {
        $itemCount = [int]$Matches[1]
    } elseif ($status -match '^Scan complete: no cleanable') {
        $itemCount = 0
    }
    Add-Row 'status-reports-count' ($itemCount -ge 0) "parsed rows=$itemCount"
    if ($isList) {
        $listCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::ListItem)
        $items = $list.FindAll([System.Windows.Automation.TreeScope]::Children, $listCond)
        $actual = $items.Count
        Add-Row 'row-count-matches-status' ($actual -eq $itemCount) "list items=$actual status rows=$itemCount"
        $unnamed = 0
        foreach ($item in $items) {
            $n = $item.Current.Name
            if (-not $n -or $n.Trim().Length -lt 6) { $unnamed++ }
        }
        Add-Row 'rows-have-accessible-names' ($unnamed -eq 0) "unnamed rows=$unnamed"
    } else {
        Add-Row 'row-count-matches-status' $false 'results list missing'
        Add-Row 'rows-have-accessible-names' $false 'results list missing'
    }

    $scanAgain = Find-Control $win 'Scan for cleanable files' 'Button'
    Add-Row 'scan-button-enabled-again' (($null -ne $scanAgain) -and $scanAgain.Current.IsEnabled) 'Button is enabled after the scan'

    $command = Find-Control $win 'Approval command' 'Edit'
    Add-Row 'approval-command-present' ($null -ne $command) 'Approval command box present'
    [void](Set-Text $command 'nonsense')
    [void](Activate (Find-Control $win 'Approve plan' 'Button'))
    $bad = Wait-For { Find-TextContaining $win '"nonsense" is not one of the three approval commands' 'Text' } 3000
    Add-Row 'unknown-command-clarifies' ($null -ne $bad) 'Unknown command explains the three valid forms'

    $stepsList = Find-ByName $win 'Cleanup steps'
    $stepsCount = -1
    if ($null -ne $stepsList) {
        $stepsCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::ListItem)
        $stepsCount = $stepsList.FindAll([System.Windows.Automation.TreeScope]::Children, $stepsCond).Count
    }
    Add-Row 'five-step-header-present' ($stepsCount -eq 5) "steps=$stepsCount"
    $modeOneClick = Find-Control $win 'One-Click' 'Button'
    $modeCustom = Find-Control $win 'Custom' 'Button'
    Add-Row 'mode-chooser-present' (($null -ne $modeOneClick) -and ($null -ne $modeCustom)) 'One-Click and Custom mode buttons present'
    if ($itemCount -gt 0) {
        [void](Activate $modeCustom)
        $modeNote = Wait-For { Find-TextContaining $win '"Custom" ticked' 'Text' } 4000
        Add-Row 'mode-applies-and-explains' ($null -ne $modeNote) 'Custom mode reports how many rows it ticked'
        $sel = Wait-For { Find-TextContaining $win 'potential recovery' 'Text' } 3000
        Add-Row 'selection-summary-shown' ($null -ne $sel) 'Selection summary reports ticked count and size'

        [void](Set-Text $command 'only 1')
        [void](Activate (Find-Control $win 'Approve plan' 'Button'))
        $approved = Wait-For { Find-Control $win 'Approved plan' 'Text' } 4000
        Add-Row 'approval-shows-review' ($null -ne $approved) 'Approved plan heading appears after only 1'
        $headline = Find-TextContaining $win 'You are about to delete 1 item' 'Text'
        Add-Row 'review-headline-shows-count' ($null -ne $headline) 'Review headline names one item and its size'
        $tierNote = Find-TextContaining $win 'safety guard re-checks every path' 'Text'
        Add-Row 'review-tier-note-present' ($null -ne $tierNote) 'Review sheet states caution/opt-in counts and safety guard'
        $methodNote = Find-TextContaining $win 'Files are moved to FPM' 'Text'
        Add-Row 'review-method-note-present' ($null -ne $methodNote) 'Review sheet states the quarantine method'
        $reviewList = Find-ByName $win 'Approved plan rows'
        $reviewIsList = ($null -ne $reviewList) -and ($reviewList.Current.ControlType -eq [System.Windows.Automation.ControlType]::List)
        Add-Row 'review-list-present' $reviewIsList 'Named approved plan list present'
        $dryRun = Find-Control $win 'Dry run' 'Button'
        Add-Row 'dry-run-present-enabled' (($null -ne $dryRun) -and $dryRun.Current.IsEnabled) 'Dry run button is enabled after approval'
        [void](Activate $dryRun)
        $dry = Wait-For { Find-TextContaining $win 'Dry run:' 'Text' } 8000
        Add-Row 'dry-run-reports-no-change' ($null -ne $dry) 'Dry run summary starts with Dry run:'
        $freed = Find-TextContaining $win 'Space released:' 'Text'
        Add-Row 'report-freed-and-skipped-lines' ($null -ne $freed) 'Report shows the freed-space and skipped lines'
        $resultList = Find-ByName $win 'Cleanup result rows'
        $resultIsList = ($null -ne $resultList) -and ($resultList.Current.ControlType -eq [System.Windows.Automation.ControlType]::List)
        Add-Row 'dry-run-result-list' $resultIsList 'Named result list appears after the dry run'
        $driveLine = Find-TextContaining $win 'free ' 'Text'
        Add-Row 'report-drive-line-present' ($null -ne $driveLine) 'Report shows the measured or not-measured drive line'
    } else {
        Add-Row 'mode-applies-and-explains' $false 'scan found no rows to apply a mode'
        Add-Row 'selection-summary-shown' $false 'scan found no rows for a selection summary'
        Add-Row 'review-headline-shows-count' $false 'scan found no rows to approve'
        Add-Row 'review-tier-note-present' $false 'scan found no rows to approve'
        Add-Row 'review-method-note-present' $false 'scan found no rows to approve'
        Add-Row 'report-freed-and-skipped-lines' $false 'scan found no rows to approve'
        Add-Row 'report-drive-line-present' $false 'scan found no rows to approve'
        Add-Row 'approval-shows-review' $false 'scan found no rows to approve'
        Add-Row 'review-list-present' $false 'scan found no rows to approve'
        Add-Row 'dry-run-present-enabled' $false 'scan found no rows to approve'
        Add-Row 'dry-run-reports-no-change' $false 'scan found no rows to approve'
        Add-Row 'dry-run-result-list' $false 'scan found no rows to approve'
    }
}
finally {
    Stop-Shell $script:launched
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
