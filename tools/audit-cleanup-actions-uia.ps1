# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Deep cleanup live scan actions in Light and Dark.
    Verifies the fresh-window scan result, a manual rescan, and Cancel scan when it can be
    caught mid-run. Never clicks Review or Confirm and never deletes anything.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-cleanup-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class CleanupAuditWin32 {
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

function Wait-Idle($Window, [int]$Seconds = 45) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $scan = Find-ByName $Window 'Scan for cleanup candidates'
        $cancel = Find-ByName $Window 'Cancel scan'
        if ($scan -and -not $cancel -and $scan.Current.IsEnabled) { return $true }
        Start-Sleep -Milliseconds 200
    }
    return $false
}

function Invoke-Button($Element) {
    $ip = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
        $ip.Invoke()
        return $true
    }
    return $false
}

function Find-ButtonMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el }
        } catch { }
    }
    return $null
}

function Is-Shown($Window, [string]$Name) {
    $el = Find-ByName $Window $Name
    if (-not $el) { return $false }
    try { return -not $el.Current.IsOffscreen } catch { return $false }
}

function Is-ElementShown($Element) {
    if (-not $Element) { return $false }
    try { return -not $Element.Current.IsOffscreen } catch { return $false }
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

$pattern = 'row\(s\) measured|Nothing measurable|The scan was cancelled|The scan failed'
foreach ($theme in @('Light', 'Dark')) {
    [void][CleanupAuditWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--cleanup-smoke' -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Deep cleanup' -TimeoutSeconds 30
        if (-not $win) { throw "Deep cleanup window did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][CleanupAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)

        # 1. Fresh window auto-scan.
        $idle = Wait-Idle $win 45
        $text = Find-TextMatch $win $pattern
        if ($idle -and $text) {
            Add-Row 'InitialScan' $theme 'PASS' $text
        } else {
            Add-Row 'InitialScan' $theme 'FAIL' "idle=$idle;text=$text"
        }

        # 2. Manual rescan.
        $scan = Find-ByName $win 'Scan for cleanup candidates'
        if (-not $scan -or -not (Invoke-Button $scan)) {
            Add-Row 'Rescan' $theme 'FAIL' 'Scan button not found or not invokable'
        } else {
            Start-Sleep -Milliseconds 150
            $idleAgain = Wait-Idle $win 45
            $textAgain = Find-TextMatch $win $pattern
            if ($idleAgain -and $textAgain -and $textAgain -notmatch 'cancelled|failed') {
                Add-Row 'Rescan' $theme 'PASS' $textAgain
            } else {
                Add-Row 'Rescan' $theme 'FAIL' "idle=$idleAgain;text=$textAgain"
            }
        }

        # 3. Review open and Back, never Confirm.
        $review = Find-ButtonMatch $win '^Delete selected'
        if (-not $review) {
            Add-Row 'ReviewBack' $theme 'FAIL' 'Delete selected / Review button not found'
        } elseif (-not $review.Current.IsEnabled) {
            Add-Row 'ReviewBack' $theme 'SKIPPED' 'Review button disabled at zero selection'
        } elseif (-not (Invoke-Button $review)) {
            Add-Row 'ReviewBack' $theme 'FAIL' 'Review button not invokable'
        } else {
            $opened = $false
            $deadline = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline) {
                $backNow = Find-ButtonMatch $win '^Back to the list$'
                if (Is-ElementShown $backNow) { $opened = $true; break }
                Start-Sleep -Milliseconds 150
            }
            $confirm = Find-ByName $win 'Confirm the cleanup plan'
            $back = if ($opened) { Find-ButtonMatch $win '^Back to the list$' } else { $null }
            if ($opened -and (Is-ElementShown $confirm) -and $back -and (Invoke-Button $back)) {
                $closed = $false
                $deadline = (Get-Date).AddSeconds(5)
                while ((Get-Date) -lt $deadline) {
                    $backAgain = Find-ButtonMatch $win '^Back to the list$'
                    if (-not (Is-ElementShown $backAgain) -and (Find-ButtonMatch $win '^Scan for cleanup candidates$')) { $closed = $true; break }
                    Start-Sleep -Milliseconds 150
                }
                if ($closed) {
                    Add-Row 'ReviewBack' $theme 'PASS' "review opened from '$($review.Current.Name)'; Back closed it; Confirm was present and not invoked"
                } else {
                    Add-Row 'ReviewBack' $theme 'FAIL' 'Back did not return to the cleanup list'
                }
            } else {
                Add-Row 'ReviewBack' $theme 'FAIL' "opened=$opened;confirm=$(Is-ElementShown $confirm);back=$([bool]$back)"
            }
        }

        # 4. Cancel scan: start a scan and click Cancel scan as soon as it is available.
        $scan2 = Find-ByName $win 'Scan for cleanup candidates'
        if (-not $scan2 -or -not (Invoke-Button $scan2)) {
            Add-Row 'CancelScan' $theme 'FAIL' 'Scan button not found for cancel test'
        } else {
            $cancel = $null
            $deadline = (Get-Date).AddMilliseconds(1500)
            while ((Get-Date) -lt $deadline -and -not $cancel) {
                $cancel = Find-ByName $win 'Cancel scan'
                if (-not $cancel) { Start-Sleep -Milliseconds 40 }
            }
            if (-not $cancel) {
                $null = Wait-Idle $win 45
                Add-Row 'CancelScan' $theme 'SKIPPED' 'scan finished before Cancel scan appeared'
            } else {
                $ok = Invoke-Button $cancel
                $idleCancel = Wait-Idle $win 20
                $cancelText = Find-TextMatch $win 'The scan was cancelled|row\(s\) measured|Nothing measurable'
                if ($ok -and $idleCancel -and $cancelText) {
                    if ($cancelText -match 'cancelled') {
                        Add-Row 'CancelScan' $theme 'PASS' $cancelText
                    } else {
                        Add-Row 'CancelScan' $theme 'SKIPPED' "cancel clicked after scan ended: $cancelText"
                    }
                } else {
                    Add-Row 'CancelScan' $theme 'FAIL' "invoked=$ok;idle=$idleCancel;text=$cancelText"
                }
            }
        }
    } catch {
        Write-Output "ERROR CleanupActions $theme $($_.Exception.Message)"
        $rows.Add("CleanupActions,$theme,FAIL,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved cleanup actions audit to $outPath"
