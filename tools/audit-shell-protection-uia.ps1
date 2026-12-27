# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-06 UIA probe for the FPM Rust shell Protection page with an isolated FPM_DATA_DIR.
    Checks the status banner, Defender and Windows Update details, pop-up scan, hosts
    validation/helper notice, network diagnostics Unavailable, speed endpoint validation and
    host file unchanged. Does not start a real quick scan, open Settings or restart Explorer.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-06-protection-uia.csv'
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

function Find-Edit($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        if ($el.Current.ControlType -eq [System.Windows.Automation.ControlType]::Edit) { return $el }
    }
    return $null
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

$hostsFile = Join-Path $env:SystemRoot 'System32/drivers/etc/hosts'
$hostsBefore = if (Test-Path $hostsFile) { (Get-FileHash -Algorithm SHA256 $hostsFile).Hash } else { 'missing' }
$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-06-' + [Guid]::NewGuid().ToString('N'))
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

    [void](Activate (Find-Control $win 'Protection' 'Button'))
    Add-Row 'protection-card-on-page' ($null -ne (Wait-For { Find-Control $win 'Start quick scan' 'Button' } 6000)) 'Protection card shown on Protection page'
    $checked = Wait-For { Find-TextContaining $win 'Checked at ' } 45000
    Add-Row 'refresh-status-shown' ($null -ne $checked) ("status=" + $(if ($checked) { $checked.Current.Name } else { '' }))
    $banner = Wait-For { Find-TextContaining $win 'Your PC is protected' } 5000
    if (-not $banner) { $banner = Find-TextContaining $win 'needs attention' }
    Add-Row 'banner-title-shown' ($null -ne $banner) ("banner=" + $(if ($banner) { $banner.Current.Name } else { '' }))
    $defenderDetail = Wait-For { Find-TextContaining $win 'Real-time protection' } 3000
    if (-not $defenderDetail) { $defenderDetail = Find-TextContaining $win 'Defender status is not available' }
    if (-not $defenderDetail) { $defenderDetail = Find-TextContaining $win 'is protecting this PC' }
    Add-Row 'defender-detail-shown' ($null -ne $defenderDetail) ("defender=" + $(if ($defenderDetail) { $defenderDetail.Current.Name } else { '' }))
    $updateDetail = Wait-For { Find-TextContaining $win 'Windows Update is running normally' } 2000
    if (-not $updateDetail) { $updateDetail = Find-TextContaining $win 'restart is required' }
    if (-not $updateDetail) { $updateDetail = Find-TextContaining $win 'Update service (wuauserv) is stopped' }
    Add-Row 'update-detail-shown' ($null -ne $updateDetail) ("update=" + $(if ($updateDetail) { $updateDetail.Current.Name } else { '' }))
    Add-Row 'quick-scan-controls' (($null -ne (Find-Control $win 'Start quick scan' 'Button')) -and ($null -ne (Find-Control $win 'Cancel scan' 'Button'))) 'Quick scan start and cancel buttons present'
    Add-Row 'browser-name-shown' ($null -ne (Find-TextContaining $win 'Default browser:')) 'Default browser line shown'

    $initialPopup = Wait-For { Find-TextContaining $win 'Scan to list apps that currently own visible windows.' } 6000
    Add-Row 'popup-initial-summary' ($null -ne $initialPopup) 'Initial popup summary shown'
    [void](Activate (Find-Control $win 'Scan pop-ups' 'Button'))
    $scanned = Wait-For {
        $hit = Find-TextContaining $win 'own visible windows.'
        if ($hit) { return $hit }
        $hit = Find-TextContaining $win 'No other app currently owns'
        if ($hit) { return $hit }
        return Find-TextContaining $win 'Popup scan failed:'
    } 15000
    Add-Row 'popup-scan-summary' ($null -ne $scanned) ("popup=" + $(if ($scanned) { $scanned.Current.Name } else { '' }))
    [void](Activate (Find-Control $win 'Clear history' 'Button'))
    $cleared = Wait-For { Find-TextContaining $win 'Local 30-day sighting history cleared.' } 6000
    Add-Row 'popup-clear-history' ($null -ne $cleared) 'Clear history summary shown'

    $hostsInput = Find-Edit $win 'Domains to block'
    Add-Row 'hosts-input-present' ($null -ne $hostsInput) 'Hosts domains textbox present'
    [void](Set-EditValue $hostsInput 'not a domain')
    [void](Activate (Find-Control $win 'Apply hosts block' 'Button'))
    $invalid = Wait-For { Find-TextContaining $win "'not' is not a valid domain name." } 6000
    Add-Row 'hosts-invalid-domain-error' ($null -ne $invalid) ("hosts error=" + $(if ($invalid) { $invalid.Current.Name } else { '' }))
    [void](Set-EditValue $hostsInput 'ads.example.com')
    [void](Activate (Find-Control $win 'Apply hosts block' 'Button'))
    $unavailable = Wait-For { Find-TextContaining $win 'Unavailable: the elevated helper is not built' } 6000
    Add-Row 'hosts-apply-helper-unavailable' ($null -ne $unavailable) 'Valid hosts apply reports the helper is not built yet'
    [void](Activate (Find-Control $win 'Remove hosts block' 'Button'))
    $removeUnavailable = Wait-For { Find-TextContaining $win 'Unavailable: the elevated helper is not built' } 6000
    Add-Row 'hosts-remove-helper-unavailable' ($null -ne $removeUnavailable) 'Hosts remove reports the helper is not built yet'

    [void](Activate (Find-Control $win 'Run network diagnostics' 'Button'))
    $netUnavailable = Wait-For { Find-TextContaining $win 'Unavailable: Network diagnostics are not available' } 6000
    Add-Row 'network-diagnostics-unavailable' ($null -ne $netUnavailable) 'Network diagnostics reports Unavailable under L26'

    [void](Activate (Find-Control $win 'Flush DNS' 'Button'))
    $dns = Wait-For {
        $hit = Find-TextContaining $win 'DNS Resolver Cache was successfully flushed.'
        if ($hit) { return $hit }
        return Find-TextContaining $win 'Failed to flush DNS cache:'
    } 12000
    Add-Row 'flush-dns-result' ($null -ne $dns) ("dns=" + $(if ($dns) { $dns.Current.Name } else { '' }))

    $speedInput = Find-Edit $win 'Speed-test endpoint'
    Add-Row 'speed-input-present' ($null -ne $speedInput) 'Speed-test endpoint textbox present'
    [void](Set-EditValue $speedInput 'ftp://example.invalid')
    [void](Activate (Find-Control $win 'Run speed test' 'Button'))
    $speedError = Wait-For { Find-TextContaining $win 'The speed-test endpoint must be an absolute http(s) URL.' } 6000
    Add-Row 'speed-endpoint-validation' ($null -ne $speedError) ("speed error=" + $(if ($speedError) { $speedError.Current.Name } else { '' }))
    [void](Set-EditValue $speedInput 'https://speed.cloudflare.com/__down?bytes=10000000')
    [void](Activate (Find-Control $win 'Run speed test' 'Button'))
    $speedUnavailable = Wait-For { Find-TextContaining $win 'Unavailable: the speed test downloads from the internet' } 6000
    Add-Row 'speed-test-unavailable' ($null -ne $speedUnavailable) 'Speed test reports Unavailable under L26'

    [void](Activate (Find-Control $win 'Refresh status' 'Button'))
    $refreshed = Wait-For { Find-TextContaining $win 'Checked at ' } 45000
    Add-Row 'refresh-button-works' ($null -ne $refreshed) 'Refresh status shows checked time again'

    $hostsAfter = if (Test-Path $hostsFile) { (Get-FileHash -Algorithm SHA256 $hostsFile).Hash } else { 'missing' }
    Add-Row 'hosts-file-unchanged' ($hostsBefore -eq $hostsAfter) 'Hosts file hash unchanged by validation and helper notice'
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
