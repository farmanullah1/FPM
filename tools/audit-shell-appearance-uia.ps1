# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-09 UIA probe for the FPM Rust shell Appearance page with an isolated FPM_DATA_DIR:
    accent presets, custom accent contrast gate (Hard to read blocks the save), density,
    font scale, window defaults, theme mode and Reset to default.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r1-09-shell-appearance-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellAppWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellAppWin32]::SetProcessDPIAware()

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

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 120
    }
    return $null
}

function Wait-Until([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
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

function Set-EditValue($Element, [string]$Value) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Value)
        return $true
    }
    return $false
}

function Set-RangeValue($Element, [double]$Value) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.RangeValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Value)
        return $true
    }
    return $false
}

function Read-SettingsFile([string]$Dir) {
    $path = Join-Path $Dir 'settings.json'
    if (-not (Test-Path $path)) { return $null }
    try { return (Get-Content -Raw -Encoding UTF8 $path | ConvertFrom-Json) } catch { return $null }
}

function Get-Prop($Object, [string]$Name) {
    if ($null -eq $Object) { return $null }
    $prop = $Object.PSObject.Properties[$Name]
    if ($null -eq $prop) { return $null }
    return $prop.Value
}

function Wait-Setting([string]$Dir, [string]$Name, $Expected, [int]$TimeoutMs = 5000) {
    return (Wait-Until {
        $s = Read-SettingsFile $Dir
        if ($null -eq $s) { return $false }
        $actual = Get-Prop $s $Name
        if ($Expected -is [double] -or $Expected -is [int]) {
            if ($null -eq $actual) { return $false }
            return ([Math]::Abs([double]$actual - [double]$Expected) -lt 0.01)
        }
        return ($actual -eq $Expected)
    } $TimeoutMs)
}

