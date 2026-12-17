# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Home Boost inline temporary-file consent in Light and Dark.
    Seeds BoostTempConsent=Ask, checks the initial hidden state, the consent
    question and controls, Cancel (nothing runs), Skip this time (Ask kept),
    remember Skip (Never saved), and a fresh launch where Boost no longer asks.
    Never releases temp files. Backs up and restores the dev settings file.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-home-consent-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class HomeConsentWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-home-consent.json'
$logPath = Join-Path $env:LOCALAPPDATA ("FPM-dev\logs\app-{0}.log" -f (Get-Date).ToString('yyyyMMdd'))
$questionPattern = '^Release .+ of safe temporary files from your own temp folder\?$'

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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        } catch { }
    }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $found = Find-TextMatch $Window $Pattern
        if ($found) { return $found }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Get-BoostLogCount {
    if (-not (Test-Path $logPath)) { return 0 }
    $lines = Get-Content $logPath -ErrorAction SilentlyContinue
    return ($lines | Where-Object { $_ -match 'Boost \(Manual\):' } | Measure-Object).Count
}

function Wait-BoostCount([int]$Target, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        if ((Get-BoostLogCount) -ge $Target) { return $true }
        Start-Sleep -Milliseconds 120
    }
    return $false
}

function Get-TempConsentSetting {
    try {
        $raw = Get-Content $settingsPath -Raw -ErrorAction Stop
        $m = [regex]::Match($raw, '"BoostTempConsent"\s*:\s*(\d+)')
        if ($m.Success) { return [int]$m.Groups[1].Value }
    } catch { }
    return -1
}

function Wait-TempConsentSetting([int]$Expected, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        if ((Get-TempConsentSetting) -eq $Expected) { return $true }
        Start-Sleep -Milliseconds 120
    }
    return $false
}

function Start-Fpm([string]$Theme) {
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $Theme.ToLowerInvariant() -PassThru
    $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
    if (-not $win) { throw "Main window not found ($Theme)" }
    $hwnd = [IntPtr]$win.Current.NativeWindowHandle
    [void][HomeConsentWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
    [void][HomeConsentWin32]::SetForegroundWindow($hwnd)
    Start-Sleep -Milliseconds 500
    if (-not (Select-Nav $win 'Home')) { throw "Home nav not found ($Theme)" }
    Start-Sleep -Milliseconds 700
    return [pscustomobject]@{ Proc = $proc; Win = $win }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

function Find-BoostButton($Window) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match '^(Boost|Boosted|Optimizing)') { return $el }
        } catch { }
    }
    return $null
}

