# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-01 UIA probe for the FPM Rust shell Process page with an isolated FPM_DATA_DIR:
    tabs, live refresh, summary, search empty/clear, Background rows and the graceful End
    refusal with the confirm bar cancelled ("Keep the app running"). The End task button is
    never clicked, so no process is terminated by the probe.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-01-process-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellProcessWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellProcessWin32]::SetProcessDPIAware()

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

function Find-TextContaining($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Prefix, [System.StringComparison]::Ordinal) -ge 0) {
            return $el
        }
    }
    return $null
}

function Find-ButtonContaining($Window, [string]$Text) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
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

function Stop-Child($Process) {
    try { if ($Process -and -not $Process.HasExited) { $Process.Kill() } } catch { }
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-01-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR
$child = $null

try {
    $win = Start-Shell $dataDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        $save = Find-Control $win 'Save choices' 'Button'
        [void](Activate $save)
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    $homeHeading = Find-Control $win 'Process' 'Text'
    Add-Row 'process-card-only-on-process-page' ($null -eq $homeHeading) 'Home does not show the Process card'

    $processNav = Find-Control $win 'Process' 'Button'
    Add-Row 'process-page-in-rail' ($null -ne $processNav) 'Process rail button present'
    [void](Activate $processNav)
    $heading = Wait-For { Find-Control $win 'Process' 'Text' } 4000
    Add-Row 'process-card-shown' ($null -ne $heading) 'Process card appears on the Process page'
    $subtitle = Find-TextContaining $win "End apps you don't need to free memory"
    Add-Row 'process-subtitle-present' ($null -ne $subtitle) 'Subtitle matches the oracle text'
    $tabsOk = ($null -ne (Find-Control $win 'Apps tab' 'Button')) -and ($null -ne (Find-Control $win 'Background tab' 'Button'))
    Add-Row 'process-tabs-present' $tabsOk 'Apps and Background tab buttons present'
    $refresh = Find-Control $win 'Refresh processes' 'Button'
    Add-Row 'refresh-button-present' (($null -ne $refresh) -and $refresh.Current.IsEnabled) 'Refresh processes button present and enabled'

    $summary = Wait-For {
        $el = Find-TextContaining $win ' in use'
        if ($el) { $el } else { $null }
    } 10000
    $summaryText = ''
    if ($summary) { $summaryText = $summary.Current.Name }
    Add-Row 'summary-loads-automatically' ($null -ne $summary -and $summaryText -match '^\d+ apps? . .* in use$') ("summary=" + $summaryText)
    $statusAfterLoad = Wait-For { Find-TextContaining $win 'Process list refreshed' } 5000
    Add-Row 'refresh-status-shown' ($null -ne $statusAfterLoad) 'Status says the process list refreshed'

    $apps = List-Items $win 'All running apps'
    $appsCount = -1
    if ($null -ne $apps) { $appsCount = $apps.Count }
    Add-Row 'apps-list-has-rows' ($appsCount -gt 0) "apps rows=$appsCount"
    $suggested = List-Items $win 'Suggested apps to end'
    $suggestedCount = -1
    if ($null -ne $suggested) { $suggestedCount = $suggested.Count }
    $suggestedOk = ($suggestedCount -gt 0) -and ($suggestedCount -le 8) -and ($suggestedCount -le $appsCount)
    Add-Row 'suggested-list-limited-to-eight' $suggestedOk "suggested=$suggestedCount apps=$appsCount"
    $endButton = Find-ButtonContaining $win 'End '
    Add-Row 'rows-have-end-buttons' ($null -ne $endButton) 'A row End button with an accessible name is present'
    $appsNamed = $true
    if ($appsCount -gt 0) {
        foreach ($item in $apps) {
            if (-not $item.Current.Name -or $item.Current.Name.IndexOf('PID ') -lt 0) { $appsNamed = $false }
        }
    }
    Add-Row 'rows-have-accessible-names' $appsNamed 'Every app row name includes its PID'

    $search = Find-Control $win 'Search processes' 'Edit'
    Add-Row 'search-box-present' ($null -ne $search) 'Search processes box present'
    [void](Set-Text $search 'zzzz-no-such-process')
    $emptyShown = Wait-For { Find-TextContaining $win 'No running app matches this search' } 4000
    $noEnd = Wait-For { $null -eq (Find-ButtonContaining $win 'End ') } 3000
    Add-Row 'search-empty-state' (($null -ne $emptyShown) -and ($null -ne $noEnd)) 'Empty state text shown and no End row button remains'
    $summaryKept = Find-TextContaining $win ' in use'
    $summaryKeptOk = ($null -ne $summaryKept) -and ($summaryKept.Current.Name -match ("^\d+ apps?"))
    Add-Row 'search-keeps-full-summary' $summaryKeptOk 'Summary still reports all running apps while filtered'
    [void](Set-Text $search '')
    $restored = Wait-For {
        $items = List-Items $win 'All running apps'
        if ($null -ne $items -and $items.Count -eq $appsCount) { $true } else { $null }
    } 4000
    Add-Row 'search-clear-restores-list' ($null -ne $restored) "restored rows=$appsCount"

    $sortControl = Find-Control $win 'Sort processes' 'ComboBox'
    Add-Row 'sort-control-present' ($null -ne $sortControl) 'Sort processes combo box present'

    $backgroundTab = Find-Control $win 'Background tab' 'Button'
    [void](Activate $backgroundTab)
    $backgroundNote = Wait-For { Find-TextContaining $win 'Processes running without a window' } 3000
    Add-Row 'background-tab-switches' ($null -ne $backgroundNote) 'Background tab explains windowless processes'
    $background = List-Items $win 'Background processes'
    $backgroundCount = -1
    if ($null -ne $background) { $backgroundCount = $background.Count }
    Add-Row 'background-list-present' ($backgroundCount -ge 0) "background rows=$backgroundCount"
    [void](Activate (Find-Control $win 'Apps tab' 'Button'))
    $appsBack = Wait-For { List-Items $win 'All running apps' } 3000
    Add-Row 'apps-tab-switches-back' ($null -ne $appsBack) 'Apps tab shows the apps list again'

    $child = Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile', '-WindowStyle', 'Hidden', '-Command', 'Start-Sleep -Seconds 120' -WindowStyle Hidden -PassThru
    $childAliveBefore = $null -ne (Get-Process -Id $child.Id -ErrorAction SilentlyContinue)
    Add-Row 'harmless-child-started' $childAliveBefore ("child pid=" + $child.Id)
    [void](Activate (Find-Control $win 'Refresh processes' 'Button'))
    [void](Wait-For { Find-TextContaining $win 'Process list refreshed' } 6000)
    [void](Set-Text $search 'powershell')
    [void](Wait-For {
        $items = List-Items $win 'All running apps'
        if ($null -ne $items -and $items.Count -ge 0) { $true } else { $null }
    } 3000)
    [void](Activate (Find-Control $win 'Background tab' 'Button'))
    $endPowerShell = Wait-For { Find-Control $win 'End powershell' 'Button' } 5000
    Add-Row 'background-powershell-listed' ($null -ne $endPowerShell) 'Hidden powershell row found in Background'
    if ($null -ne $endPowerShell) {
        [void](Activate $endPowerShell)
        $refusal = Wait-For { Find-TextContaining $win 'powershell has no window to close.' } 6000
        Add-Row 'end-refusal-explained' ($null -ne $refusal) 'End reports that powershell has no window to close'
        $prompt = Wait-For { Find-TextContaining $win 'is still running. Ending the task closes it without saving.' } 3000
        Add-Row 'confirm-bar-opens' ($null -ne $prompt) 'Second step prompt names the app and warns about unsaved work'
        $keep = Find-Control $win 'Keep the app running' 'Button'
        Add-Row 'keep-button-present' ($null -ne $keep) 'Keep the app running button present'
        [void](Activate $keep)
        $keptStatus = Wait-For { Find-TextContaining $win 'The app was left running.' } 3000
        Add-Row 'keep-clears-confirm' ($null -ne $keptStatus) 'Keep the app running reports the app was left running'
        $barGone = Wait-For { $null -eq (Find-TextContaining $win 'Ending the task closes it without saving.') } 3000
        Add-Row 'confirm-bar-closes' ($null -ne $barGone) 'Confirm bar is hidden after Keep'
        $stillAlive = $null -ne (Get-Process -Id $child.Id -ErrorAction SilentlyContinue)
        Add-Row 'child-process-still-alive' $stillAlive 'The hidden child process was not terminated'
    } else {
        Add-Row 'end-refusal-explained' $false 'powershell row missing'
        Add-Row 'confirm-bar-opens' $false 'powershell row missing'
        Add-Row 'keep-button-present' $false 'powershell row missing'
        Add-Row 'keep-clears-confirm' $false 'powershell row missing'
        Add-Row 'confirm-bar-closes' $false 'powershell row missing'
        Add-Row 'child-process-still-alive' $false 'powershell row missing'
    }
}
finally {
    Stop-Child $child
    try { if ($script:launched -and -not $script:launched.HasExited) { $script:launched.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
