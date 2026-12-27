# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-05 UIA probe for the FPM Rust shell Home health score and health check cards with an
    isolated FPM_DATA_DIR. Runs the check, verifies seven stages, verdict, cards, report export,
    Space tick handoff to Storage cleanup, and the score refresh.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-05-health-uia.csv'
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

function Find-ButtonStartingWith($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.StartsWith($Prefix, [System.StringComparison]::Ordinal)) {
            return $el
        }
    }
    return $null
}

function Find-TextStartingWith($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.StartsWith($Prefix, [System.StringComparison]::Ordinal)) {
            return $el
        }
    }
    return $null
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
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-05-' + [Guid]::NewGuid().ToString('N'))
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

    Add-Row 'health-score-card-on-home' ($null -ne (Wait-For { Find-ByName $win 'Health score' } 6000)) 'Health score card heading present on Home'
    Add-Row 'health-check-card-on-home' ($null -ne (Wait-For { Find-ByName $win 'Health check' } 4000)) 'Health check card heading present on Home'
    Add-Row 'run-button-present' ($null -ne (Find-Control $win 'Run health check' 'Button')) 'Run health check button present'
    $optimize = Find-ButtonStartingWith $win 'Optimize now'
    Add-Row 'optimize-disabled-before-run' (($null -ne $optimize) -and (-not $optimize.Current.IsEnabled)) 'Optimize now button disabled before the first run'

    [void](Activate (Find-Control $win 'Refresh score' 'Button'))
    $scoreStatus = Wait-For { Find-TextContaining $win 'Health score refreshed.' } 15000
    Add-Row 'score-refresh-status' ($null -ne $scoreStatus) ("score status=" + $(if ($scoreStatus) { $scoreStatus.Current.Name } else { '' }))
    $factors = Find-ByName $win 'Health score factors'
    Add-Row 'score-factors-list' ($null -ne $factors) 'Health score factors list present'

    [void](Activate (Find-Control $win 'Run health check' 'Button'))
    $checked = Wait-For { Find-TextContaining $win 'Checked at ' } 60000
    Add-Row 'health-run-completed' ($null -ne $checked) ("status=" + $(if ($checked) { $checked.Current.Name } else { '' }))
    $checkedText = if ($checked) { $checked.Current.Name } else { '' }
    $answered = Wait-For { Find-TextContaining $win 'Checked 7 of 7 stages.' } 4000
    Add-Row 'health-run-all-stages' ($null -ne $answered) ("summary=" + $(if ($answered) { $answered.Current.Name } else { '' }))
    Add-Row 'stage-pc-present' (($null -ne (Find-TextContaining $win 'PC information')) -and ($null -ne (Find-TextContaining $win 'OS build, uptime, RAM, drives and thermal'))) 'PC information stage row present'
    Add-Row 'stage-network-unavailable' ($null -ne (Find-TextContaining $win 'Network diagnostics are not available in this build')) 'Network stage is honestly Unavailable'
    Add-Row 'stage-space-normal' ($null -ne (Find-TextContaining $win 'Read-only scan of safe and caution cleanup items')) 'Space cleanup stage row present'
    Add-Row 'stage-apps-normal' ($null -ne (Find-TextContaining $win 'Installed apps, sizes and rarely used candidates')) 'App review stage row present'
    Add-Row 'stage-usage-normal' ($null -ne (Find-TextContaining $win 'Recent items, jump lists and Run dialog history')) 'Usage traces stage row present'
    Add-Row 'stage-defaults-unavailable' ($null -ne (Find-TextContaining $win 'Restore page is not built in the Rust app yet')) 'Default settings stage is honestly Unavailable'
    Add-Row 'stage-startup-normal' ($null -ne (Find-TextContaining $win 'Enabled startup entries and their measured impact')) 'Startup stage row present'
    $verdict = Wait-For { Find-TextStartingWith $win 'Your PC is' } 4000
    if (-not $verdict) { $verdict = Find-TextContaining $win 'need attention' }
    Add-Row 'verdict-shown' ($null -ne $verdict) ("verdict=" + $(if ($verdict) { $verdict.Current.Name } else { '' }))
    Add-Row 'verdict-badge-shown' ($null -ne (Find-TextStartingWith $win 'Verdict: ')) 'Verdict badge word shown'
    Add-Row 'report-summary-shown' ($null -ne (Find-TextContaining $win 'Checked 7 of 7 stages.')) 'Report summary shown'
    Add-Row 'report-cards-list' ($null -ne (Find-ByName $win 'Health check result cards')) 'Health check result cards list present'
    Add-Row 'stages-list' ($null -ne (Find-ByName $win 'Health check stages')) 'Health check stages list present'

    [void](Activate (Find-Control $win 'Export report' 'Button'))
    $exportStatus = Wait-For { Find-TextContaining $win 'Health check report saved to' } 6000
    Add-Row 'export-status-shown' ($null -ne $exportStatus) ("export=" + $(if ($exportStatus) { $exportStatus.Current.Name } else { '' }))
    $exportsDir = Join-Path $dataDir 'exports'
    $exported = $null
    if (Test-Path $exportsDir) {
        $exported = Get-ChildItem -Path $exportsDir -Filter 'fpm-health-check-*.md' | Select-Object -First 1
    }
    Add-Row 'export-file-written' ($null -ne $exported) ("export file=" + $(if ($exported) { $exported.Name } else { 'none' }))
    $exportText = if ($exported) { Get-Content -Raw $exported.FullName } else { '' }
    Add-Row 'export-markdown-starts' ($exportText.StartsWith('# FPM health check')) 'Exported Markdown starts with the report heading'
    Add-Row 'export-markdown-masks-apps' ($exportText.Contains('Installed app count and sizes were read locally; names are not exported.')) 'Exported Markdown masks the Apps detail'

    $optimize = Find-ButtonStartingWith $win 'Optimize now'
    Add-Row 'optimize-enabled-after-run' (($null -ne $optimize) -and $optimize.Current.IsEnabled) ("optimize=" + $(if ($optimize) { $optimize.Current.Name } else { '' }))
    [void](Activate $optimize)
    $cleanupHeading = Wait-For { Find-Control $win 'Cleanup scan' 'Text' } 6000
    Add-Row 'optimize-navigates-storage' ($null -ne $cleanupHeading) 'Optimize now opens the Storage cleanup page'
    $applied = Wait-For { Find-TextContaining $win 'Health check selection applied:' } 30000
    Add-Row 'cleanup-applies-health-request' ($null -ne $applied) ("cleanup status=" + $(if ($applied) { $applied.Current.Name } else { '' }))

    [void](Activate (Find-Control $win 'Home' 'Button'))
    $backHome = Wait-For { Find-ByName $win 'Health check' } 5000
    Add-Row 'health-card-returns-home' ($null -ne $backHome) 'Health cards shown again on Home'
    $again = Find-Control $win 'Check again' 'Button'
    Add-Row 'check-again-button' ($null -ne $again) 'Run button renamed to Check again after a run'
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
