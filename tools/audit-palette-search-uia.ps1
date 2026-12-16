# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Command Palette search filter, no-results state and Esc close,
    in Light and Dark. Does not run any command.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-palette-search-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class PaletteAuditWin32 {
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

function Count-Items($Window, [string]$ListName) {
    $list = Find-ByName $Window $ListName
    if (-not $list) { return -1 }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::ListItem)
    return $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond).Count
}

function Set-Query($Box, [string]$Value) {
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
    [void][PaletteAuditWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][PaletteAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][PaletteAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 700
        $homeNav = Find-ByName $win 'Home'
        if ($homeNav) { try { $homeNav.SetFocus() } catch { } } else { try { $win.SetFocus() } catch { } }
        Start-Sleep -Milliseconds 200
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        $box = $null
        $deadline = (Get-Date).AddSeconds(5)
        while ((Get-Date) -lt $deadline -and -not $box) {
            Start-Sleep -Milliseconds 200
            $box = Find-ById $win 'PaletteQuery'
        }
        if (-not $box) { throw "Palette did not open ($theme)" }

        # 1. Filter for a known command.
        if (-not (Set-Query $box 'health')) {
            Add-Row 'Filter' $theme 'FAIL' 'Palette query has no ValuePattern'
        } else {
            Start-Sleep -Milliseconds 500
            $count = Count-Items $win 'Command palette results'
            $match = Find-ByName $win 'Open health check window'
            if ($count -gt 0 -and $match) {
                Add-Row 'Filter' $theme 'PASS' "$count result(s); 'Open health check window' shown"
            } else {
                Add-Row 'Filter' $theme 'FAIL' "count=$count;match=$([bool]$match)"
            }
        }

        # 2. No-results state.
        if (-not (Set-Query $box 'zzzz-no-such-command')) {
            Add-Row 'NoResults' $theme 'FAIL' 'Palette query has no ValuePattern'
        } else {
            Start-Sleep -Milliseconds 450
            $count = Count-Items $win 'Command palette results'
            $empty = Find-TextMatch $win 'No command matches this search'
            if ($count -eq 0 -and $empty -and -not $empty.Offscreen) {
                Add-Row 'NoResults' $theme 'PASS' $empty.Text
            } else {
                Add-Row 'NoResults' $theme 'FAIL' "count=$count;empty=$([bool]$empty)"
            }
        }

        # 3. Esc closes the palette and leaves the main window alive.
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 500
        $still = Find-ById $win 'PaletteQuery'
        $closed = (-not $still) -or $still.Current.IsOffscreen
        if ($closed -and -not $proc.HasExited) {
            Add-Row 'Close' $theme 'PASS' 'Esc hid the palette; main window alive'
        } else {
            Add-Row 'Close' $theme 'FAIL' "closed=$closed;alive=$(-not $proc.HasExited)"
        }
    } catch {
        Write-Output "ERROR PaletteSearch $theme $($_.Exception.Message)"
        $rows.Add("PaletteSearch,$theme,FAIL,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved palette search audit to $outPath"
