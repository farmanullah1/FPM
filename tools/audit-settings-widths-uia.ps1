# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: all 11 Settings sub-views expanded at 360/460/640/1280 in Light and Dark.
    Measures elements, focusables, unnamed focusables and focusable controls outside the window.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-widths-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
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

$widths = @(360, 460, 640, 1280)
$heights = @{ 360 = 760; 460 = 760; 640 = 800; 1280 = 900 }

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Select-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Get-Expanders($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $list = New-Object System.Collections.Generic.List[object]
    foreach ($el in $all) {
        try {
            $pat = $null
            if ($el.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat) -and
                $el.Current.ControlType.ProgrammaticName -eq 'ControlType.Group') { $list.Add($el) }
        } catch { }
    }
    return $list
}

function Set-Expanded($Expander, [bool]$Expand) {
    try {
        $pat = $Expander.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($Expand) { $pat.Expand() } else { $pat.Collapse() }
    } catch { }
}

function Measure-Section($Window, [int]$ProcessId) {
    $winRect = $Window.Current.BoundingRectangle
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0; $out = 0
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) { $unnamed++ }
                $r = $c.BoundingRectangle
                if ($r.Width -gt 0 -and ($r.Left -lt ($winRect.Left - 1) -or $r.Right -gt ($winRect.Right + 1))) { $out++ }
            }
        } catch { }
    }
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; FocusInside = $focusInside; OutOfBounds = $out }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,FocusablesOutsideWindow,Responsive')

foreach ($theme in @('Light', 'Dark')) {
    [void][SettingsAuditWin32]::SetCursorPos(400, 10)
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV'
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        # Navigate to Settings at 1280 (where the rail is visible), then resize.
        [void][SettingsAuditWin32]::SetCursorPos(400, 10)
        [void][SettingsAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][SettingsAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 350
        $expanders = @()
        for ($try = 0; $try -lt 6 -and $expanders.Count -eq 0; $try++) {
            [void](Select-Named $win 'Settings')
            Start-Sleep -Milliseconds 600
            $expanders = @(Get-Expanders $win)
        }
        if ($expanders.Count -eq 0) { throw "Settings sections not found after navigation ($theme)" }
        foreach ($width in $widths) {
            [void][SettingsAuditWin32]::SetCursorPos(400, 10)
            [void][SettingsAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $width, $heights[$width], 0x0040)
            [void][SettingsAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 300
            $expanders = @(Get-Expanders $win)
            if ($expanders.Count -eq 0) { throw "Settings sections not found at $width ($theme)" }
            for ($i = 0; $i -lt $expanders.Count; $i++) {
                foreach ($other in $expanders) { Set-Expanded $other $false }
                Start-Sleep -Milliseconds 120
                Set-Expanded $expanders[$i] $true
                Start-Sleep -Milliseconds 280
                $name = $expanders[$i].Current.Name
                if ([string]::IsNullOrWhiteSpace($name)) { $name = "Settings section $($i + 1)" }
                $m = Measure-Section $win $proc.Id
                $responsive = if (-not $proc.HasExited) { 'yes' } else { 'no' }
                $line = "Settings/$name,$theme,$width,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$($m.OutOfBounds),$responsive"
                $rows.Add($line); Write-Output $line
            }
            foreach ($other in $expanders) { Set-Expanded $other $false }
            Start-Sleep -Milliseconds 150
        }
    } catch {
        Write-Output "ERROR $theme $($_.Exception.Message)"
        $rows.Add("Error,$theme,ERROR,$($_.Exception.Message)")
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 500
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved settings widths audit to $outPath"
