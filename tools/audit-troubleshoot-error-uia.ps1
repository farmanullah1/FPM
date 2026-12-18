# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Troubleshoot failed result in Light and Dark.
    Copies the built app into artifacts, removes FPM.Helper.exe from the copy, starts
    the copy and runs the read-only Check FPM readiness fix. The readiness check must
    report one flagged issue and the view must show Failed. No elevated fix is run.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-troubleshoot-error-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TroubleshootErrorWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$sourceExe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$sourceDir = Split-Path -Parent $sourceExe
$outPath = Join-Path $repoRoot $OutCsv
$workRoot = Join-Path $repoRoot 'artifacts/troubleshoot-missing-helper'
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

if (Test-Path $workRoot) { Remove-Item -Recurse -Force $workRoot }
New-Item -ItemType Directory -Force $workRoot | Out-Null
foreach ($item in Get-ChildItem -LiteralPath $sourceDir) {
    Copy-Item -LiteralPath $item.FullName -Destination $workRoot -Recurse -Force
}
$copiedHelper = Join-Path $workRoot 'FPM.Helper.exe'
if (Test-Path $copiedHelper) { Remove-Item -LiteralPath $copiedHelper -Force }
$exe = Join-Path $workRoot 'FPM.exe'
$helperHidden = -not (Test-Path (Join-Path $workRoot 'FPM.Helper.exe'))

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
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-FixButton($Window, [string]$Name) {
    $btn = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Button)
    if ($btn) { return $btn }
    $list = Find-Control $Window 'Troubleshoot fixes list' ([System.Windows.Automation.ControlType]::List)
    if (-not $list) { return $null }
    $itemCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $item = $list.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $itemCond)
    if (-not $item) { return $null }
    if ($item.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button) { return $item }
    $btnCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
    return $item.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $btnCond)
}

function Wait-FixButton($Window, [string]$Name, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $b = Find-FixButton $Window $Name
        if ($b) { return $b }
        Start-Sleep -Milliseconds 200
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

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 10000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')
function Add-Row([string]$action, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$action,$theme,$result,$note"
    $rows.Add($line); Write-Output $line
}

$firstRunPattern = '^Failed \u00B7 1 readiness check\(s\) flagged issues\.$'
$anyFailurePattern = '^Failed \u00B7 '

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][TroubleshootErrorWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][TroubleshootErrorWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            if (-not (Select-Nav $win 'Troubleshoot')) { throw "Troubleshoot nav not found ($theme)" }
            Start-Sleep -Milliseconds 400

            $fpmBtn = Wait-Control $win 'FPM troubleshoot fixes' ([System.Windows.Automation.ControlType]::Button) 6000
            if (-not $fpmBtn) { throw "FPM category button not found ($theme)" }
            $fpmBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

            $readinessBtn = Wait-FixButton $win 'Check FPM readiness' 6000
            if (-not $readinessBtn) { throw "Check FPM readiness not found ($theme)" }
            $readinessBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $confirmBtn = Wait-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button) 5000
            if (-not $confirmBtn) { throw "Confirm and run not shown ($theme)" }
            $confirmBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

            $msg = Wait-TextMatch $win $firstRunPattern 10000
            $confirmGone = -not (Find-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button))
            $ok1 = $helperHidden -and ($msg -match $firstRunPattern) -and $confirmGone -and (-not $proc.HasExited)
            Add-Row 'RunFpmReadinessFailed' $theme $(if ($ok1) { 'PASS' } else { 'FAIL' }) "helperHidden=$helperHidden;msg='$($msg -replace ',', ';')';confirmGone=$confirmGone"

            $readinessBtn2 = Wait-FixButton $win 'Check FPM readiness' 6000
            if (-not $readinessBtn2) { throw "Check FPM readiness missing before recheck ($theme)" }
            $readinessBtn2.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $confirmBtn2 = Wait-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button) 5000
            if (-not $confirmBtn2) { throw "Confirm and run not shown on recheck ($theme)" }
            $confirmBtn2.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $msg2 = Wait-TextMatch $win $anyFailurePattern 10000
            $confirmGone2 = -not (Find-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button))
            $ok2 = ($msg2 -match $firstRunPattern) -and $confirmGone2 -and (-not $proc.HasExited)
            Add-Row 'RecheckStillFailed' $theme $(if ($ok2) { 'PASS' } else { 'FAIL' }) "msg='$($msg2 -replace ',', ';')';confirmGone=$confirmGone2;responsive=$(-not $proc.HasExited)"
        } catch {
            Add-Row 'TroubleshootError' $theme 'FAIL' ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $workRoot) { Remove-Item -Recurse -Force $workRoot -ErrorAction SilentlyContinue }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Troubleshoot error audit to $outPath"
