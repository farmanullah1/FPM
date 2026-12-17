# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Restore page empty timeline filter state, restore-point
    status text, and Cancel in the Create a restore point confirmation dialog,
    in Light and Dark. No restore point is created and no setting is changed.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-restore-empty-cancel-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class RestoreEmptyWin32 {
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
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$filterNames = @('All', 'Cleanup', 'Debloat', 'Android', 'Startup', 'Hosts', 'Restore point')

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
    # The native MessageBox is not in the UIA root children here, so enumerate Win32 windows.
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [RestoreEmptyWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 7000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        }
    } catch { }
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

function Get-TimelineCount($Window) {
    $list = Find-ByName $Window 'Activity timeline list'
    if (-not $list) { return -1 }
    return $list.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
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
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$note"
    $rows.Add($line); Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][RestoreEmptyWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][RestoreEmptyWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][RestoreEmptyWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'Restore')) { throw "Restore nav not found ($theme)" }

        $refreshBtn = Wait-Control $win 'Restore: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if (-not $refreshBtn) { throw "Restore: Refresh button not found ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(8)
        while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 150 }
        $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 700

        $restoreStatus = Find-TextMatch $win '^System Protection status|^System Protection appears disabled|^Windows requires administrator permission|^No restore point created through FPM\.$'
        Add-Row 'Restore status or empty notice' $theme ([bool]$restoreStatus) $proc "status='$restoreStatus'"

        # Cancel the Create restore point confirmation dialog.
        $createBtn = Find-Control $win 'Create a System Restore point' ([System.Windows.Automation.ControlType]::Button)
        $cancelOk = $false; $cancelNote = ''
        if ($createBtn) {
            $createBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $dialog = Wait-Window $proc.Id '^Create a restore point\?$' 8
            if ($dialog) {
                # MessageBox is Yes/No with No as the default answer; No cancels the request.
                $noBtn = Find-Control $dialog 'No' ([System.Windows.Automation.ControlType]::Button)
                if (-not $noBtn) {
                    $buttonCond = New-Object System.Windows.Automation.PropertyCondition(
                        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                        [System.Windows.Automation.ControlType]::Button)
                    foreach ($b in $dialog.FindAll([System.Windows.Automation.TreeScope]::Descendants, $buttonCond)) {
                        if ($b.Current.Name -match 'No') { $noBtn = $b; break }
                    }
                }
                if ($noBtn) {
                    [void][RestoreEmptyWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
                    $noBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                } else {
                    [void][RestoreEmptyWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                $status = Wait-TextMatch $win '^Cancelled before requesting a restore point\.$' 5000
                $cancelOk = [bool]$status
                $cancelNote = "confirmationDialog=True;noButton=$([bool]$noBtn);status='$status'"
            } else {
                $cancelNote = "confirmation dialog did not appear"
            }
        } else {
            $cancelNote = "Create a System Restore point button not found"
        }
        Add-Row 'Restore cancel create point' $theme $cancelOk $proc $cancelNote

        # Empty timeline filter state.
        $timelineTab = Find-Control $win 'Undo and recovery tab' ([System.Windows.Automation.ControlType]::Button)
        if (-not $timelineTab) { throw "Undo and recovery tab not found ($theme)" }
        $timelineTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 500
        $filterBox = Wait-Control $win 'Restore timeline filter' ([System.Windows.Automation.ControlType]::ComboBox)
        if (-not $filterBox) { throw "Restore timeline filter not found ($theme)" }

        [void][RestoreEmptyWin32]::SetForegroundWindow([IntPtr]$win.Current.NativeWindowHandle)
        $filterBox.SetFocus()
        Start-Sleep -Milliseconds 200
        [System.Windows.Forms.SendKeys]::SendWait('{HOME}')
        Start-Sleep -Milliseconds 250
        $counts = New-Object System.Collections.Generic.List[string]
        $zero = New-Object System.Collections.Generic.List[string]
        for ($i = 0; $i -lt $filterNames.Count; $i++) {
            if ($i -gt 0) {
                [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                Start-Sleep -Milliseconds 200
            }
            $n = Get-TimelineCount $win
            $counts.Add("$($filterNames[$i])=$n")
            if ($n -eq 0) { $zero.Add($filterNames[$i]) }
        }
        [System.Windows.Forms.SendKeys]::SendWait('{HOME}')
        Start-Sleep -Milliseconds 250
        $afterCount = Get-TimelineCount $win
        $emptyOk = ($zero.Count -gt 0 -or $counts[0] -eq 'All=0') -and (-not $proc.HasExited) -and $afterCount -ge 0
        Add-Row 'Restore empty timeline filter' $theme $emptyOk $proc "counts=$($counts -join ','); zeroFilters=$($zero -join ','); backToAll=$afterCount"
    } catch {
        Add-Row 'Restore empty or cancel' $theme $false $proc $_.Exception.Message
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Restore empty and cancel audit to $outPath"
