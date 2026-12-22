# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-10 UIA probe for the FPM Rust shell Language card with an isolated FPM_DATA_DIR:
    wave-1 language buttons, live switch, draft labels, RTL mirroring, persistence across a
    relaunch, and return to English.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r1-10-shell-language-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellLanguageWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellLanguageWin32]::SetProcessDPIAware()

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

function Find-ById($Window, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextPrefix($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -like ($Prefix + '*')) { return $el }
        } catch { }
    }
    return $null
}

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 120
    }
    return $null
}

function Wait-Until([scriptblock]$Probe, [int]$TimeoutMs = 6000) {
    return [bool](Wait-For $Probe $TimeoutMs)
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

function Read-SettingsFile([string]$Dir) {
    $path = Join-Path $Dir 'settings.json'
    if (-not (Test-Path $path)) { return $null }
    try { return (Get-Content -Raw -Encoding UTF8 $path | ConvertFrom-Json) } catch { return $null }
}

function Wait-Setting([string]$Dir, [string]$Name, $Expected, [int]$TimeoutMs = 6000) {
    return (Wait-Until {
        $s = Read-SettingsFile $Dir
        if ($null -eq $s) { return $false }
        $prop = $s.PSObject.Properties[$Name]
        return ($null -ne $prop -and $prop.Value -eq $Expected)
    } $TimeoutMs)
}

function Get-PageTitle($Window) {
    $el = Find-ById $Window 'page-title'
    if ($el) { return $el.Current.Name }
    return ''
}

function Test-RailMirrored($Window, [bool]$ExpectedRtl) {
    $rail = Find-ById $Window 'rail'
    if (-not $rail) { return $false }
    $windowRect = $Window.Current.BoundingRectangle
    $railRect = $rail.Current.BoundingRectangle
    $mid = $windowRect.Left + ($windowRect.Width / 2)
    $railCentre = $railRect.Left + ($railRect.Width / 2)
    if ($ExpectedRtl) { return ($railCentre -gt $mid) }
    return ($railCentre -lt $mid)
}

$tempDir = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r1-10-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $tempDir | Out-Null
[System.IO.File]::WriteAllText((Join-Path $tempDir 'settings.json'), '{"SchemaVersion":1}', (New-Object System.Text.UTF8Encoding($false)))
$savedEnv = $env:FPM_DATA_DIR
$proc = $null

try {
    $env:FPM_DATA_DIR = $tempDir
    $proc = Start-Process -FilePath $exe -PassThru
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not appear' }
    $ready = Wait-Until { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw 'shell did not load' }
    [void](Activate (Find-Control $win 'Settings' 'Button'))
    $cardReady = Wait-Until { Find-Control $win 'Urdu' 'Button' } 5000
    Add-Row 'language-card-shown' $cardReady 'Settings shows English, Urdu, Hindi and Sindhi'

    $required = @('English', 'Urdu', 'Hindi', 'Sindhi')
    $missing = @()
    foreach ($name in $required) {
        if (-not (Find-Control $win $name 'Button')) { $missing += $name }
    }
    Add-Row 'wave-one-language-buttons' ($missing.Count -eq 0) ($missing -join '; ')

    $status = Find-ById $win 'language-status'
    Add-Row 'english-status-approved' ($null -ne $status -and $status.Current.Name -like 'Current language: English (Approved)*') $(if ($status) { $status.Current.Name } else { '' })

    [void](Activate (Find-Control $win 'Urdu' 'Button'))
    $urduTitle = Wait-Until { (Get-PageTitle $win) -eq 'ترتیبات' } 5000
    Add-Row 'urdu-live-switch' $urduTitle (Get-PageTitle $win)
    Add-Row 'urdu-persists' (Wait-Setting $tempDir 'Language' 'ur') 'settings Language = ur'
    $urduBanner = Wait-For { Find-TextPrefix $win 'مسودہ ترجمہ —' } 4000
    Add-Row 'urdu-draft-labelled' ($null -ne $urduBanner) $(if ($urduBanner) { $urduBanner.Current.Name } else { 'no banner' })
    $urduStatus = Find-ById $win 'language-status'
    Add-Row 'urdu-status-draft' ($null -ne $urduStatus -and $urduStatus.Current.Name -like 'موجودہ زبان:*مسودہ ترجمہ*') $(if ($urduStatus) { $urduStatus.Current.Name } else { '' })
    $urduRail = Wait-Until { Test-RailMirrored $win $true } 4000
    Add-Row 'urdu-rail-mirrored-right' $urduRail 'rail is on the right half'
    Add-Row 'urdu-controls-present' (($null -ne (Find-ById $win 'back')) -and ($null -ne (Find-Control $win 'English' 'Button'))) 'title bar and language buttons still present'

    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    $proc = Start-Process -FilePath $exe -PassThru
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not reappear' }
    $reloaded = Wait-Until { (Get-PageTitle $win) -eq 'ہوم' } 8000
    Add-Row 'urdu-restored-on-relaunch' $reloaded (Get-PageTitle $win)
    Add-Row 'restored-language-setting' ((Read-SettingsFile $tempDir).Language -eq 'ur') 'settings Language still ur'
    $restoredRail = Wait-Until { Test-RailMirrored $win $true } 4000
    Add-Row 'restored-rtl' $restoredRail 'rail stays on the right after relaunch'
    [void](Activate (Find-Control $win 'ترتیبات' 'Button'))
    [void](Wait-Until { $null -ne (Find-Control $win 'Hindi' 'Button') } 5000)

    [void](Activate (Find-Control $win 'Hindi' 'Button'))
    $hindiTitle = Wait-Until { (Get-PageTitle $win) -eq 'सेटिंग्स' } 5000
    Add-Row 'hindi-live-switch' $hindiTitle (Get-PageTitle $win)
    Add-Row 'hindi-persists' (Wait-Setting $tempDir 'Language' 'hi') 'settings Language = hi'
    $hindiBanner = Wait-For { Find-TextPrefix $win 'मसौदा अनुवाद —' } 4000
    Add-Row 'hindi-draft-labelled' ($null -ne $hindiBanner) $(if ($hindiBanner) { $hindiBanner.Current.Name } else { 'no banner' })
    $hindiLtr = Wait-Until { Test-RailMirrored $win $false } 4000
    Add-Row 'hindi-rail-ltr' $hindiLtr 'rail is on the left half'

    [void](Activate (Find-Control $win 'Sindhi' 'Button'))
    $sindhiTitle = Wait-Until { (Get-PageTitle $win) -eq 'سيٽنگون' } 5000
    Add-Row 'sindhi-live-switch' $sindhiTitle (Get-PageTitle $win)
    Add-Row 'sindhi-persists' (Wait-Setting $tempDir 'Language' 'sd') 'settings Language = sd'
    $sindhiBanner = Wait-For { Find-TextPrefix $win 'مسودو ترجمو —' } 4000
    Add-Row 'sindhi-draft-labelled' ($null -ne $sindhiBanner) $(if ($sindhiBanner) { $sindhiBanner.Current.Name } else { 'no banner' })
    $sindhiRtl = Wait-Until { Test-RailMirrored $win $true } 4000
    Add-Row 'sindhi-rail-mirrored-right' $sindhiRtl 'rail is on the right half'

    [void](Activate (Find-Control $win 'English' 'Button'))
    $englishTitle = Wait-Until { (Get-PageTitle $win) -eq 'Settings' } 5000
    Add-Row 'english-live-switch-back' $englishTitle (Get-PageTitle $win)
    Add-Row 'english-persists' (Wait-Setting $tempDir 'Language' 'en') 'settings Language = en'
    $englishLtr = Wait-Until { Test-RailMirrored $win $false } 4000
    $bannerGone = ($null -eq (Find-TextPrefix $win 'Draft translation —'))
    Add-Row 'english-no-draft-banner' ($englishLtr -and $bannerGone) 'LTR and no draft banner'
    $finalStatus = Find-ById $win 'language-status'
    Add-Row 'english-status-restored' ($null -ne $finalStatus -and $finalStatus.Current.Name -like 'Current language: English (Approved)*') $(if ($finalStatus) { $finalStatus.Current.Name } else { '' })
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
}
catch {
    Add-Row 'probe-exception' $false $_.Exception.Message
}
finally {
    if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    if ($null -eq $savedEnv) { Remove-Item Env:FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Start-Sleep -Milliseconds 300
    Remove-Item -Recurse -Force $tempDir -ErrorAction SilentlyContinue
}

[System.IO.File]::WriteAllLines($outPath, $rows)
Write-Output "TOTAL=$($rows.Count - 1) FAILED=$failed"
if ($failed -gt 0) { exit 1 }
