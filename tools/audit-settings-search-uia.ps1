# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings search filter, Clear search and no-results state,
    in Light and Dark. Does not toggle or save any setting.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-search-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SettingsAuditWin32 {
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

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -match $Pattern) { return $w }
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

function Find-TextMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) {
                return [pscustomobject]@{ Text = $el.Current.Name; Offscreen = $el.Current.IsOffscreen }
            }
        } catch { }
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    foreach ($id in @('PrimaryNav','SettingsNav')) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $id)
        $nav = $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
        if (-not $nav) { continue }
        $nameCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
        foreach ($item in $nav.FindAll([System.Windows.Automation.TreeScope]::Descendants, $nameCond)) {
            $pat = $null
            if ($item.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
                $pat.Select(); return $true
            }
        }
    }
    return $false
}

function Set-Search($Box, [string]$Value) {
    $vp = $null
    if (-not $Box.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { return $false }
    $vp.SetValue($Value)
    return $true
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
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][SettingsAuditWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][SettingsAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][SettingsAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 900

        $selected = Select-Nav $win 'Settings'
        if (-not $selected) {
            [System.Windows.Forms.SendKeys]::SendWait('^,')
            Start-Sleep -Milliseconds 600
        }
        Start-Sleep -Milliseconds 700

        $box = Find-ByName $win 'Search settings'
        if (-not $box) { throw "Search settings box not found ($theme)" }

        # 1. Filter.
        if (-not (Set-Search $box 'theme')) {
            Add-Row 'SearchFilter' $theme 'FAIL' 'search box has no ValuePattern'
        } else {
            Start-Sleep -Milliseconds 900
            $summary = Find-TextMatch $win 'section(s)? matches? your search'
            if ($summary -and $summary.Text -notmatch '^0 ' -and -not $summary.Offscreen) {
                Add-Row 'SearchFilter' $theme 'PASS' $summary.Text
            } else {
                $note = if ($summary) { $summary.Text } else { 'summary text not found' }
                Add-Row 'SearchFilter' $theme 'FAIL' $note
            }
        }

        # 2. Clear search.
        $clear = Find-ByName $win 'Clear settings search'
        $ip = $null
        if (-not $clear -or -not $clear.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
            Add-Row 'ClearSearch' $theme 'FAIL' 'Clear settings search button not found'
        } else {
            $ip.Invoke()
            Start-Sleep -Milliseconds 400
            $vp = $null
            $value = if ($box.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { $vp.Current.Value } else { '<none>' }
            $baseline = Find-TextMatch $win 'Search every setting'
            if ($value -eq '' -and $baseline -and -not $baseline.Offscreen) {
                Add-Row 'ClearSearch' $theme 'PASS' 'search box empty; baseline summary shown'
            } else {
                Add-Row 'ClearSearch' $theme 'FAIL' "value=$value;baseline=$([bool]$baseline)"
            }
        }

        # 3. No results state.
        if (-not (Set-Search $box 'zzzz-no-such-setting')) {
            Add-Row 'NoResults' $theme 'FAIL' 'search box has no ValuePattern'
        } else {
            Start-Sleep -Milliseconds 700
            $zero = Find-TextMatch $win '^0 sections match your search'
            if ($zero -and -not $zero.Offscreen) {
                Add-Row 'NoResults' $theme 'PASS' $zero.Text
            } else {
                $note = if ($zero) { $zero.Text } else { 'zero summary not found' }
                Add-Row 'NoResults' $theme 'FAIL' $note
            }
            $null = Set-Search $box ''
            Start-Sleep -Milliseconds 200
        }
    } catch {
        Write-Output "ERROR SettingsSearch $theme $($_.Exception.Message)"
        $rows.Add("SettingsSearch,$theme,FAIL,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Settings search audit to $outPath"
