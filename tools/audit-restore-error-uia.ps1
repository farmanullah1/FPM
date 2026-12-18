# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Restore failed restore-point request in Light and Dark.
    Copies the built app into artifacts, removes FPM.Helper.exe from the copy, starts
    the copy, opens Restore, accepts the confirmation dialog and verifies the failed
    request message. No UAC prompt appears and no restore point is created.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-restore-error-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class RestoreErrorWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr state);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public static IntPtr[] WindowsOf(uint wanted) {
        var handles = new List<IntPtr>();
        EnumWindows((handle, state) => {
            uint owner;
            GetWindowThreadProcessId(handle, out owner);
            if (owner == wanted && IsWindowVisible(handle)) handles.Add(handle);
            return true;
        }, IntPtr.Zero);
        return handles.ToArray();
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$sourceExe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$sourceDir = Split-Path -Parent $sourceExe
$outPath = Join-Path $repoRoot $OutCsv
$workRoot = Join-Path $repoRoot 'artifacts/restore-missing-helper'
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

if (Test-Path $workRoot) { Remove-Item -Recurse -Force $workRoot }
New-Item -ItemType Directory -Force $workRoot | Out-Null
foreach ($item in Get-ChildItem -LiteralPath $sourceDir) {
    Copy-Item -LiteralPath $item.FullName -Destination $workRoot -Recurse -Force
}
$copiedHelper = Join-Path $workRoot 'FPM.Helper.exe'
if (Test-Path $copiedHelper) { Remove-Item -LiteralPath $copiedHelper -Force }
$exe = Join-Path $workRoot 'FPM.exe'
$helperHidden = -not (Test-Path (Join-Path $workRoot 'FPM.Helper.exe'))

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

function Wait-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 8) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [RestoreErrorWin32]::WindowsOf([uint32]$ProcessId)) {
            try {
                $el = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
                if ($el.Current.Name -match $Pattern) { return $el }
            } catch { }
        }
        Start-Sleep -Milliseconds 200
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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            try {
                if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
            } catch { }
        }
    } catch { }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Get-ListCount($Window, [string]$Name) {
    $list = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::List)
    if (-not $list) { return -1 }
    $all = $list.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)
    return $all.Count
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Theme,Result,Responsive,Note')
function Add-Row([string]$check, [string]$theme, [bool]$ok, $proc, [string]$note) {
    $resp = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $safe = $note -replace ',', ';'
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$safe"
    $rows.Add($line); Write-Output $line
}

$failurePattern = '^Restore point request failed: The elevated helper is missing from the application folder\. Rebuild or reinstall the app\.$'

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][RestoreErrorWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][RestoreErrorWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][RestoreErrorWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            if (-not (Select-Nav $win 'Restore')) { throw "Restore nav not found ($theme)" }
            Start-Sleep -Milliseconds 700

            $createBtn = Wait-Control $win 'Create a System Restore point' ([System.Windows.Automation.ControlType]::Button) 10000
            if (-not $createBtn) { throw "Create a System Restore point button not found ($theme)" }

            $noticeBefore = Wait-TextMatch $win '^No restore point created through FPM\.$' 3000
            $pointsBefore = Get-ListCount $win 'Restore points list'

            $createBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $dialog = Wait-Window $proc.Id '^Create a restore point\?$' 8
            if (-not $dialog) {
                Add-Row 'RestorePointRequestFailed' $theme $false $proc 'confirmation dialog did not appear'
                continue
            }

            $yesBtn = Find-Control $dialog 'Yes' ([System.Windows.Automation.ControlType]::Button)
            if (-not $yesBtn) {
                $buttonCond = New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                    [System.Windows.Automation.ControlType]::Button)
                foreach ($b in $dialog.FindAll([System.Windows.Automation.TreeScope]::Descendants, $buttonCond)) {
                    if ($b.Current.Name -match 'Yes') { $yesBtn = $b; break }
                }
            }
            if (-not $yesBtn) {
                [void][RestoreErrorWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
                [System.Windows.Forms.SendKeys]::SendWait('%y')
            } else {
                [void][RestoreErrorWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
                $yesBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            }

            $failed = Wait-TextMatch $win $failurePattern 10000
            $enDeadline = (Get-Date).AddSeconds(8)
            while (-not $createBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 150 }
            $noticeAfter = Find-TextMatch $win '^No restore point created through FPM\.$'
            $pointsAfter = Get-ListCount $win 'Restore points list'
            $ok1 = $helperHidden -and ($failed -match $failurePattern) -and $createBtn.Current.IsEnabled -and (-not $proc.HasExited)
            Add-Row 'RestorePointRequestFailed' $theme $ok1 $proc "helperHidden=$helperHidden;status='$($failed -replace ',', ';')';createEnabled=$($createBtn.Current.IsEnabled)"

            $ok2 = [bool]$noticeBefore -and [bool]$noticeAfter -and ($pointsBefore -eq $pointsAfter) -and (-not $proc.HasExited)
            Add-Row 'NoRestorePointRecorded' $theme $ok2 $proc "noticeKept=$([bool]$noticeAfter);pointsBefore=$pointsBefore;pointsAfter=$pointsAfter"
        } catch {
            Add-Row 'RestoreError' $theme $false $proc $_.Exception.Message
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $workRoot) { Remove-Item -Recurse -Force $workRoot -ErrorAction SilentlyContinue }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Restore error audit to $outPath"
