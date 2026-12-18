# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    UIA feature audit probe for V9-90: visits every nav rail page in Light and Dark
    across 360/460/640/1280 widths, counting elements, focusables, and unnamed focusables.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-90-uia-audit.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$heights = @{ 360 = 640; 460 = 680; 640 = 800; 1280 = 900 }
$widths = @(360, 460, 640, 1280)
$themes = @('Light', 'Dark')
$pages = @(
    'Home', 'Process', 'Protection', 'Troubleshoot', 'Storage', 'Apps',
    'Deep uninstall', 'Startup', 'Files', 'Downloads', 'App updates',
    'Restore', 'Agents', 'Toolbox', 'Settings', 'Feedback'
)

function Find-DevWindow([int]$ProcessId, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) {
            if ($w.Current.Name -eq 'FPM DEV') { return $w }
        }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Select-Page($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select()
            return $true
        }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
            $pat.Invoke()
            return $true
        }
    }
    return $false
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Page,Theme,Navigated,TotalElements,Focusable,UnnamedFocusable,WidthsTested')

foreach ($theme in $themes) {
    # Keep the pointer outside the window so a transient WPF hover tooltip popup
    # cannot count as an unnamed focusable element.
    [void][AuditWin32]::SetCursorPos(0, 0)
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-DevWindow -ProcessId $proc.Id
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle

        # Keep at 1280 while navigating rail so all rail items are visible
        [void][AuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 250

        foreach ($page in $pages) {
            [void][AuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            Start-Sleep -Milliseconds 120
            $ok = Select-Page $win $page
            Start-Sleep -Milliseconds 800

            $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
            $focusable = 0
            $unnamed = 0
            foreach ($el in $all) {
                try {
                    $c = $el.Current
                    if ($c.IsKeyboardFocusable) {
                        # WPF opens a transient tooltip/popup host window (ClassName 'Popup');
                        # it is framework chrome, not an addressable app control.
                        if ($c.ClassName -eq 'Popup' -and $c.ControlType -eq [System.Windows.Automation.ControlType]::Window) { continue }
                        $focusable++
                        if ([string]::IsNullOrWhiteSpace($c.Name)) { $unnamed++ }
                    }
                } catch { }
            }

            $widthsOk = 0
            foreach ($w in $widths) {
                [void][AuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $w, $heights[$w], 0x0040)
                Start-Sleep -Milliseconds 120
                if (-not $proc.HasExited) { $widthsOk++ }
            }

            $line = "$page,$theme,$ok,$($all.Count),$focusable,$unnamed,$widthsOk/4"
            $rows.Add($line)
            Write-Output $line
        }
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 500
        if (-not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved UIA audit to $outPath"
