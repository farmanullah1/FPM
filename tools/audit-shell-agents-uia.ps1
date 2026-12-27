# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-08 UIA probe for the FPM Rust shell Agents page with an isolated FPM_DATA_DIR.
    Checks catalog discovery, Sandbox guidance and disabled sandbox action on Windows Home,
    cache budget text, footprint sections and Markdown export into the isolated data folder.
    Does not click Open Windows Features, Sandbox folder, Run in sandbox, Enable Sandbox,
    Clean temporary files or Export of a non-isolated folder.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-08-agents-uia.csv'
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-08-' + [Guid]::NewGuid().ToString('N'))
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

    [void](Activate (Find-Control $win 'Agents' 'Button'))
    $loaded = Wait-For {
        $a = Find-TextContaining $win 'Measured '
        if ($a) { return $a }
        return Find-TextContaining $win 'No supported AI agent or IDE install was detected'
    } 12000
    Add-Row 'agents-card-loaded' ($null -ne $loaded) ("status=" + $(if ($loaded) { $loaded.Current.Name } else { '' }))
    $heading = Find-TextContaining $win 'Agent management'
    Add-Row 'agents-heading' ($null -ne $heading) 'Agent management heading shown'
    $sandboxStatus = Find-TextContaining $win 'Not available on Windows Home'
    if (-not $sandboxStatus) { $sandboxStatus = Find-TextContaining $win 'Windows Sandbox is available' }
    if (-not $sandboxStatus) { $sandboxStatus = Find-TextContaining $win 'Windows Sandbox feature is off' }
    Add-Row 'agents-sandbox-status' ($null -ne $sandboxStatus) ("status=" + $(if ($sandboxStatus) { $sandboxStatus.Current.Name } else { '' }))
    $sandboxReason = Find-TextContaining $win 'Windows Sandbox is not available on Windows Home'
    if (-not $sandboxReason) { $sandboxReason = Find-TextContaining $win 'Windows Sandbox is supported by this edition' }
    if (-not $sandboxReason) { $sandboxReason = Find-TextContaining $win 'Windows Sandbox is enabled' }
    Add-Row 'agents-sandbox-reason' ($null -ne $sandboxReason) 'Sandbox reason shown'
    $sandboxGuidance = Find-TextContaining $win 'disposable virtual machine'
    if (-not $sandboxGuidance) { $sandboxGuidance = Find-TextContaining $win 'optional feature' }
    Add-Row 'agents-sandbox-guidance' ($null -ne $sandboxGuidance) 'Sandbox guidance shown'
    $sandboxOptions = Find-TextContaining $win 'Host folders read-only'
    Add-Row 'agents-sandbox-options' ($null -ne $sandboxOptions) 'Default sandbox options note shown'
    $edition = Find-TextContaining $win 'Windows edition:'
    Add-Row 'agents-edition' ($null -ne $edition) ("edition=" + $(if ($edition) { $edition.Current.Name } else { '' }))
    $create = Find-Control $win 'Create sandbox and deploy' 'Button'
    if (-not $create) { $create = Find-Control $win 'Windows Sandbox unavailable' 'Button' }
    Add-Row 'agents-sandbox-action' ($null -ne $create) 'Sandbox action button shown'
    if ($create) {
        $isHome = ($null -ne $sandboxStatus) -and ($sandboxStatus.Current.Name -like '*Home*')
        Add-Row 'agents-sandbox-action-state' ((-not $isHome) -or (-not $create.Current.IsEnabled)) 'Sandbox action disabled when unavailable on Home'
    }
    $openFeatures = Find-Control $win 'Open Windows Features' 'Button'
    Add-Row 'agents-open-features' ($null -ne $openFeatures) 'Open Windows Features button shown when unavailable'
    $folder = Find-Control $win 'Sandbox folder' 'Button'
    Add-Row 'agents-sandbox-folder' ($null -ne $folder) 'Sandbox folder button shown'
    $restart = Find-TextContaining $win 'Restart Windows after enabling the optional feature.'
    Add-Row 'agents-restart-note' ($null -ne $restart) 'Restart note shown'
    $budgetLabel = Find-TextContaining $win 'Temporary files budget (GB)'
    Add-Row 'agents-budget-label' ($null -ne $budgetLabel) 'Budget label shown'
    $budget = Find-Control $win 'Space for agent temporary files in gigabytes' 'ComboBox'
    Add-Row 'agents-budget-select' ($null -ne $budget) 'Budget selector shown'
    $budgetText = Find-TextContaining $win 'Cache budget:'
    Add-Row 'agents-cache-budget-text' ($null -ne $budgetText) ("text=" + $(if ($budgetText) { $budgetText.Current.Name } else { '' }))
    $alert = Find-TextContaining $win 'Within the recommendation-only budget.'
    if (-not $alert) { $alert = Find-TextContaining $win 'Recommendation only:' }
    Add-Row 'agents-cache-alert' ($null -ne $alert) ("alert=" + $(if ($alert) { $alert.Current.Name } else { '' }))

    $empty = Find-TextContaining $win 'No supported agents detected'
    if ($empty) {
        Add-Row 'agents-empty-state' $true 'Empty measurement shown without fake rows'
        $refreshEmpty = Find-Control $win 'Refresh discovery' 'Button'
        Add-Row 'agents-empty-refresh' ($null -ne $refreshEmpty) 'Empty state offers Refresh discovery'
    } else {
        $runButtons = Find-TextContaining $win 'Temporary files:'
        Add-Row 'agents-installed-rows' ($null -ne $runButtons) 'Installed agent rows with measured cache/startup text shown'
        $runLabel = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants,
            (New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Button)))
        $pause = $null
        foreach ($b in $runLabel) {
            if ($b.Current.Name -like 'Run * in Windows Sandbox') { $pause = $b; break }
        }
        if ($pause) {
            $isHome = ($null -ne $sandboxStatus) -and ($sandboxStatus.Current.Name -like '*Home*')
            Add-Row 'agents-run-sandbox-disabled' ((-not $isHome) -or (-not $pause.Current.IsEnabled)) 'Run in sandbox disabled when sandbox unavailable'
        } else {
            Add-Row 'agents-run-sandbox-disabled' $true 'No installed agent row to run'
        }
    }

    $footprintHeading = Find-TextContaining $win 'Agent footprint report'
    Add-Row 'agents-footprint-heading' ($null -ne $footprintHeading) 'Footprint report section shown'
    $footprintNote = Find-TextContaining $win 'Read-only: startup entries, scheduled tasks, folder sizes and listening-port ownership.'
    Add-Row 'agents-footprint-note' ($null -ne $footprintNote) 'Footprint privacy/read-only note shown'
    $footprintSummary = Find-TextContaining $win 'startup item(s)'
    if (-not $footprintSummary) { $footprintSummary = Find-TextContaining $win 'No agent footprint was measured.' }
    Add-Row 'agents-footprint-summary' ($null -ne $footprintSummary) ("summary=" + $(if ($footprintSummary) { $footprintSummary.Current.Name } else { '' }))
    $privacyNote = Find-TextContaining $win 'Folder sizes come from enumeration; no file name, configuration value or chat content is read or exported.'
    Add-Row 'agents-privacy-note' ($null -ne $privacyNote) 'Read-only folder-size note shown'
    $portsHeading = Find-TextContaining $win 'Local listening ports owned by agent processes'
    Add-Row 'agents-ports-heading' ($null -ne $portsHeading) 'Listening ports section shown'
    $foldersHeading = Find-TextContaining $win 'Folders they write to (sizes only)'
    Add-Row 'agents-folders-heading' ($null -ne $foldersHeading) 'Folders section shown'
    $startupHeading = Find-TextContaining $win 'Starts with Windows'
    Add-Row 'agents-startup-heading' ($null -ne $startupHeading) 'Startup section shown'

    $export = Find-Control $win 'Export redacted Markdown' 'Button'
    Add-Row 'agents-export-button' ($null -ne $export) 'Export button shown'
    if ($export -and $export.Current.IsEnabled) {
        [void](Activate $export)
        $exported = Wait-For { Find-TextContaining $win 'Redacted Markdown report written to ' } 6000
        Add-Row 'agents-export-status' ($null -ne $exported) ("status=" + $(if ($exported) { $exported.Current.Name } else { '' }))
        $files = @(Get-ChildItem -Path $dataDir -Filter 'agent-footprint-*.md' -File -ErrorAction SilentlyContinue)
        Add-Row 'agents-export-file' ($files.Count -ge 1) ("files=" + $files.Count)
        if ($files.Count -ge 1) {
            $text = Get-Content -Raw -Path $files[0].FullName
            $hasTitle = $text.Contains('# Agent footprint report')
            $hasPrivacy = $text.Contains('never reads configuration files, tokens')
            $hasTable = $text.Contains('| Name | Kind | Version | Running | Cache | Startup |')
            Add-Row 'agents-export-redacted-report' ($hasTitle -and $hasPrivacy -and $hasTable) 'Report title, table and privacy line present in isolated export'
        }
    } else {
        Add-Row 'agents-export-status' $true 'No measured footprint; export disabled'
    }

    [void](Activate (Find-Control $win 'Refresh' 'Button'))
    $refreshed = Wait-For {
        $a = Find-TextContaining $win 'Measured '
        if ($a) { return $a }
        return Find-TextContaining $win 'No supported AI agent or IDE install was detected'
    } 10000
    Add-Row 'agents-refresh' ($null -ne $refreshed) 'Refresh reloads discovery with the isolated data folder'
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
