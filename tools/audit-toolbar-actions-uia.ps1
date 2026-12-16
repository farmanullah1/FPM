# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Floating toolbar live actions and perf trace (--toolbar-only).
    Measures startup time, working set and handle count, hover-expands the docked strip,
    invokes Boost from memory ring and Quick tools in Light and Dark, and verifies responsiveness.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbar-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ToolbarActionsWin32 {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-Button($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Invoke-Button($Button) {
    $pat = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    return $false
}

function Stop-DevApp($proc) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Step,StartupMs,WorkingSetMB,Handles,Focusable,Unnamed,Responsive,Result,Notes')

foreach ($theme in @('Light', 'Dark')) {
    $tArg = $theme.ToLowerInvariant()
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--toolbar-only', '--theme', $tArg -PassThru
    try {
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 30
        $sw.Stop()
        if (-not $win) { throw "FloatingToolbar window did not appear for $theme" }
        Start-Sleep -Milliseconds 800

        $pInfo = Get-Process -Id $proc.Id
        $wsMb = [math]::Round($pInfo.WorkingSet64 / 1MB, 2)
        $handles = $pInfo.HandleCount
        $startupMs = $sw.ElapsedMilliseconds

        $rect = $win.Current.BoundingRectangle
        [void][ToolbarActionsWin32]::SetCursorPos([int]($rect.Left + $rect.Width / 2), [int]($rect.Top + $rect.Height / 2))
        Start-Sleep -Milliseconds 700

        $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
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
        $responsive = (-not $proc.HasExited)
        $rows.Add("$theme,PerfAndExpand,$startupMs,$wsMb,$handles,$focusable,$unnamed,$responsive,$(if ($responsive -and $unnamed -eq 0) {'PASS'} else {'FAIL'}),Expanded $($win.Current.BoundingRectangle.Width)x$($win.Current.BoundingRectangle.Height)")

        $boostBtn = Find-Button $win 'Boost from memory ring'
        if (-not $boostBtn) { throw "Boost from memory ring button not found for $theme" }
        $boostInvoked = Invoke-Button $boostBtn
        Start-Sleep -Milliseconds 800
        $pInfo2 = Get-Process -Id $proc.Id
        $wsMb2 = [math]::Round($pInfo2.WorkingSet64 / 1MB, 2)
        $responsive2 = (-not $proc.HasExited)
        $rows.Add("$theme,InvokeBoost,$startupMs,$wsMb2,$($pInfo2.HandleCount),$focusable,$unnamed,$responsive2,$(if ($boostInvoked -and $responsive2) {'PASS'} else {'FAIL'}),Boost invoked=$boostInvoked")

        $quickBtn = Find-Button $win 'Quick tools'
        if (-not $quickBtn) { throw "Quick tools button not found for $theme" }
        $quickInvoked = Invoke-Button $quickBtn
        Start-Sleep -Milliseconds 500
        $pInfo3 = Get-Process -Id $proc.Id
        $wsMb3 = [math]::Round($pInfo3.WorkingSet64 / 1MB, 2)
        $responsive3 = (-not $proc.HasExited)
        $rows.Add("$theme,InvokeQuickTools,$startupMs,$wsMb3,$($pInfo3.HandleCount),$focusable,$unnamed,$responsive3,$(if ($quickInvoked -and $responsive3) {'PASS'} else {'FAIL'}),QuickTools invoked=$quickInvoked")

        Write-Output "Toolbar ($theme): startup=${startupMs}ms ws=${wsMb}MB handles=$handles boost=$boostInvoked quickTools=$quickInvoked responsive=$responsive3"
    } finally {
        Stop-DevApp $proc
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved toolbar actions audit to $outPath"
