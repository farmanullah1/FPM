# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Protection page input-validation error paths in Light and
    Dark. Checks the hosts-block box with an invalid domain and empty input, and
    the speed-test endpoint with a non-http(s) URL and empty input. Nothing is
    approved, written to hosts, or downloaded; the hosts file hash and settings
    file are unchanged after restore. Backs up and restores the dev settings.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-protection-errors-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ProtectionErrorsWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-protection-errors.json'
$hostsPath = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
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

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
    }
    return $false
}

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 7000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        }
    } catch { }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Invoke-Button($Button) {
    if (-not $Button) { return $false }
    $pattern = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) {
        $pattern.Invoke(); return $true
    }
    return $false
}

function Wait-ButtonEnabled($Button, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while (-not $Button.Current.IsEnabled -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 150
    }
    return $Button.Current.IsEnabled
}

function Set-EditValue($Edit, [string]$Value) {
    $pattern = $null
    if (-not $Edit.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) {
        throw 'Edit has no ValuePattern'
    }
    $pattern.SetValue($Value)
    Start-Sleep -Milliseconds 200
}

function Get-EditValue($Edit) {
    $pattern = $null
    if ($Edit.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) {
        return $pattern.Current.Value
    }
    return ''
}

function Get-FileHashOrMissing([string]$Path) {
    if (-not (Test-Path $Path)) { return 'missing' }
    try { return (Get-FileHash $Path -Algorithm SHA256).Hash } catch { return 'unreadable' }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Theme,Result,Responsive,Note')

function Add-Row([string]$check, [string]$theme, [bool]$ok, $proc, [string]$note) {
    $resp = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$($note -replace ',', ';')"
    $rows.Add($line); Write-Output $line
}

$hostsBoxName = 'Comma- or newline-separated domains, e.g. ads.example.com'
$endpointBoxName = 'Absolute http(s) URL that returns bytes for the download test'
$hostsBefore = Get-FileHashOrMissing $hostsPath
if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (-not (Test-Path $backupPath)) { throw "Dev settings backup missing ($theme)" }
            Copy-Item $backupPath $settingsPath -Force

            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][ProtectionErrorsWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][ProtectionErrorsWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500

            if (-not (Select-Nav $win 'Protection')) { throw "Protection nav not found ($theme)" }
            Start-Sleep -Milliseconds 600

            $hostsBox = Wait-Control $win $hostsBoxName ([System.Windows.Automation.ControlType]::Edit) 6000
            $endpointBox = Wait-Control $win $endpointBoxName ([System.Windows.Automation.ControlType]::Edit) 6000
            $blockBtn = Wait-Control $win 'Block domains' ([System.Windows.Automation.ControlType]::Button) 6000
            $speedBtn = Wait-Control $win 'Speed test' ([System.Windows.Automation.ControlType]::Button) 6000
            if (-not $hostsBox) { throw "Hosts box not found ($theme)" }
            if (-not $endpointBox) { throw "Speed-test endpoint box not found ($theme)" }
            if (-not $blockBtn) { throw "Block domains button not found ($theme)" }
            if (-not $speedBtn) { throw "Speed test button not found ($theme)" }

            Set-EditValue $hostsBox 'not a domain'
            [void](Wait-ButtonEnabled $blockBtn)
            [void](Invoke-Button $blockBtn)
            $invalidDomain = Wait-TextMatch $win "^'not' is not a valid domain name\.$" 6000
            $hostsInputAfterInvalid = Get-EditValue $hostsBox
            $hostsHashAfterInvalid = Get-FileHashOrMissing $hostsPath
            $invalidOk = [bool]$invalidDomain -and ($hostsInputAfterInvalid -eq 'not a domain') -and
                         ($hostsHashAfterInvalid -eq $hostsBefore) -and (-not $proc.HasExited)
            Add-Row 'HostsInvalidDomain' $theme $invalidOk $proc "message='$invalidDomain';input='$hostsInputAfterInvalid';hostsUnchanged=$($hostsHashAfterInvalid -eq $hostsBefore)"

            Set-EditValue $hostsBox ''
            [void](Wait-ButtonEnabled $blockBtn)
            [void](Invoke-Button $blockBtn)
            $emptyHosts = Wait-TextMatch $win '^Enter at least one domain to block\.$' 6000
            $hostsInputAfterEmpty = Get-EditValue $hostsBox
            $hostsHashAfterEmpty = Get-FileHashOrMissing $hostsPath
            $emptyHostsOk = [bool]$emptyHosts -and ($hostsInputAfterEmpty -eq '') -and
                            ($hostsHashAfterEmpty -eq $hostsBefore) -and (-not $proc.HasExited)
            Add-Row 'HostsEmpty' $theme $emptyHostsOk $proc "message='$emptyHosts';input='$hostsInputAfterEmpty';hostsUnchanged=$($hostsHashAfterEmpty -eq $hostsBefore)"

            Set-EditValue $endpointBox 'ftp://example.invalid'
            [void](Wait-ButtonEnabled $speedBtn)
            [void](Invoke-Button $speedBtn)
            $invalidEndpoint = Wait-TextMatch $win '^The speed-test endpoint must be an absolute http\(s\) URL\.$' 6000
            $endpointAfterInvalid = Get-EditValue $endpointBox
            $invalidEndpointOk = [bool]$invalidEndpoint -and ($endpointAfterInvalid -eq 'ftp://example.invalid') -and
                                 (-not $proc.HasExited)
            Add-Row 'SpeedInvalidScheme' $theme $invalidEndpointOk $proc "message='$invalidEndpoint';endpoint='$endpointAfterInvalid'"

            Set-EditValue $endpointBox ''
            [void](Wait-ButtonEnabled $speedBtn)
            [void](Invoke-Button $speedBtn)
            $emptyEndpoint = Wait-TextMatch $win '^Enter a speed-test endpoint URL\.$' 6000
            $endpointAfterEmpty = Get-EditValue $endpointBox
            $emptyEndpointOk = [bool]$emptyEndpoint -and ($endpointAfterEmpty -eq '') -and (-not $proc.HasExited)
            Add-Row 'SpeedEmptyEndpoint' $theme $emptyEndpointOk $proc "message='$emptyEndpoint';endpoint='$endpointAfterEmpty'"
        } catch {
            Add-Row 'ProtectionErrors' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    }
}

$hostsAfter = Get-FileHashOrMissing $hostsPath
Write-Output "hostsUnchangedAfterAudit=$($hostsAfter -eq $hostsBefore)"
Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Protection error-path audit to $outPath"
