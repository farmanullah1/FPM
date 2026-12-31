# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R5-01 UIA probe for the FPM Rust shell Downloads page with isolated FPM_DATA_DIR.
    Verifies navigation, honest sidecar-unavailable message when fpm-downloads.exe is absent,
    Add panel open/validation/cancel, off-by-default sub-feature gate status, Browser integration
    card (6 browsers, missing fpm-nmhost.exe note, disabled Install), and zero unnamed visible
    focusables. Performs no network calls and launches no sidecar process.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r5-01-downloads-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellDownloadsWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellDownloadsWin32]::SetProcessDPIAware()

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
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat)) {
        if ($pat.Current.ExpandCollapseState -eq [System.Windows.Automation.ExpandCollapseState]::Collapsed) {
            $pat.Expand()
        } else {
            $pat.Collapse()
        }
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r5-01-' + [Guid]::NewGuid().ToString('N'))
$onDir = Join-Path $tempRoot 'on'
Write-Seed $onDir '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"tools.downloads":true}}'
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    $win = Start-Shell $onDir
    $nav = Wait-For { Find-Control $win 'Downloads' 'Button' } 6000
    Add-Row 'downloads-nav-present' ($null -ne $nav) 'Downloads rail button present'
    if ($nav) { [void](Activate $nav) }

    $refreshBtn = Wait-For { Find-Control $win 'Refresh download queue' 'Button' } 5000
    Add-Row 'refresh-button-present' ($null -ne $refreshBtn) 'Refresh queue button present'
    $restartPolicy = Wait-For { Find-TextContaining $win 'Restart policy: up to 5 retries' } 5000
    Add-Row 'restart-policy-present' ($null -ne $restartPolicy) 'Sidecar restart policy summary shown'
    $unavailable = Wait-For { Find-TextContaining $win 'The download engine is not in the application folder.' } 5000
    Add-Row 'honest-sidecar-missing-note' ($null -ne $unavailable) 'Honest missing fpm-downloads.exe message shown'
    Add-Row 'gates-summary-off-by-default' ($null -ne (Find-TextContaining $win 'Videos: Off')) 'Optional features default to Off'

    # Open Add panel and check controls + validation for empty URL.
    $addToggle = Find-Control $win 'Add download' 'Button'
    Add-Row 'add-toggle-present' ($null -ne $addToggle) 'Add download button present'
    if ($addToggle) { [void](Activate $addToggle) }
    $urlEdit = Wait-For { Find-Control $win 'Download URL' 'Edit' } 4000
    Add-Row 'add-url-input-present' ($null -ne $urlEdit) 'Download URL edit present'
    $folderEdit = Find-Control $win 'Download save folder' 'Edit'
    Add-Row 'add-folder-input-present' ($null -ne $folderEdit) 'Download save folder edit present'
    $queueBtn = Find-Control $win 'Queue download' 'Button'
    if ($queueBtn) { [void](Activate $queueBtn) }
    $validation = Wait-For { Find-TextContaining $win 'Enter the address of the file to download.' } 4000
    Add-Row 'add-empty-url-validation' ($null -ne $validation) 'Client-side validation reports empty URL'
    $cancelAdd = Find-Control $win 'Cancel add download' 'Button'
    if ($cancelAdd) { [void](Activate $cancelAdd) }

    # Open Browser integration card and verify all 6 browsers + missing host note.
    $intToggle = Find-Control $win 'Browser integration' 'Button'
    Add-Row 'integration-toggle-present' ($null -ne $intToggle) 'Browser integration button present'
    if ($intToggle) { [void](Activate $intToggle) }
    $hostMissing = Wait-For { Find-TextContaining $win 'fpm-nmhost.exe is not in the application folder' } 4000
    Add-Row 'nmhost-missing-note' ($null -ne $hostMissing) 'Honest missing fpm-nmhost.exe message shown'
    $installBtn = Find-Control $win 'Install browser integration' 'Button'
    Add-Row 'install-disabled-without-host' (($null -ne $installBtn) -and (-not $installBtn.Current.IsEnabled)) 'Install disabled when fpm-nmhost.exe is absent'
    foreach ($browser in @('Google Chrome', 'Microsoft Edge', 'Brave', 'Opera', 'Vivaldi', 'Firefox')) {
        Add-Row ("browser-" + ($browser.ToLower().Replace(' ', '-'))) ($null -ne (Find-TextContaining $win $browser)) "Browser row shown: $browser"
    }

    # Zero unnamed visible focusables.
    $focusCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::IsKeyboardFocusableProperty, $true)
    $unnamed = 0
    foreach ($el in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $focusCond)) {
        if ([string]::IsNullOrWhiteSpace($el.Current.Name)) {
            $b = $el.Current.BoundingRectangle
            if ($b.Width -gt 0 -and $b.Height -gt 0) { $unnamed++ }
        }
    }
    Add-Row 'zero-unnamed-focusables' ($unnamed -eq 0) "unnamed visible focusables: $unnamed"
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