$tempDir = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r1-09-' + [Guid]::NewGuid().ToString('N'))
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
    $cardReady = Wait-Until { Find-Control $win 'Ocean blue' 'Button' } 4000
    Add-Row 'appearance-card-shown' $cardReady 'Settings shows accent presets'

    $required = @(
        @{ Name = 'Solar gold'; Type = 'Button' },
        @{ Name = 'Ocean blue'; Type = 'Button' },
        @{ Name = 'Compact'; Type = 'Button' },
        @{ Name = 'Standard'; Type = 'Button' },
        @{ Name = 'Roomy'; Type = 'Button' },
        @{ Name = 'Custom accent colour'; Type = 'Edit' },
        @{ Name = 'Apply colour'; Type = 'Button' },
        @{ Name = 'Font scale'; Type = 'Slider' },
        @{ Name = 'Remember last window size and position'; Type = 'CheckBox' },
        @{ Name = 'Start maximised'; Type = 'CheckBox' },
        @{ Name = 'Save window defaults'; Type = 'Button' },
        @{ Name = 'Reset to default'; Type = 'Button' }
    )
    $missing = @()
    foreach ($item in $required) {
        if (-not (Find-Control $win $item.Name $item.Type)) { $missing += $item.Name }
    }
    foreach ($field in @(
        @{ Id = 'window-width'; Name = 'Window width' },
        @{ Id = 'window-height'; Name = 'Window height' },
        @{ Id = 'window-x'; Name = 'Window X position' },
        @{ Id = 'window-y'; Name = 'Window Y position' }
    )) {
        $el = Find-ById $win $field.Id
        if (-not $el -or $el.Current.Name -ne $field.Name) { $missing += $field.Name }
    }
    Add-Row 'appearance-controls-present' ($missing.Count -eq 0) ($missing -join '; ')

    $contrast = Wait-For { Find-TextPrefix $win 'Contrast ratio ' } 3000
    Add-Row 'default-contrast-shown' ($null -ne $contrast) $(if ($contrast) { $contrast.Current.Name } else { '' })

    [void](Activate (Find-Control $win 'Ocean blue' 'Button'))
    $oceanSaved = Wait-Setting $tempDir 'AccentColor' '#0078D4'
    Add-Row 'accent-preset-saves' $oceanSaved 'Ocean blue stores #0078D4'

    [void](Activate (Find-Control $win 'Roomy' 'Button'))
    $roomySaved = Wait-Setting $tempDir 'Density' 2
    Add-Row 'density-saves' $roomySaved 'Roomy stores Density 2'

    $slider = Find-Control $win 'Font scale' 'Slider'
    [void](Set-RangeValue $slider 125)
    $fontSaved = Wait-Setting $tempDir 'FontScalePercent' 125
    Add-Row 'font-scale-saves' $fontSaved 'Font scale 125 stores FontScalePercent 125'

    $custom = Find-Control $win 'Custom accent colour' 'Edit'
    [void](Set-EditValue $custom '#808080')
    [void](Activate (Find-Control $win 'Apply colour' 'Button'))
    $hardToRead = Wait-For { Find-TextPrefix $win 'Hard to read' } 4000
    $stillOcean = ((Get-Prop (Read-SettingsFile $tempDir) 'AccentColor') -eq '#0078D4')
    Add-Row 'failing-accent-blocked' (($null -ne $hardToRead) -and $stillOcean) $(if ($hardToRead) { $hardToRead.Current.Name } else { 'no message' })

    [void](Set-EditValue (Find-Control $win 'Custom accent colour' 'Edit') '#005A9E')
    [void](Activate (Find-Control $win 'Apply colour' 'Button'))
    $customSaved = Wait-Setting $tempDir 'AccentColor' '#005A9E'
    Add-Row 'passing-custom-accent-saves' $customSaved '#005A9E saved after the gate passes'

    [void](Set-EditValue (Find-ById $win 'window-width') '1000')
    [void](Set-EditValue (Find-ById $win 'window-height') '700')
    [void](Set-EditValue (Find-ById $win 'window-x') '20')
    [void](Set-EditValue (Find-ById $win 'window-y') '30')
    [void](Activate (Find-Control $win 'Save window defaults' 'Button'))
    $sizeSaved = Wait-Setting $tempDir 'MainWindowWidth' 1000.0
    $heightSaved = Wait-Setting $tempDir 'MainWindowHeight' 700.0
    $xSaved = Wait-Setting $tempDir 'MainWindowLeft' 20.0
    $ySaved = Wait-Setting $tempDir 'MainWindowTop' 30.0
    $rememberSaved = Wait-Setting $tempDir 'RememberWindowPosition' $true
    Add-Row 'window-defaults-save' ($sizeSaved -and $heightSaved -and $xSaved -and $ySaved -and $rememberSaved) '1000x700 at 20,30; remember true'

    [void](Activate (Find-Control $win 'Dark' 'Button'))
    $darkSaved = Wait-Setting $tempDir 'Theme' 2
    Add-Row 'theme-mode-saves' $darkSaved 'Dark stores Theme 2'

    [void](Activate (Find-Control $win 'Reset to default' 'Button'))
    $resetOk = Wait-Until {
        $s = Read-SettingsFile $tempDir
        if ($null -eq $s) { return $false }
        return ((Get-Prop $s 'Theme') -eq 3) -and ((Get-Prop $s 'AccentColor') -eq '#F5A300') -and
            ((Get-Prop $s 'Density') -eq 0) -and ((Get-Prop $s 'FontScalePercent') -eq 100) -and
            ((Get-Prop $s 'MainWindowWidth') -eq 1100) -and ((Get-Prop $s 'MainWindowHeight') -eq 720) -and
            ($null -eq (Get-Prop $s 'MainWindowLeft')) -and ($null -eq (Get-Prop $s 'MainWindowTop'))
    } 5000
    Add-Row 'reset-to-default' $resetOk 'Theme 3, gold accent, standard, 100%, 1100x720 centered'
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
