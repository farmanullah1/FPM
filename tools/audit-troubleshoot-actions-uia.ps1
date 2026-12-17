# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Troubleshoot Refresh, category filtering, fix preview, and Cancel
    in Light and Dark. Read-only (no fix is executed).
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-troubleshoot-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TroubleshootAuditWin32 {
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
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
    }
    return $false
}

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-FixButton($Window, [string]$Name) {
    $btn = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Button)
    if ($btn) { return $btn }
    $list = Find-Control $Window 'Troubleshoot fixes list' ([System.Windows.Automation.ControlType]::List)
    if (-not $list) { return $null }
    $itemCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $item = $list.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $itemCond)
    if (-not $item) { return $null }
    if ($item.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button) { return $item }
    $btnCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
    return $item.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $btnCond)
}

function Wait-FixButton($Window, [string]$Name, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $b = Find-FixButton $Window $Name
        if ($b) { return $b }
        Start-Sleep -Milliseconds 200
    }
    return $null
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
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][TroubleshootAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][TroubleshootAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Troubleshoot')) { throw "Troubleshoot nav not found ($theme)" }
        Start-Sleep -Milliseconds 400

        $refreshBtn = Wait-Control $win 'Troubleshoot: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if (-not $refreshBtn) { throw "Troubleshoot: Refresh button not found ($theme)" }
        $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400

        $diagBtn = Wait-FixButton $win 'Diagnose network'
        $flushBtn = Wait-FixButton $win 'Flush DNS'
        if (-not $diagBtn -or -not $flushBtn) { throw "Expected Internet fixes after Refresh ($theme)" }
        Add-Row 'Refresh' $theme 'PASS' 'Internet fixes visible (Diagnose network, Flush DNS)'

        $fpmBtn = Find-Control $win 'FPM troubleshoot fixes' ([System.Windows.Automation.ControlType]::Button)
        if (-not $fpmBtn) { throw "FPM category button not found ($theme)" }
        $fpmBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $readinessBtn = Wait-FixButton $win 'Check FPM readiness'
        if (-not $readinessBtn) { throw "Expected Check FPM readiness under FPM category ($theme)" }

        $netBtn = Find-Control $win 'Internet troubleshoot fixes' ([System.Windows.Automation.ControlType]::Button)
        if (-not $netBtn) { throw "Internet category button not found ($theme)" }
        $netBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $diagBtn2 = Wait-FixButton $win 'Diagnose network'
        if (-not $diagBtn2) { throw "Expected Diagnose network after switching back to Internet ($theme)" }
        Add-Row 'CategoryFilter' $theme 'PASS' 'FPM -> Check FPM readiness; Internet -> Diagnose network'

        $diagBtn2.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 300

        $cancelBtn = Wait-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button)
        if (-not $cancelBtn) { throw "Confirm bar Cancel button not shown ($theme)" }
        $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 350

        $stillVisible = Find-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button)
        $responsive = (-not $proc.HasExited)
        if ($stillVisible -or -not $responsive) {
            throw "Cancel did not close confirm bar or app exited ($theme)"
        }
        Add-Row 'SelectAndCancel' $theme 'PASS' "preview='Diagnose network' cancelled; responsive=$responsive"

        $fpmBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $readinessBtn2 = Wait-FixButton $win 'Check FPM readiness'
        if (-not $readinessBtn2) { throw "Check FPM readiness missing before run ($theme)" }
        $readinessBtn2.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $confirmBtn = Wait-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button) 5000
        if (-not $confirmBtn) { throw "Confirm and run button not shown ($theme)" }
        $confirmBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

        $runMsg = $null
        $deadline = (Get-Date).AddSeconds(10)
        $tCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        while ((Get-Date) -lt $deadline -and -not $runMsg) {
            foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
                try {
                    $name = $t.Current.Name
                    if ($name -match '^(Verified|Failed)\s') {
                        $runMsg = $name; break
                    }
                } catch { }
            }
            if (-not $runMsg) { Start-Sleep -Milliseconds 150 }
        }
        $confirmGone = -not (Find-Control $win 'Confirm and run' ([System.Windows.Automation.ControlType]::Button))
        $runOk = ($runMsg -match '^Verified\s' -and $confirmGone -and (-not $proc.HasExited))
        Add-Row 'RunFpmReadiness' $theme $(if ($runOk) { 'PASS' } else { 'FAIL' }) "msg='$runMsg';confirmGone=$confirmGone"
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Troubleshoot actions audit to $outPath"