function Invoke-Boost($Win, [string]$Theme) {
    $btn = Find-BoostButton $Win
    if (-not $btn) { throw "Boost button not found ($Theme)" }
    $btn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Theme,Result,Responsive,Note')

function Add-Row([string]$check, [string]$theme, [bool]$ok, $proc, [string]$note) {
    $resp = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$($note -replace ',', ';')"
    $rows.Add($line); Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (-not (Test-Path $backupPath)) { throw 'Dev settings backup missing' }
            $raw = Get-Content $backupPath -Raw
            $seeded = [regex]::Replace($raw, '"BoostTempConsent"\s*:\s*\d+', '"BoostTempConsent": 0')
            if ($seeded -notmatch '"BoostTempConsent": 0') { throw 'Could not seed BoostTempConsent=Ask' }
            Set-Content -Path $settingsPath -Value $seeded -Encoding UTF8

            $session = Start-Fpm $theme
            $proc = $session.Proc
            $win = $session.Win

            # 1. Initial state: no consent question before Boosting.
            $initialQuestion = Find-TextMatch $win $questionPattern
            $initialSetting = Get-TempConsentSetting
            Add-Row 'ConsentInitialEmpty' $theme ((-not $initialQuestion) -and ($initialSetting -eq 0)) $proc "consentVisible=$([bool]$initialQuestion);tempConsent=$initialSetting"

            # 2. Press Boost: the inline question and its three actions appear.
            Invoke-Boost $win $theme
            $question = Wait-TextMatch $win $questionPattern 4000
            $allowBtn = Find-Control $win 'Release safe temp files' ([System.Windows.Automation.ControlType]::Button)
            $skipBtn = Find-Control $win 'Skip temp files this time' ([System.Windows.Automation.ControlType]::Button)
            $cancelBtn = Find-Control $win 'Cancel Boost consent' ([System.Windows.Automation.ControlType]::Button)
            $remember = Find-Control $win "Don't ask again for safe temp files" ([System.Windows.Automation.ControlType]::CheckBox)
            $controlsOk = [bool]($allowBtn -and $skipBtn -and $cancelBtn -and $remember)
            Add-Row 'ConsentPanel' $theme ([bool]$question -and $controlsOk) $proc "question='$question';allow=$([bool]$allowBtn);skip=$([bool]$skipBtn);cancel=$([bool]$cancelBtn);remember=$([bool]$remember)"

            # 3. Cancel closes the panel without running Boost.
            $beforeCancel = Get-BoostLogCount
            if ($cancelBtn) { $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
            Start-Sleep -Milliseconds 900
            $afterCancelQuestion = Find-TextMatch $win $questionPattern
            $afterCancelRuns = (Get-BoostLogCount) - $beforeCancel
            $afterCancelSetting = Get-TempConsentSetting
            Add-Row 'ConsentCancel' $theme ((-not $afterCancelQuestion) -and ($afterCancelRuns -eq 0) -and ($afterCancelSetting -eq 0)) $proc "questionAfterCancel=$([bool]$afterCancelQuestion);boosts=$afterCancelRuns;tempConsent=$afterCancelSetting"

            # 4. Skip this time (remember unchecked) runs Boost without temp files and keeps Ask.
            $beforeSkip = Get-BoostLogCount
            Invoke-Boost $win $theme
            $question2 = Wait-TextMatch $win $questionPattern 4000
            $skipBtn2 = Find-Control $win 'Skip temp files this time' ([System.Windows.Automation.ControlType]::Button)
            if (-not $question2 -or -not $skipBtn2) { throw "Consent question did not reopen when skipping ($theme)" }
            $skipBtn2.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $skipStatus = Wait-TextMatch $win '^Boost complete\.$' 8000
            $skipRan = Wait-BoostCount ($beforeSkip + 1) 4000
            Start-Sleep -Milliseconds 250
            $skipSetting = Get-TempConsentSetting
            Add-Row 'ConsentSkip' $theme ([bool]$skipStatus -and $skipRan -and ($skipSetting -eq 0)) $proc "status='$skipStatus';boosts=$((Get-BoostLogCount) - $beforeSkip);tempConsent=$skipSetting"

            # 5. Remember + Skip stores Never and runs Boost without temp files.
            $beforeRemember = Get-BoostLogCount
            Invoke-Boost $win $theme
            $question3 = Wait-TextMatch $win $questionPattern 4000
            $remember3 = Find-Control $win "Don't ask again for safe temp files" ([System.Windows.Automation.ControlType]::CheckBox)
            $skipBtn3 = Find-Control $win 'Skip temp files this time' ([System.Windows.Automation.ControlType]::Button)
            if (-not $question3 -or -not $remember3 -or -not $skipBtn3) { throw "Consent question did not reopen for remember ($theme)" }
            $togglePat = $remember3.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            if ($togglePat.Current.ToggleState -ne [System.Windows.Automation.ToggleState]::On) { $togglePat.Toggle() }
            $rememberOn = ($togglePat.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On)
            $skipBtn3.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $rememberRan = Wait-BoostCount ($beforeRemember + 1) 8000
            $rememberSaved = Wait-TempConsentSetting 2 5000
            $rememberStatus = Wait-TextMatch $win '^Boost complete\.$' 3000
            Add-Row 'ConsentRememberSkip' $theme ($rememberOn -and $rememberRan -and $rememberSaved -and [bool]$rememberStatus) $proc "remember=$rememberOn;boosts=$((Get-BoostLogCount) - $beforeRemember);tempConsent=$(Get-TempConsentSetting);status='$rememberStatus'"

            Stop-Instance $proc.Id
            $proc = $null

            # 6. Fresh launch with the remembered Never choice: Boost never asks.
            $session2 = Start-Fpm $theme
            $proc = $session2.Proc
            $win2 = $session2.Win
            $beforeNoAsk = Get-BoostLogCount
            Invoke-Boost $win2 $theme
            $sawQuestion = $false
            $noAskStatus = $null
            $deadline = (Get-Date).AddMilliseconds(1500)
            while ((Get-Date) -lt $deadline) {
                if (Find-TextMatch $win2 $questionPattern) { $sawQuestion = $true; break }
                $noAskStatus = Find-TextMatch $win2 '^Boost complete\.$'
                if ($noAskStatus) { break }
                Start-Sleep -Milliseconds 100
            }
            if (-not $sawQuestion -and -not $noAskStatus) {
                $noAskStatus = Wait-TextMatch $win2 '^Boost complete\.$' 7000
            }
            $noAskRan = Wait-BoostCount ($beforeNoAsk + 1) 5000
            $noAskSetting = Get-TempConsentSetting
            Add-Row 'ConsentPersistedNoAsk' $theme ((-not $sawQuestion) -and [bool]$noAskStatus -and $noAskRan -and ($noAskSetting -eq 2)) $proc "questionSeen=$sawQuestion;status='$noAskStatus';boosts=$((Get-BoostLogCount) - $beforeNoAsk);tempConsent=$noAskSetting"
        } catch {
            Add-Row 'HomeConsent' $theme $false $proc ($_.Exception.Message)
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Home consent audit to $outPath"
