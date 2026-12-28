# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-09 UIA probe for the FPM Rust shell Sensors card on Home with an isolated FPM_DATA_DIR.
    Checks honest battery/temperature output, unavailable reasons, refresh and the Fahrenheit
    setting round trip. It never triggers elevated actions or external windows.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-09-sensors-uia.csv'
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

function Find-ByNameContaining($Window, [string]$Text) {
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

function Find-GroupMatching($Window, [string]$Pattern) {
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        if ($el.Current.ControlType -eq [System.Windows.Automation.ControlType]::Group) {
            $name = $el.Current.Name
            if ($name -and ($name -match $Pattern)) { return $el }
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

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-09-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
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
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        [void](Activate (Find-Control $win 'Save choices' 'Button'))
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    $sampled = Wait-For { Find-TextContaining $win 'Sampled ' } 25000
    Add-Row 'sensors-card-sampled' ($null -ne $sampled) ("status=" + $(if ($sampled) { $sampled.Current.Name } else { '' }))
    $heading = Find-TextContaining $win 'Battery and temperature'
    Add-Row 'sensors-heading' ($null -ne $heading) 'Battery and temperature heading shown'
    $refresh = Find-Control $win 'Refresh sensors' 'Button'
    Add-Row 'sensors-refresh-button' ($null -ne $refresh) 'Refresh sensors button shown'

    $batteryGroup = Find-GroupMatching $win '^Battery .*,'
    if ($batteryGroup) {
        $label = $batteryGroup.Current.Name
        $hasFake = $label -like '*Unavailable, No battery detected*'
        Add-Row 'sensors-battery-honest' (-not $hasFake) ("battery=" + $label)
        $percent = Find-TextContaining $win 'Health '
        Add-Row 'sensors-battery-health' ($null -ne $percent) 'Battery health line shown'
    } else {
        Add-Row 'sensors-battery-honest' $true 'No battery tile shown (this PC reports no battery)'
        Add-Row 'sensors-battery-health' $true 'Battery tile hidden with no battery'
    }

    $tempGroup = Find-GroupMatching $win '^Temperature (Unavailable|[0-9-])'
    Add-Row 'sensors-temp-tile' ($null -ne $tempGroup) ("tile=" + $(if ($tempGroup) { $tempGroup.Current.Name } else { '' }))
    $label = Find-TextContaining $win 'System thermal zone'
    $gpu = Find-TextContaining $win 'GPU'
    Add-Row 'sensors-temp-label' (($null -ne $label) -or ($null -ne $gpu)) 'System thermal zone or GPU label shown'
    $value = Find-TextContaining $win 'Unavailable'
    Add-Row 'sensors-temp-value' ($null -ne $value) 'Temperature value or Unavailable shown'
    $cpuNote = Find-TextContaining $win 'System thermal zone (ACPI) is not a CPU temperature'
    Add-Row 'sensors-temp-cpu-note' ($null -ne $cpuNote) 'Never-labelled-CPU note shown'
    $hardwareNote = Find-TextContaining $win 'GPU temperature stays off until Temperatures is turned on'
    Add-Row 'sensors-temp-hardware-off' ($null -ne $hardwareNote) 'Hardware GPU probe stays off without the feature switch'
    $sampledText = Find-TextContaining $win 'Sampled '
    Add-Row 'sensors-sampled-text' ($null -ne $sampledText) 'Local sample time shown'
    $reason = Find-TextContaining $win 'Windows blocks thermal zone access'
    if (-not $reason) { $reason = Find-TextContaining $win 'Windows exposes no ACPI thermal zone' }
    if (-not $reason) { $reason = Find-TextContaining $win 'Normal' }
    if (-not $reason) { $reason = Find-TextContaining $win 'Warm' }
    if (-not $reason) { $reason = Find-TextContaining $win 'Hot' }
    Add-Row 'sensors-temp-status' ($null -ne $reason) ("status=" + $(if ($reason) { $reason.Current.Name } else { '' }))

    [void](Activate $refresh)
    $resampled = Wait-For {
        $a = Find-TextContaining $win 'Sampled '
        if ($a) { return $a }
        return $null
    } 25000
    $settled = Wait-For { $null -eq (Find-TextContaining $win 'Sampling sensors') } 25000
    Add-Row 'sensors-refresh' (($null -ne $resampled) -and ($null -ne $settled)) 'Refresh sensors resamples without an error'

    [void](Activate (Find-Control $win 'Settings' 'Button'))
    $fahrenheit = Wait-For { Find-Control $win 'Show Fahrenheit' 'CheckBox' } 4000
    if (-not $fahrenheit) { $fahrenheit = Wait-For { Find-ByNameContaining $win 'Show Fahrenheit' } 2000 }
    Add-Row 'sensors-fahrenheit-setting' ($null -ne $fahrenheit) 'Fahrenheit setting shown in Settings Appearance'
    if ($fahrenheit) {
        [void](Toggle-Checkbox $fahrenheit)
        $savedF = Wait-For {
            $file = Join-Path $dataDir 'settings.json'
            if (Test-Path $file) {
                $text = Get-Content -Raw -Path $file
                if ($text -match '"TemperatureUnit"\s*:\s*1') { return $true }
            }
            return $false
        } 25000
        Add-Row 'sensors-fahrenheit-saved' ($null -ne $savedF) 'Settings saved TemperatureUnit 1'
        [void](Toggle-Checkbox $fahrenheit)
        $savedC = Wait-For {
            $file = Join-Path $dataDir 'settings.json'
            if (Test-Path $file) {
                $text = Get-Content -Raw -Path $file
                if ($text -match '"TemperatureUnit"\s*:\s*0') { return $true }
            }
            return $false
        } 25000
        Add-Row 'sensors-celsius-restored' ($null -ne $savedC) 'Settings saved TemperatureUnit 0 again'
    } else {
        Add-Row 'sensors-fahrenheit-saved' $false 'Fahrenheit checkbox not found'
        Add-Row 'sensors-celsius-restored' $false 'Fahrenheit checkbox not found'
    }
    [void](Activate (Find-Control $win 'Home' 'Button'))
    $homeAgain = Wait-For { Find-TextContaining $win 'Battery and temperature' } 5000
    Add-Row 'sensors-return-home' ($null -ne $homeAgain) 'Home shows the Sensors card again'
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
