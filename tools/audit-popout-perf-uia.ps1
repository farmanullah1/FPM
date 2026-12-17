# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Perf trace (open latency ms, working set MB, handles, responsiveness)
    for Command Palette, a Pop-out window (Health score), HelpSheet, and ExitDialog (--exit-smoke)
    in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-popout-perf-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class PopoutPerfWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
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
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-ById($Root, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ByName($Root, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-Control($Root, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,OpenMs,WorkingSetMB,Handles,Responsive,Result')

function Record-Row([string]$surface, [string]$theme, [long]$ms, [int]$procId, [bool]$ok) {
    $pInfo = Get-Process -Id $procId
    $wsMb = [math]::Round($pInfo.WorkingSet64 / 1MB, 2)
    $handles = $pInfo.HandleCount
    $resp = (-not $pInfo.HasExited)
    $res = if ($ok -and $resp) { 'PASS' } else { 'FAIL' }
    $line = "$surface,$theme,$ms,$wsMb,$handles,$resp,$res"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    $tArg = $theme.ToLowerInvariant()
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $tArg -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][PopoutPerfWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][PopoutPerfWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        try { $win.SetFocus() } catch { }

        # 1. Command Palette
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        $box = $null
        $dl = (Get-Date).AddSeconds(5)
        while ((Get-Date) -lt $dl -and -not $box) {
            Start-Sleep -Milliseconds 100
            $box = Find-ById $win 'PaletteQuery'
        }
        $sw.Stop()
        Record-Row 'CommandPalette' $theme $sw.ElapsedMilliseconds $proc.Id ($null -ne $box)

        # 2. Pop-out window (Health score)
        if ($box) {
            $vp = $box.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
            $vp.SetValue('Open Health score window')
            Start-Sleep -Milliseconds 280
            $box.SetFocus()
            Start-Sleep -Milliseconds 120
            $sw2 = [System.Diagnostics.Stopwatch]::StartNew()
            [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
            $pop = Find-Window -ProcessId $proc.Id -Title 'FPM - Health score' -TimeoutSeconds 12
            $sw2.Stop()
            Record-Row 'PopoutHealthScore' $theme $sw2.ElapsedMilliseconds $proc.Id ($null -ne $pop)
            if ($pop) {
                $pop.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close()
                Start-Sleep -Milliseconds 300
            }
        }

        # 3. HelpSheet (Ctrl+/)
        $homeNav = Find-ByName $win 'Home'
        if ($homeNav) { try { $homeNav.SetFocus() } catch { } }
        [void][PopoutPerfWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 250
        $sw3 = [System.Diagnostics.Stopwatch]::StartNew()
        [System.Windows.Forms.SendKeys]::SendWait('^/')
        $helpContent = $null
        $dl3 = (Get-Date).AddSeconds(5)
        while ((Get-Date) -lt $dl3 -and -not $helpContent) {
            Start-Sleep -Milliseconds 100
            $helpContent = Find-ByName $win 'Help sheet content'
        }
        $sw3.Stop()
        Record-Row 'HelpSheet' $theme $sw3.ElapsedMilliseconds $proc.Id ($null -ne $helpContent)
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 300
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }

    # 4. ExitDialog (--exit-smoke)
    $procExit = $null
    try {
        $sw4 = [System.Diagnostics.Stopwatch]::StartNew()
        $procExit = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--exit-smoke', '--theme', $tArg -PassThru
        $cancelBtn = $null
        $dl4 = (Get-Date).AddSeconds(20)
        while ((Get-Date) -lt $dl4 -and -not $cancelBtn) {
            Start-Sleep -Milliseconds 150
            $root = [System.Windows.Automation.AutomationElement]::RootElement
            $cond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $procExit.Id)
            foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
                $c = Find-Control $w 'Cancel' ([System.Windows.Automation.ControlType]::Button)
                if ($c) { $cancelBtn = $c; break }
            }
        }
        $sw4.Stop()
        Record-Row 'ExitDialog' $theme $sw4.ElapsedMilliseconds $procExit.Id ($null -ne $cancelBtn)
        if ($cancelBtn) {
            $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 300
        }
    } finally {
        if ($procExit) { Stop-Instance $procExit.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved popout & dialog perf audit to $outPath"
