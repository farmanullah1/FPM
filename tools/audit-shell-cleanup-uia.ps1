# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R2-02 UIA probe for the FPM Rust shell Storage clean scan with an isolated
    FPM_DATA_DIR: the cleanup card appears on Storage, the scan button runs a read-only
    scan, results or the honest empty message appear with names, and no delete action
    is offered because removal is not built in the Rust app yet.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r2-02-cleanup-uia.csv',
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
        if ($name -and $name.StartsWith($Prefix, [System.StringComparison]::Ordinal)) {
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
    $introOk = ($null -ne $intro) -and $intro.Current.Name.Contains('does not delete anything')
    Add-Row 'cleanup-intro-says-read-only' $introOk 'Intro says the scan does not delete and removal is not built'

    $scanButton = Find-Control $win 'Scan for cleanable files' 'Button'
    $buttonOk = ($null -ne $scanButton) -and $scanButton.Current.IsEnabled
    Add-Row 'scan-button-present-enabled' $buttonOk 'Scan button exists and is enabled'
    $statusBefore = Find-Control $win 'Not scanned yet' 'Text'
    Add-Row 'status-starts-empty' ($null -ne $statusBefore) 'Status says Not scanned yet before scanning'

    $deleteButton = Find-Control $win 'Delete' 'Button'
    $removeButton = Find-Control $win 'Remove' 'Button'
    Add-Row 'no-delete-action' (($null -eq $deleteButton) -and ($null -eq $removeButton)) 'No Delete or Remove button is offered'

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
}
finally {
    Stop-Shell $script:launched
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
