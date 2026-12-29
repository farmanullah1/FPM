# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R4-02 UIA probe for the FPM Rust shell Audio Guard page with an isolated FPM_DATA_DIR.
    Checks feature gating, the off state, feature enable, watching, pause/resume, refresh and
    the safe restore/undo controls. It never clicks Mute now, so no audio hardware is changed.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r4-02-audio-guard-uia.csv'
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
        Start-Sleep -Milliseconds 200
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

function Toggle-Checkbox($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        $pat.Toggle()
        return $true
    }
    return $false
}

function Wait-Setting([string]$DataDir, [string]$Pattern, [int]$TimeoutMs = 10000) {
    return Wait-For {
        $file = Join-Path $DataDir 'settings.json'
        if (Test-Path $file) {
            $text = Get-Content -Raw -Path $file
            if ($text -match $Pattern) { return $true }
        }
        return $false
    } $TimeoutMs
}

function Wait-State($Window, [string]$Label, [int]$TimeoutMs = 12000) {
    return Wait-For {
        $el = Find-Control $Window $Label 'Text'
        if (-not $el) { $el = Find-ByName $Window $Label }
        return $el
    } $TimeoutMs
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r4-01-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$seed = '{"SchemaVersion":1,"FeatureChooserSeen":true,"FeatureChoices":{"protect.audio-guard":true},"AudioGuardEnabled":false}'
[System.IO.File]::WriteAllText((Join-Path $dataDir 'settings.json'), $seed, (New-Object System.Text.UTF8Encoding($false)))
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    $env:FPM_DATA_DIR = $dataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not appear' }
    $ready = Wait-For { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw 'shell did not load' }

    $nav = Wait-For { Find-Control $win 'Audio Guard' 'Button' } 6000
    Add-Row 'audio-guard-nav-visible' ($null -ne $nav) 'Audio Guard page shown when feature is on'
    if (-not $nav) { throw 'Audio Guard navigation button not found' }
    [void](Activate $nav)
    $off = Wait-State $win 'Off' 8000
    Add-Row 'audio-guard-off-state' ($null -ne $off) 'Page starts Off with AudioGuardEnabled false'
    $offDetail = Find-TextContaining $win 'Audio Guard is off. Choose Settings'
    Add-Row 'audio-guard-off-detail' ($null -ne $offDetail) 'Honest off explanation shown'
    $unavailable = Find-TextContaining $win 'Unavailable'
    Add-Row 'audio-guard-unavailable-reason' ($null -ne $unavailable) 'Unavailable reason shown while off'
    $pause = Find-Control $win 'Pause until restart' 'Button'
    $resume = Find-Control $win 'Resume' 'Button'
    $mute = Find-Control $win 'Mute now' 'Button'
    $restore = Find-Control $win 'Unmute all' 'Button'
    $undo = Find-Control $win 'Undo last' 'Button'
    Add-Row 'audio-guard-controls-shown' (($null -ne $pause) -and ($null -ne $resume) -and
        ($null -ne $mute) -and ($null -ne $restore) -and ($null -ne $undo)) 'All core controls are present'
    $disabledWhileOff = ($pause -and -not $pause.Current.IsEnabled) -and
        ($resume -and -not $resume.Current.IsEnabled) -and
        ($mute -and -not $mute.Current.IsEnabled) -and
        ($undo -and -not $undo.Current.IsEnabled)
    Add-Row 'audio-guard-off-actions-disabled' $disabledWhileOff 'Pause, Resume, Mute and Undo are disabled while Off'

    [void](Activate (Find-Control $win 'Settings' 'Button'))
    $feature = Wait-For { Find-Control $win 'Audio guard' 'CheckBox' } 6000
    Add-Row 'audio-guard-feature-toggle' ($null -ne $feature) 'Settings -> Features shows the Audio guard checkbox'
    if ($feature) {
        [void](Toggle-Checkbox $feature)
        $savedOff = Wait-Setting $dataDir '"AudioGuardEnabled"\s*:\s*false'
        Add-Row 'audio-guard-feature-off-saved' ($null -ne $savedOff) 'Feature toggle writes AudioGuardEnabled false'
        Start-Sleep -Milliseconds 900
        $feature = Wait-For {
            $box = Find-Control $win 'Audio guard' 'CheckBox'
            if ($box -and $box.Current.IsEnabled) { return $box }
            return $null
        } 6000
        Start-Sleep -Milliseconds 300
        [void](Toggle-Checkbox $feature)
        $savedOn = Wait-Setting $dataDir '"AudioGuardEnabled"\s*:\s*true'
        Add-Row 'audio-guard-feature-on-saved' ($null -ne $savedOn) 'Feature toggle writes AudioGuardEnabled true'
    } else {
        Add-Row 'audio-guard-feature-off-saved' $false 'Feature checkbox not found'
        Add-Row 'audio-guard-feature-on-saved' $false 'Feature checkbox not found'
    }

    [void](Activate (Find-Control $win 'Audio Guard' 'Button'))
    $watching = Wait-State $win 'Watching' 12000
    Add-Row 'audio-guard-watching' ($null -ne $watching) 'Enabling the feature starts Watching'
    $journal = Find-TextContaining $win 'journal'
    Add-Row 'audio-guard-journal-text' ($null -ne $journal) 'Journal status is shown'

    $batteryText = Wait-For { Find-TextContaining $win 'Earphone battery' } 5000
    Add-Row 'audio-guard-battery-card' ($null -ne $batteryText) 'Battery reading card is shown'
    $modeText = Wait-For { Find-TextContaining $win 'Mode: whole system' } 5000
    Add-Row 'audio-guard-mode-text' ($null -ne $modeText) 'Whole-system mode is the default'
    $ruleToggle = Wait-For { Find-Control $win 'Enable rule audio.earphones-disconnected' 'CheckBox' } 5000
    Add-Row 'audio-guard-rule-toggle' ($null -ne $ruleToggle) 'Audio rule toggle is shown'
    $ruleTest = Wait-For { Find-Control $win 'Test rule audio.earphones-disconnected' 'Button' } 5000
    Add-Row 'audio-guard-rule-test-button' ($null -ne $ruleTest) 'Audio rule Test now button is shown'
    if ($ruleTest) {
        [void](Activate $ruleTest)
        $testResult = Wait-For { Find-TextContaining $win 'Would ' } 6000
        Add-Row 'audio-guard-rule-test-result' ($null -ne $testResult) 'Test now shows a would-act result without acting'
    } else {
        Add-Row 'audio-guard-rule-test-result' $false 'Test now button not found'
    }
    $perAppButton = Wait-For { Find-Control $win 'Per app' 'Button' } 5000
    if ($perAppButton) {
        [void](Activate $perAppButton)
        $perAppSaved = Wait-Setting $dataDir '"AudioGuardMode"\s*:\s*1'
        Add-Row 'audio-guard-mode-per-app' ($null -ne $perAppSaved) 'Per-app mode saves AudioGuardMode 1'
        [void](Activate (Find-Control $win 'Whole system' 'Button'))
        $wholeSaved = Wait-Setting $dataDir '"AudioGuardMode"\s*:\s*0'
        Add-Row 'audio-guard-mode-whole-system' ($null -ne $wholeSaved) 'Whole-system mode saves AudioGuardMode 0'
    } else {
        Add-Row 'audio-guard-mode-per-app' $false 'Per app button not found'
        Add-Row 'audio-guard-mode-whole-system' $false 'Per app button not found'
    }
    $memoryToggle = Wait-For { Find-Control $win 'Remember volume per device' 'CheckBox' } 5000
    if ($memoryToggle) {
        [void](Toggle-Checkbox $memoryToggle)
        $memorySaved = Wait-Setting $dataDir '"AudioGuardRememberVolumePerDevice"\s*:\s*true'
        Add-Row 'audio-guard-remember-volume' ($null -ne $memorySaved) 'Volume memory option saves true'
    } else {
        Add-Row 'audio-guard-remember-volume' $false 'Volume memory checkbox not found'
    }
    $quietToggle = Wait-For { Find-Control $win 'Quiet hours' 'CheckBox' } 5000
    if ($quietToggle) {
        [void](Toggle-Checkbox $quietToggle)
        $quietSaved = Wait-Setting $dataDir '"AudioGuardQuietHoursEnabled"\s*:\s*true'
        Add-Row 'audio-guard-quiet-hours' ($null -ne $quietSaved) 'Quiet hours option saves true'
    } else {
        Add-Row 'audio-guard-quiet-hours' $false 'Quiet hours checkbox not found'
    }
    $capButton = Wait-For { Find-Control $win 'Save safe volume cap' 'Button' } 5000
    Add-Row 'audio-guard-cap-controls' ($null -ne $capButton) 'Safe volume cap control is shown'
    $delayButton = Wait-For { Find-Control $win 'Save restore delay' 'Button' } 5000
    Add-Row 'audio-guard-restore-controls' ($null -ne $delayButton) 'Reconnect restore delay control is shown'

    [void](Activate (Find-Control $win 'Pause until restart' 'Button'))
    $paused = Wait-State $win 'Paused' 8000
    Add-Row 'audio-guard-pause' ($null -ne $paused) 'Pause button moves the state to Paused'

    [void](Activate (Find-Control $win 'Resume' 'Button'))
    $resumed = Wait-State $win 'Watching' 8000
    Add-Row 'audio-guard-resume' ($null -ne $resumed) 'Resume button returns to Watching'

    [void](Activate (Find-Control $win 'Refresh Audio Guard readings' 'Button'))
    $refreshed = Wait-For { Find-TextContaining $win 'Watching' } 6000
    Add-Row 'audio-guard-refresh' ($null -ne $refreshed) 'Refresh reads the state again'

    $muteEnabled = Wait-For {
        $b = Find-Control $win 'Mute now' 'Button'
        if ($b -and $b.Current.IsEnabled) { return $b }
        return $null
    } 4000
    Add-Row 'audio-guard-mute-available-but-not-clicked' ($null -ne $muteEnabled) 'Mute now is enabled while Watching; audit does not click it'

    $undoDisabled = Wait-For {
        $undoBox = Find-Control $win 'Undo last' 'Button'
        $restoreBox = Find-Control $win 'Unmute all' 'Button'
        if ($undoBox -and $restoreBox -and -not $undoBox.Current.IsEnabled -and
            -not $restoreBox.Current.IsEnabled) { return $undoBox }
        return $null
    } 4000
    Add-Row 'audio-guard-restore-disabled-empty' ($null -ne $undoDisabled) 'Unmute all and Undo last are disabled with no owned changes'
}
finally {
    try { if ($script:launched -and -not $script:launched.HasExited) { $script:launched.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $OutCsv)
if ($failed -gt 0) { exit 1 }
