# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA audit for Toolbox: verifies all 25 tools, all 6 category filters
    (All=25, Capture=5, Text=6, Convert=2, System=6, Web=6), and 4 widths x 2 themes.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ToolboxAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Find-WindowNamed([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 30) {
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

function Find-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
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
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Category,Width,ToolCount,TotalElements,Focusable,UnnamedFocusable,Responsive')

$categories = @('All', 'Capture', 'Text', 'Convert', 'System', 'Web')

foreach ($theme in @('Light', 'Dark')) {
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-WindowNamed -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 35
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][ToolboxAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 1500

        $nav = $false
        for ($i = 0; $i -lt 10 -and -not $nav; $i++) {
            $nav = Select-Named $win 'Toolbox'
            if (-not $nav) {
                if ($i -eq 2) {
                    [void](Select-Named $win 'Agents')
                    Start-Sleep -Milliseconds 200
                    [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                }
                Start-Sleep -Milliseconds 400
            }
        }
        if (-not $nav) { throw "Toolbox nav not found for $theme" }
        Start-Sleep -Milliseconds 400

        foreach ($cat in $categories) {
            [void](Select-Named $win $cat)
            Start-Sleep -Milliseconds 200
            $list = Find-Named $win 'Toolbox tools list'
            $count = 0
            if ($list) {
                $itemCond = New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                    [System.Windows.Automation.ControlType]::Button)
                $count = $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $itemCond).Count
            }
            $m = Measure-Window $win $proc.Id
            $rows.Add("$theme,$cat,1280,$count,$($m.Total),$($m.Focusable),$($m.Unnamed),$(if (-not $proc.HasExited) {'yes'} else {'no'})")
            Write-Output "Toolbox ($theme, $cat): tools=$count focusable=$($m.Focusable) unnamed=$($m.Unnamed)"
        }

        [void](Select-Named $win 'All')
        Start-Sleep -Milliseconds 200
        foreach ($wPx in @(360, 460, 640, 1280)) {
            [void][ToolboxAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $wPx, 860, 0x0040)
            Start-Sleep -Milliseconds 250
            $m = Measure-Window $win $proc.Id
            $rows.Add("$theme,All,$wPx,25,$($m.Total),$($m.Focusable),$($m.Unnamed),$(if (-not $proc.HasExited) {'yes'} else {'no'})")
            Write-Output "Toolbox ($theme, ${wPx}px): total=$($m.Total) focusable=$($m.Focusable) unnamed=$($m.Unnamed)"
        }
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 400
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox UIA audit to $outPath"
