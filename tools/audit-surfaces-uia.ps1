# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings sub-views (expand/collapse each section), Command Palette,
    Help sheet and About view. Counts elements, focusables, unnamed focusables and focus.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-surfaces-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SurfacesAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Find-DevWindow([int]$ProcessId, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) { if ($w.Current.Name -eq 'FPM DEV') { return $w } }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Find-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Select-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Measure-Window($Window, [int]$ProcessId) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) { $unnamed++ }
            }
        } catch { }
    }
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; FocusInside = $focusInside }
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

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,Responsive')

foreach ($theme in @('Light', 'Dark')) {
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-DevWindow -ProcessId $proc.Id
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][SurfacesAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 250
        $expanders = @()
        for ($try = 0; $try -lt 6 -and $expanders.Count -eq 0; $try++) {
            [void](Select-Named $win 'Settings')
            Start-Sleep -Milliseconds 700
            $expanders = @(Get-Expanders $win)
        }
        if ($expanders.Count -eq 0) { throw "Settings sections not found for $theme" }
        for ($i = 0; $i -lt $expanders.Count; $i++) {
            foreach ($other in $expanders) { Set-Expanded $other $false }
            Start-Sleep -Milliseconds 150
            Set-Expanded $expanders[$i] $true
            Start-Sleep -Milliseconds 400
            $name = $expanders[$i].Current.Name
            if ([string]::IsNullOrWhiteSpace($name)) { $name = "Settings section $($i + 1)" }
            $m = Measure-Window $win $proc.Id
            $responsive = if (-not $proc.HasExited) { 'yes' } else { 'no' }
            $rows.Add("Settings/$name,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$responsive")
            Write-Output "Settings/$name,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$responsive"
        }
        foreach ($other in $expanders) { Set-Expanded $other $false }
        Start-Sleep -Milliseconds 200

        # Command Palette: Ctrl+K open, Esc close.
        [void][SurfacesAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 150
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        Start-Sleep -Milliseconds 400
        $m = Measure-Window $win $proc.Id
        $rows.Add("CommandPalette,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) { 'yes' } else { 'no' })")
        Write-Output "CommandPalette,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside)"
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 300

        # Help sheet: Ctrl+/ open, Esc close.
        [void][SurfacesAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 150
        [System.Windows.Forms.SendKeys]::SendWait('^/')
        Start-Sleep -Milliseconds 400
        $m = Measure-Window $win $proc.Id
        $rows.Add("HelpSheet,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) { 'yes' } else { 'no' })")
        Write-Output "HelpSheet,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside)"
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 300

        # About view: expand the collapsed About section, open it, measure, close with Back to settings.
        $aboutExpander = $expanders | Where-Object { $_.Current.Name -match 'About' } | Select-Object -First 1
        if ($aboutExpander) { Set-Expanded $aboutExpander $true; Start-Sleep -Milliseconds 350 }
        $aboutButton = Find-Named $win 'Open About page'
        if ($aboutButton) {
            $inv = $null
            if ($aboutButton.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$inv)) { $inv.Invoke() }
            Start-Sleep -Milliseconds 450
            $m = Measure-Window $win $proc.Id
            $rows.Add("About,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) { 'yes' } else { 'no' })")
            Write-Output "About,$theme,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside)"
            $back = Find-Named $win 'Back to settings'
            if ($back) {
                $inv2 = $null
                if ($back.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$inv2)) { $inv2.Invoke() }
                Start-Sleep -Milliseconds 300
            }
        } else {
            Write-Output "About,$theme,NOT-FOUND"
        }
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 500
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved surfaces audit to $outPath"
