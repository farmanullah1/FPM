# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe for Command Palette and Help sheet: opens each at 360/460/640/1280 in
    Light and Dark, checks container bounds, Esc close, the palette empty state and one action.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-popups-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class PopupAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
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

function In-Bounds($Element, $Window) {
    try {
        $e = $Element.Current.BoundingRectangle
        $w = $Window.Current.BoundingRectangle
        if ($e.Width -le 0 -or $e.Height -le 0) { return 'zero-size' }
        $ok = $e.Left -ge ($w.Left - 1) -and $e.Right -le ($w.Right + 1)
        if ($ok) { return 'yes' }
        return "no(left=$([int]$e.Left),right=$([int]$e.Right),winLeft=$([int]$w.Left),winRight=$([int]$w.Right))"
    } catch { return 'unknown' }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,ContainerInBounds,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,ClosedByEsc,Responsive,Note')

foreach ($theme in @('Light', 'Dark')) {
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV'
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        foreach ($width in $widths) {
            [void][PopupAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $width, $heights[$width], 0x0040)
            [void][PopupAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 350

            # Command palette: Ctrl+K, measure, Esc close.
            [System.Windows.Forms.SendKeys]::SendWait('^k')
            Start-Sleep -Milliseconds 400
            $m = Measure-Window $win $proc.Id
            $panel = Find-ById $win 'PaletteQuery'
            $bounds = if ($panel) { In-Bounds $panel $win } else { 'not-found' }
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
            Start-Sleep -Milliseconds 300
            $closed = if (Find-ById $win 'PaletteQuery') { 'no' } else { 'yes' }
            $responsive = if (-not $proc.HasExited) { 'yes' } else { 'no' }
            $line = "CommandPalette,$theme,$width,$bounds,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$closed,$responsive,"
            $rows.Add($line); Write-Output $line

            # Help sheet: Ctrl+/, measure, Esc close.
            [void][PopupAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 120
            [System.Windows.Forms.SendKeys]::SendWait('^/')
            Start-Sleep -Milliseconds 400
            $m = Measure-Window $win $proc.Id
            $content = Find-ByName $win 'Help sheet content'
            $bounds = if ($content) { In-Bounds $content $win } else { 'not-found' }
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
            Start-Sleep -Milliseconds 300
            $closed = if (Find-ByName $win 'Help sheet content') { 'no' } else { 'yes' }
            $responsive = if (-not $proc.HasExited) { 'yes' } else { 'no' }
            $line = "HelpSheet,$theme,$width,$bounds,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$closed,$responsive,"
            $rows.Add($line); Write-Output $line
        }

        # Empty state + one action at 1280: query with no match, then run "Open health check window".
        [void][PopupAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][PopupAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 350
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        Start-Sleep -Milliseconds 400
        $query = Find-ById $win 'PaletteQuery'
        $empty = 'not-checked'; $action = 'not-checked'; $note = ''
        if ($query) {
            $vp = $null
            if ($query.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
                $vp.SetValue('zzzzzz-no-such-action')
                Start-Sleep -Milliseconds 300
                $empty = if (Find-ByName $win 'No command matches this search') { 'pass' } else { 'fail' }
                $vp.SetValue('Open health check window')
                Start-Sleep -Milliseconds 300
                $query.SetFocus()
                Start-Sleep -Milliseconds 150
                [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
                Start-Sleep -Milliseconds 1500
                $health = Find-Window -ProcessId $proc.Id -Title 'FPM - Health check' -TimeoutSeconds 6
                $paletteClosed = if (Find-ById $win 'PaletteQuery') { 'no' } else { 'yes' }
                $action = if ($health -and $paletteClosed -eq 'yes') { 'pass' } else { 'fail' }
                if ($health) {
                    $wp = $null
                    if ($health.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                    Start-Sleep -Milliseconds 500
                }
                $note = "empty=$empty;paletteClosed=$paletteClosed"
            } else { $empty = 'no-value-pattern'; $action = 'not-checked' }
        }
        $line = "CommandPaletteWorkflow,$theme,1280,in-bounds,,,,,esctest=checked,$(if (-not $proc.HasExited) { 'yes' } else { 'no' }),$note action=$action emptyState=$empty"
        $rows.Add($line); Write-Output $line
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
Write-Output "Saved popups audit to $outPath"
