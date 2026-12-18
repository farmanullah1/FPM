# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Health check live actions in Light and Dark.
    Starts the check, cancels while running, runs Check again to completion,
    then invokes Optimize now and verifies it opens the Deep cleanup window.
    Nothing is deleted by Deep cleanup: the window is closed before any confirm.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-health-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class HealthAuditWin32 {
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

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-OptimizeButton($Window) {
    $buttonCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($b in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $buttonCond)) {
        try {
            if ($b.Current.Name -like 'Optimize now*') { return $b }
        } catch { }
    }
    return $null
}

function Wait-Name($Window, [string]$Name, [int]$Seconds = 12) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $el = Find-ByName $Window $Name
        if ($el) { return $el }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        } catch { }
    }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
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
    [void][HealthAuditWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--health-smoke' -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Health check' -TimeoutSeconds 30
        if (-not $win) { throw "Health check window did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][HealthAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)

        # 1. Cancel while running.
        $cancel = Wait-Name $win 'Cancel health check' 4
        if (-not $cancel) {
            Add-Row 'CancelDuringRun' $theme 'FAIL' 'cancel button not found while running'
        } else {
            $ip = $null
            if (-not $cancel.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
                Add-Row 'CancelDuringRun' $theme 'FAIL' 'cancel button has no InvokePattern'
            } else {
                $ip.Invoke()
                $incomplete = Wait-Name $win 'Check incomplete' 6
                $cancelGone = -not (Find-ByName $win 'Cancel health check')
                if ($incomplete -and $cancelGone) {
                    Add-Row 'CancelDuringRun' $theme 'PASS' 'Check incomplete shown; cancel button hidden'
                    $unchecked = Wait-TextMatch $win 'run ended before this stage' 5000
                    if ($unchecked -and -not $proc.HasExited) {
                        Add-Row 'CancelUncheckedCards' $theme 'PASS' $unchecked
                    } else {
                        Add-Row 'CancelUncheckedCards' $theme 'FAIL' "unchecked=$([bool]$unchecked);responsive=$(-not $proc.HasExited)"
                    }
                } else {
                    Add-Row 'CancelDuringRun' $theme 'FAIL' "incomplete=$([bool]$incomplete);cancelGone=$cancelGone"
                }
            }
        }

        # 2. Check again to completion.
        $again = Find-ByName $win 'Check again'
        if (-not $again) {
            Add-Row 'CheckAgainComplete' $theme 'FAIL' 'Check again button not found'
        } else {
            $ip = $null
            if ($again.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke() } else { $again.Invoke() }
            # The completion title is not exposed in the UIA tree. A completed run leaves no
            # Cancel button and no 'Check incomplete' / 'Check stopped' label, while Check again stays.
            $started = $false
            $ended = $false
            $deadline = (Get-Date).AddSeconds(20)
            while ((Get-Date) -lt $deadline) {
                Start-Sleep -Milliseconds 250
                $cancelNow = Find-ByName $win 'Cancel health check'
                if ($cancelNow) { $started = $true; continue }
                if (-not $started) { continue }
                $incomplete = Find-ByName $win 'Check incomplete'
                $stopped = Find-ByName $win 'Check stopped'
                if (-not $incomplete -and -not $stopped -and (Find-ByName $win 'Check again')) {
                    $ended = $true
                    break
                }
            }
            if ($started -and $ended) {
                Add-Row 'CheckAgainComplete' $theme 'PASS' 'second run started, ended without incomplete/stopped label, Check again shown'
            } else {
                Add-Row 'CheckAgainComplete' $theme 'FAIL' "started=$started;ended=$ended"
            }
        }

        # 3. Optimize now hands off to Deep cleanup (closed without confirming).
        $optimize = Find-OptimizeButton $win
        if (-not $optimize) {
            Add-Row 'OptimizeHandsOff' $theme 'FAIL' 'Optimize now button not found'
        } elseif (-not $optimize.Current.IsEnabled) {
            Add-Row 'OptimizeHandsOff' $theme 'SKIPPED' "disabled at zero selection ('$($optimize.Current.Name)')"
        } else {
            $label = $optimize.Current.Name
            $ip = $null
            $invoked = $false
            if ($optimize.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke(); $invoked = $true }
            if (-not $invoked) {
                Add-Row 'OptimizeHandsOff' $theme 'FAIL' 'Optimize now button has no InvokePattern'
            } else {
                $cleanup = Find-Window -ProcessId $proc.Id -Title 'FPM - Deep cleanup' -TimeoutSeconds 12
                if ($cleanup) {
                    $wp = $null
                    if ($cleanup.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                    Start-Sleep -Milliseconds 400
                    Add-Row 'OptimizeHandsOff' $theme 'PASS' "Deep cleanup opened from '$label' and closed without confirming"
                } else {
                    Add-Row 'OptimizeHandsOff' $theme 'FAIL' "Deep cleanup did not open from '$label'"
                }
            }
        }
    } catch {
        Write-Output "ERROR HealthActions $theme $($_.Exception.Message)"
        $rows.Add("HealthActions,$theme,FAIL,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved health actions audit to $outPath"
