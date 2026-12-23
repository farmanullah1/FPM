# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-08 UIA probe for the FPM Rust shell with an isolated FPM_DATA_DIR:
    first-run chooser shown once and saved, hidden pages absent from the rail,
    Settings -> Features dependency confirmation (requirement on, dependents off),
    and an upgrading C# settings file that keeps every legacy choice without the chooser.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r1-08-shell-features-uia.csv',
    [int]$Height = 760
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellFeatWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][ShellFeatWin32]::SetProcessDPIAware()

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

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 120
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

function Toggle-Check($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        $pat.Toggle()
        return $true
    }
    return $false
}

function Get-Checked($Element) {
    if (-not $Element) { return $null }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        return ($pat.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On)
    }
    return $null
}

function Wait-Until([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        if (& $Probe) { return $true }
        Start-Sleep -Milliseconds 120
    }
    return $false
}

function Start-Shell([string]$DataDir) {
    $env:FPM_DATA_DIR = $DataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw "window FPM did not appear for $DataDir" }
    $ready = Wait-Until { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw "shell did not load for $DataDir" }
    return $win
}

function Stop-Shell($Process) {
    try { if ($Process -and -not $Process.HasExited) { $Process.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
}

function Open-Settings($Window) {
    $button = Find-Control $Window 'Settings' 'Button'
    [void](Activate $button)
    [void](Wait-Until { Find-Control $Window 'Deep clean' 'CheckBox' } 4000)
}

function Read-SettingsFile([string]$Dir) {
    $path = Join-Path $Dir 'settings.json'
    if (-not (Test-Path $path)) { return $null }
    return (Get-Content -Raw -Encoding UTF8 $path | ConvertFrom-Json)
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r1-08-' + [Guid]::NewGuid().ToString('N'))
$freshDir = Join-Path $tempRoot 'fresh'
$legacyDir = Join-Path $tempRoot 'legacy'
New-Item -ItemType Directory -Force $freshDir, $legacyDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR
$proc = $null

try {
    # 1. First run: chooser appears, Minimal hides optional pages, choices persist.
    $win = Start-Shell $freshDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    Add-Row 'first-run-chooser-shown' ($null -ne $chooser) 'fresh data dir shows the chooser'
    Add-Row 'debloat-hidden-before-choice' ($null -eq (Find-Control $win 'Windows extras' 'Button')) 'Recommended default hides Windows extras'
    $minimal = Find-Control $win 'Minimal' 'Button'
    [void](Activate $minimal)
    Start-Sleep -Milliseconds 250
    $save = Find-Control $win 'Save choices' 'Button'
    [void](Activate $save)
    $closed = Wait-Until { $null -eq (Find-ByName $win 'Choose your features') } 5000
    Add-Row 'chooser-closes-on-save' $closed 'Save choices closes the chooser'
    $railReady = Wait-Until { $null -ne (Find-Control $win 'Settings' 'Button') } 3000
    $processGone = $null -eq (Find-Control $win 'Process' 'Button')
    $feedbackGone = $null -eq (Find-Control $win 'Feedback' 'Button')
    Add-Row 'minimal-hides-optional-pages' ($railReady -and $processGone -and $feedbackGone) 'Process/Feedback absent from rail; Settings present'
    $saved = Wait-For { $s = Read-SettingsFile $freshDir; if ($s -and $s.FeatureChooserSeen -eq $true) { $s } } 4000
    $choiceCount = 0
    if ($saved -and $saved.FeatureChoices) { $choiceCount = @($saved.FeatureChoices.PSObject.Properties).Count }
    Add-Row 'chooser-marked-seen' ($null -ne $saved -and $saved.FeatureChooserSeen -eq $true) 'FeatureChooserSeen=true'
    Add-Row 'all-choices-saved' ($choiceCount -eq 64) "FeatureChoices count=$choiceCount"
    $deepOn = $saved -and $saved.FeatureChoices.'clean.deep' -eq $true
    $audioOn = $saved -and $saved.FeatureChoices.'protect.audio-guard' -eq $true
    Add-Row 'minimal-preset-values' ((-not $deepOn) -and (-not $audioOn)) 'clean.deep=false, protect.audio-guard=false'
    Open-Settings $win
    $deep = Find-Control $win 'Deep clean' 'CheckBox'
    Add-Row 'settings-features-card-shown' ($null -ne $deep) 'Settings page has Deep clean checkbox'
    Add-Row 'minimal-deep-clean-unchecked' ((Get-Checked $deep) -eq $false) 'Deep clean off after Minimal'
    [void](Toggle-Check $deep)
    $deepSaved = Wait-Until { $s = Read-SettingsFile $freshDir; $s -and $s.FeatureChoices.'clean.deep' -eq $true } 4000
    Add-Row 'settings-toggle-saves' $deepSaved 'Turning on Deep clean saves clean.deep=true'
    Stop-Shell $proc

    # 2. Second launch with same folder: chooser is not shown again and choices are kept.
    $win = Start-Shell $freshDir
    Start-Sleep -Milliseconds 900
    $chooserAgain = Find-ByName $win 'Choose your features'
    Add-Row 'chooser-shown-once' ($null -eq $chooserAgain) 'second launch has no chooser'
    Add-Row 'choice-kept-process-hidden' ($null -eq (Find-Control $win 'Process' 'Button')) 'Process stays hidden'
    Open-Settings $win
    $deepAgain = Find-Control $win 'Deep clean' 'CheckBox'
    Add-Row 'choice-kept-deep-clean' ((Get-Checked $deepAgain) -eq $true) 'Deep clean stays on'

    # 3. Enabling a feature whose requirement is off asks for confirmation.
    $catalog = Find-Control $win 'Update Windows extras lists' 'CheckBox'
    [void](Toggle-Check $catalog)
    $confirmTitle = Wait-For { Find-ByName $win 'Turn on Update Windows extras lists?' } 3000
    $confirmHasReq = $null -ne (Find-ByName $win 'Windows extras')
    Add-Row 'requirement-confirmation-shown' (($null -ne $confirmTitle) -and $confirmHasReq) 'dialog lists Windows extras'
    [void](Activate (Find-Control $win 'Cancel' 'Button'))
    $cancelled = Wait-Until { $null -eq (Find-ByName $win 'Turn on Update Windows extras lists?') } 2500
    $s1 = Read-SettingsFile $freshDir
    $catalogStillOff = $s1 -and $s1.FeatureChoices.'advanced.catalog-updates' -eq $false
    Add-Row 'requirement-cancel-keeps-off' ($cancelled -and $catalogStillOff) 'Cancel leaves both off'
    [void](Toggle-Check (Find-Control $win 'Update Windows extras lists' 'CheckBox'))
    [void](Wait-For { Find-ByName $win 'Turn on Update Windows extras lists?' } 3000)
    [void](Activate (Find-Control $win 'Turn on' 'Button'))
    $reqOn = Wait-Until { $s = Read-SettingsFile $freshDir; $s -and $s.FeatureChoices.'advanced.catalog-updates' -eq $true -and $s.FeatureChoices.'advanced.debloat-windows' -eq $true } 5000
    $debloatShown = Wait-Until { $null -ne (Find-Control $win 'Windows extras' 'Button') } 3000
    Add-Row 'requirement-confirm-enables-both' ($reqOn -and $debloatShown) 'Update Windows extras lists + Windows extras on; Windows extras page shown'

    # 4. Turning off a feature with enabled dependents asks and turns both off; page hides.
    $winDebloat = Find-Control $win 'Windows extras' 'CheckBox'
    [void](Toggle-Check $winDebloat)
    $offTitle = Wait-For { Find-ByName $win 'Turn off Windows extras?' } 3000
    $offHasDep = $null -ne (Find-ByName $win 'Update Windows extras lists')
    Add-Row 'dependent-confirmation-shown' (($null -ne $offTitle) -and $offHasDep) 'dialog lists Update Windows extras lists'
    [void](Activate (Find-Control $win 'Turn off' 'Button'))
    $offSaved = Wait-Until { $s = Read-SettingsFile $freshDir; $s -and $s.FeatureChoices.'advanced.debloat-windows' -eq $false -and $s.FeatureChoices.'advanced.catalog-updates' -eq $false -and $s.WindowsDebloatEnabled -eq $false } 5000
    $debloatHidden = Wait-Until { $null -eq (Find-Control $win 'Windows extras' 'Button') } 3000
    Add-Row 'dependent-confirm-turns-off-both' ($offSaved -and $debloatHidden) 'both off, legacy field false, Windows extras page hidden'
    Stop-Shell $proc

    # 5. Upgrading C# file: legacy choices kept, chooser never shown.
    $legacyJson = '{"SchemaVersion":1,"Theme":3,"WindowsDebloatEnabled":true,"AndroidDebloatEnabled":false,"AudioGuardEnabled":true,"UsageTrackingEnabled":false,"DownloadsVideosEnabled":true,"DownloadsTorrentsEnabled":false,"FeatureChooserSeen":false}'
    [System.IO.File]::WriteAllText((Join-Path $legacyDir 'settings.json'), $legacyJson, (New-Object System.Text.UTF8Encoding($false)))
    $win = Start-Shell $legacyDir
    Start-Sleep -Milliseconds 900
    $legacyChooser = Find-ByName $win 'Choose your features'
    Add-Row 'upgrade-no-chooser' ($null -eq $legacyChooser) 'existing C# settings.json skips the chooser'
    $hasDebloat = Wait-Until { $null -ne (Find-Control $win 'Windows extras' 'Button') } 3000
    $hasAudio = $null -ne (Find-Control $win 'Audio Guard' 'Button')
    $hasDownloads = $null -ne (Find-Control $win 'Downloads' 'Button')
    Add-Row 'upgrade-legacy-pages-shown' ($hasDebloat -and $hasAudio -and $hasDownloads) 'Windows extras, Audio Guard and Downloads pages visible'
    $hasProcess = $null -ne (Find-Control $win 'Process' 'Button')
    Add-Row 'upgrade-default-pages-shown' $hasProcess 'Process page visible from registry default'
    Open-Settings $win
    $legacyChecks = @(
        @{ Name = 'Windows extras'; Expected = $true },
        @{ Name = 'Audio guard'; Expected = $true },
        @{ Name = 'Video downloads'; Expected = $true },
        @{ Name = 'Downloads'; Expected = $true },
        @{ Name = 'Torrents'; Expected = $false }
    )
    $mismatch = @()
    foreach ($item in $legacyChecks) {
        $box = Find-Control $win $item.Name 'CheckBox'
        $state = Get-Checked $box
        if ($state -ne $item.Expected) { $mismatch += "$($item.Name)=$state" }
    }
    Add-Row 'upgrade-legacy-choices-shown' ($mismatch.Count -eq 0) ($mismatch -join ';')
    $dl = Find-Control $win 'Downloads' 'CheckBox'
    [void](Toggle-Check $dl)
    $dlTitle = Wait-For { Find-ByName $win 'Turn off Downloads?' } 3000
    $dlDeps = $null -ne (Find-ByName $win 'Video downloads')
    Add-Row 'upgrade-dependent-confirmation' (($null -ne $dlTitle) -and $dlDeps) 'turning off Downloads lists Video downloads'
    [void](Activate (Find-Control $win 'Turn off' 'Button'))
    $dlSaved = Wait-Until { $s = Read-SettingsFile $legacyDir; $s -and ($s.PSObject.Properties.Name -contains 'FeatureChoices') -and $s.FeatureChoices.'tools.downloads' -eq $false -and $s.FeatureChoices.'tools.downloads-videos' -eq $false -and $s.DownloadsVideosEnabled -eq $false } 5000
    $dlHidden = Wait-Until { $null -eq (Find-Control $win 'Downloads' 'Button') } 3000
    Add-Row 'upgrade-dependent-saved' ($dlSaved -and $dlHidden) 'Downloads and Video downloads off; Downloads page hidden'
    Stop-Shell $proc
}
catch {
    Add-Row 'probe-exception' $false $_.Exception.Message
    if ($proc) { Stop-Shell $proc }
}
finally {
    if ($null -eq $savedEnv) { Remove-Item Env:FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

[System.IO.File]::WriteAllLines($outPath, $rows)
Write-Output "TOTAL=$($rows.Count - 1) FAILED=$failed"
if ($failed -gt 0) { exit 1 }
