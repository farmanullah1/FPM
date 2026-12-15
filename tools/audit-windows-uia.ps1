# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe for secondary windows: Health check, Deep cleanup and the floating toolbar.
    Opens each surface in dev mode, resizes across 360/460/640/1280 in Light and Dark, and
    records elements, focusables and unnamed focusables.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-windows-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class WindowsAuditWin32 {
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
$surfaces = @(
    @{ Name = 'HealthCheck'; Arg = '--health-smoke'; Title = 'FPM - Health check' },
    @{ Name = 'DeepCleanup'; Arg = '--cleanup-smoke'; Title = 'FPM - Deep cleanup' }
)

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) { if ($w.Current.Name -eq $Title) { return $w } }
        Start-Sleep -Milliseconds 300
    }
    return $null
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
    $rect = $Window.Current.BoundingRectangle
    return [pscustomobject]@{
        Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed
        FocusInside = $focusInside; ActualWidth = [int]$rect.Width; ActualHeight = [int]$rect.Height
        Left = $rect.X; Top = $rect.Y
    }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,RequestedWidth,ActualWidth,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,Responsive')

function Add-Row([string]$surface, [string]$theme, [string]$requested, $m, [bool]$alive) {
    $responsive = if ($alive) { 'yes' } else { 'no' }
    $line = "$surface,$theme,$requested,$($m.ActualWidth),$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$responsive"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    # Keep the pointer away from the toolbar strip and window so hover and tooltips stay quiet.
    [void][WindowsAuditWin32]::SetCursorPos(400, 10)
    foreach ($surface in $surfaces) {
        $argsList = @('--dev', '--no-splash', '--theme', $theme.ToLowerInvariant(), $surface.Arg)
        $proc = Start-Process -FilePath $exe -ArgumentList $argsList -PassThru
        try {
            $win = Find-Window -ProcessId $proc.Id -Title $surface.Title -TimeoutSeconds 30
            if (-not $win) { throw "$($surface.Name) window did not appear for $theme" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][WindowsAuditWin32]::SetForegroundWindow($hwnd)
            if ($surface.Name -eq 'HealthCheck') {
                # Early sample catches the running state; then let the check finish for the rest.
                Start-Sleep -Milliseconds 700
                $running = Measure-Window $win $proc.Id
                Add-Row 'HealthCheck-Running' $theme '1280' $running (-not $proc.HasExited)
                Start-Sleep -Milliseconds 4500
            } else {
                Start-Sleep -Milliseconds 1200
            }
            foreach ($width in $widths) {
                [void][WindowsAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $width, $heights[$width], 0x0040)
                Start-Sleep -Milliseconds 350
                $m = Measure-Window $win $proc.Id
                Add-Row $surface.Name $theme "$width" $m (-not $proc.HasExited)
            }
            $wp = $null
            if ($win.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
            Start-Sleep -Milliseconds 400
        } catch {
            Write-Output "ERROR $($surface.Name),$theme,$($_.Exception.Message)"
            $rows.Add("$($surface.Name),$theme,ERROR,$($_.Exception.Message)")
        } finally {
            Stop-Instance $proc.Id
        }
    }

    # Floating toolbar: docked strip first, then the expanded drawer while the pointer rests on the tab.
    [void][WindowsAuditWin32]::SetCursorPos(400, 10)
    Start-Sleep -Milliseconds 200
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--toolbar-only' -PassThru
    try {
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 30
        if (-not $win) { throw "FloatingToolbar window did not appear for $theme" }
        Start-Sleep -Milliseconds 2500
        $tab = Measure-Window $win $proc.Id
        Add-Row 'FloatingToolbarCollapsed' $theme 'auto' $tab (-not $proc.HasExited)
        [void][WindowsAuditWin32]::SetCursorPos([int]($tab.Left + $tab.ActualWidth / 2), [int]($tab.Top + $tab.ActualHeight / 2))
        Start-Sleep -Milliseconds 700
        $expanded = Measure-Window $win $proc.Id
        Add-Row 'FloatingToolbarExpanded' $theme 'auto' $expanded (-not $proc.HasExited)
    } catch {
        Write-Output "ERROR FloatingToolbar,$theme,$($_.Exception.Message)"
        $rows.Add("FloatingToolbar,$theme,ERROR,$($_.Exception.Message)")
    } finally {
        [void][WindowsAuditWin32]::SetCursorPos(400, 10)
        Stop-Instance $proc.Id
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved windows audit to $outPath"
