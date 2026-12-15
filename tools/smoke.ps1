# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-91 UIA smoke test: visits every nav rail page, opens/closes popups,
    switches theme & width 3x, and optionally verifies the forced crash dialog.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [switch]$VerifyCrashDialog
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SmokeWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path

$pages = @(
    'Home', 'Process', 'Protection', 'Troubleshoot', 'Storage', 'Apps',
    'Deep uninstall', 'Startup', 'Files', 'Downloads', 'App updates',
    'Restore', 'Agents', 'Toolbox', 'Settings', 'Feedback'
)
$widths = @(360, 640, 1280)
$heights = @{ 360 = 640; 640 = 800; 1280 = 900 }

function Find-WindowByTitle([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 250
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

for ($cycle = 1; $cycle -le 3; $cycle++) {
    $theme = if ($cycle % 2 -eq 1) { 'light' } else { 'dark' }
    $width = $widths[($cycle - 1) % $widths.Count]
    Write-Output "Smoke cycle $cycle/3 (theme=$theme, width=$width)..."

    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme -PassThru
    try {
        $win = Find-WindowByTitle -ProcessId $proc.Id -Title 'FPM DEV'
        if (-not $win) { throw "FPM DEV did not appear in cycle $cycle." }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle

        # Visit all pages at 1280 first on cycle 1, and cycle widths across passes
        [void][SmokeWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 150

        foreach ($p in $pages) {
            $navigated = $false
            for ($attempt = 0; $attempt -lt 6 -and -not $navigated; $attempt++) {
                $navigated = Select-Page $win $p
                if (-not $navigated) { Start-Sleep -Milliseconds 150 }
            }
            if (-not $navigated) { throw "Failed to navigate to '$p' in cycle $cycle." }
            Start-Sleep -Milliseconds 120
            if ($proc.HasExited) { throw "FPM exited unexpectedly on '$p' (exit $($proc.ExitCode))." }
        }

        # Resize to target cycle width
        [void][SmokeWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $width, $heights[$width], 0x0040)
        Start-Sleep -Milliseconds 150

        # Open & close Command Palette (Ctrl+K / Esc) and Shortcuts (Ctrl+/ / Esc)
        [void][SmokeWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 100
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        Start-Sleep -Milliseconds 150
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 100
        [System.Windows.Forms.SendKeys]::SendWait('^/')
        Start-Sleep -Milliseconds 150
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 100

        if ($proc.HasExited) { throw "FPM exited unexpectedly during popup toggle in cycle $cycle." }
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 400
        if (-not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

if ($VerifyCrashDialog) {
    Write-Output 'Verifying forced crash dialog (--dev --force-crash)...'
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--force-crash' -PassThru
    try {
        $crashWin = Find-WindowByTitle -ProcessId $proc.Id -Title 'FPM ran into an unexpected error' -TimeoutSeconds 30
        if (-not $crashWin) { throw 'Crash dialog did not appear for --force-crash.' }

        $reportCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, 'Redacted crash report')
        $reportEl = $crashWin.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $reportCond)
        if (-not $reportEl) { throw 'Redacted crash report box not found.' }
        $valPat = $reportEl.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $reportText = $valPat.Current.Value
        if ($reportText -notmatch 'V9-91 forced crash verification') {
            throw 'Forced crash message missing from crash dialog.'
        }

        $closeCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, 'Close')
        $closeBtn = $crashWin.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $closeCond)
        if (-not $closeBtn) { throw 'Close button not found on crash dialog.' }
        $closeBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400
        Write-Output 'Forced crash dialog verified and closed cleanly.'
    } finally {
        if (-not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

Write-Output 'Smoke test PASSED.'
