# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Growth watch pop-out validation errors in Light and Dark.
    Opens the pop-out from the Command Palette, enters invalid minimum free and
    budget values, and verifies the error message and unchanged saved limits.
    Read-only: saved limits are not changed.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-growth-watch-error-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class GrowthErrWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$growthPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\storage\growth.json'
$errorText = 'Enter the minimum free GB and budget as positive numbers.'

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

function Find-ById($Window, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Wait-Text($Window, [string]$Text, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Text ([System.Windows.Automation.ControlType]::Text)
        if ($c) { return $true }
        Start-Sleep -Milliseconds 150
    }
    return $false
}

function Get-LimitsJson {
    if (-not (Test-Path $growthPath)) { return '<missing>' }
    try {
        $g = Get-Content $growthPath -Raw | ConvertFrom-Json
        if ($null -eq $g.Settings -or $null -eq $g.Settings.Limits) { return '{}' }
        return ($g.Settings.Limits | ConvertTo-Json -Compress -Depth 5)
    } catch { return '<unreadable>' }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 600
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Milliseconds 300
    if (-not (Get-Process -Name 'FPM' -ErrorAction SilentlyContinue)) {
        Stop-Process -Name 'fpm-downloads' -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')

function Add-Row([string]$action, [string]$theme, [bool]$ok, [string]$note) {
    $safe = $note -replace ',', ';'
    $line = "$action,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$safe"
    $rows.Add($line); Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    $pop = $null
    try {
        [void][GrowthErrWin32]::SetCursorPos(400, 10)
        $limitsBefore = Get-LimitsJson
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][GrowthErrWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Storage')) { throw "Storage nav not found ($theme)" }
        Start-Sleep -Milliseconds 1200

        [void][GrowthErrWin32]::SetForegroundWindow($hwnd)
        $homeNav = Find-ByName $win 'Home'
        if ($homeNav) { try { $homeNav.SetFocus() } catch { } } else { try { $win.SetFocus() } catch { } }
        Start-Sleep -Milliseconds 300
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        $query = $null
        for ($try = 0; $try -lt 10 -and -not $query; $try++) {
            Start-Sleep -Milliseconds 250
            $query = Find-ById $win 'PaletteQuery'
            if (-not $query -and $try -eq 3) {
                [void][GrowthErrWin32]::SetForegroundWindow($hwnd)
                if ($homeNav) { try { $homeNav.SetFocus() } catch { } }
                [System.Windows.Forms.SendKeys]::SendWait('^k')
            }
        }
        if (-not $query) { throw "Palette query not found ($theme)" }
        $vp = $null
        if (-not $query.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { throw "Palette query has no ValuePattern ($theme)" }
        $vp.SetValue('Open Growth watch window')
        Start-Sleep -Milliseconds 300
        $query.SetFocus()
        Start-Sleep -Milliseconds 100
        [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
        $pop = Find-Window -ProcessId $proc.Id -Title 'FPM - Growth watch' -TimeoutSeconds 12
        if (-not $pop) { throw "Growth watch window did not open ($theme)" }
        $phwnd = [IntPtr]$pop.Current.NativeWindowHandle
        [void][GrowthErrWin32]::SetWindowPos($phwnd, [IntPtr]::Zero, 60, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 600

        $minBox = Wait-Control $pop 'Minimum free gigabytes' ([System.Windows.Automation.ControlType]::Edit)
        $budgetBox = Wait-Control $pop 'Used space budget gigabytes' ([System.Windows.Automation.ControlType]::Edit)
        $applyBtn = Wait-Control $pop 'Apply volume limits' ([System.Windows.Automation.ControlType]::Button)
        if (-not $minBox -or -not $budgetBox -or -not $applyBtn) { throw "Growth watch limit controls missing ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(10)
        while (-not $applyBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
        if (-not $applyBtn.Current.IsEnabled) { throw "Apply volume limits stayed disabled ($theme)" }
        $minVal = $minBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $budgetVal = $budgetBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $invoke = $applyBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)

        # 1. Non-numeric minimum free GB value refused
        $minVal.SetValue('abc')
        $budgetVal.SetValue('5')
        Start-Sleep -Milliseconds 150
        $invoke.Invoke()
        $seen1 = Wait-Text $pop $errorText 4000
        $ok1 = $seen1 -and ($minVal.Current.Value -eq 'abc') -and ($budgetVal.Current.Value -eq '5') -and (-not $proc.HasExited)
        Add-Row 'NonNumericMinimumRefused' $theme $ok1 "message=$seen1;min='$($minVal.Current.Value)';budget='$($budgetVal.Current.Value)'"

        # 2. Negative budget value refused
        $minVal.SetValue('5')
        $budgetVal.SetValue('-1')
        Start-Sleep -Milliseconds 150
        $invoke.Invoke()
        $seen2 = Wait-Text $pop $errorText 4000
        $ok2 = $seen2 -and ($minVal.Current.Value -eq '5') -and ($budgetVal.Current.Value -eq '-1') -and (-not $proc.HasExited)
        Add-Row 'NegativeBudgetRefused' $theme $ok2 "message=$seen2;min='$($minVal.Current.Value)';budget='$($budgetVal.Current.Value)'"

        $limitsAfter = Get-LimitsJson
        $limitsSame = ($limitsBefore -eq $limitsAfter)
        Add-Row 'SavedLimitsUnchanged' $theme $limitsSame "before=$limitsBefore;after=$limitsAfter"
    } catch {
        Add-Row 'GrowthWatchError' $theme $false $_.Exception.Message
    } finally {
        if ($pop) {
            $wp = $null
            if ($pop.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
            Start-Sleep -Milliseconds 300
        }
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Growth watch error audit to $outPath"
