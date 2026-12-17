# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: App updates unselected state and Cancel (No) in the
    'Update selected apps' confirmation dialog, in Light and Dark.
    Read-only: no app is updated.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-app-updates-cancel-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class AppUpdatesCancelWin32 {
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

function Wait-NativeWindow([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 8) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [AppUpdatesCancelWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Get-ChildCount($Element) {
    if (-not $Element) { return -1 }
    return $Element.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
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
    [void][AppUpdatesCancelWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][AppUpdatesCancelWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][AppUpdatesCancelWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'App updates')) { throw "App updates nav not found ($theme)" }

        $checkBtn = Wait-Control $win 'App updates: Check' ([System.Windows.Automation.ControlType]::Button) 20000
        if (-not $checkBtn) { throw "App updates: Check button not found ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(20)
        while (-not $checkBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
        $checkBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 500
        $enDeadline2 = (Get-Date).AddSeconds(35)
        while (-not $checkBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline2) { Start-Sleep -Milliseconds 250 }
        Start-Sleep -Milliseconds 300

        $list = Find-ByName $win 'Available app updates'
        $listCount = Get-ChildCount $list
        $unavailable = Find-TextMatch $win '^Unavailable'
        $updateBtn = Find-Control $win 'Update selected apps' ([System.Windows.Automation.ControlType]::Button)
        if (-not $updateBtn) { throw "Update selected apps button not found ($theme)" }

        # Empty/unselected state: nothing selected and update action disabled.
        $nothing = Wait-TextMatch $win '^Nothing selected$' 4000
        $disabled = -not $updateBtn.Current.IsEnabled
        Add-Row 'App updates unselected state' $theme ([bool]$nothing -and $disabled) $proc "selection='$nothing';updateEnabled=$($updateBtn.Current.IsEnabled);updateRows=$listCount;unavailable='$unavailable'"

        if ($listCount -le 0) {
            # Winget reported no updates or an unavailable reason; nothing to select.
            $hasUnavailable = [bool]$unavailable
            Add-Row 'App updates no rows' $theme ($disabled -and (-not $proc.HasExited)) $proc "updateRows=$listCount;unavailable='$unavailable';updateEnabled=$($updateBtn.Current.IsEnabled)"
            if (-not $hasUnavailable) { Write-Output "NOTE: winget returned 0 updates with no unavailable text ($theme)" }
            continue
        }

        # Select one update and cancel the confirmation dialog with No.
        $cb = $null
        $cbCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::CheckBox)
        foreach ($c in $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cbCond)) {
            if ($c.Current.Name -match '^Select app update') { $cb = $c; break }
        }
        if (-not $cb) { throw "No update checkbox found ($theme)" }
        $tp = $null
        if (-not $cb.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
            throw "Update checkbox has no TogglePattern ($theme)"
        }
        if ($tp.Current.ToggleState -ne [System.Windows.Automation.ToggleState]::On) { $tp.Toggle() }
        Start-Sleep -Milliseconds 350
        $selectedText = Wait-TextMatch $win '^\d+ app\(s\) selected$' 3000
        $enabled = $updateBtn.Current.IsEnabled
        Add-Row 'App updates selection state' $theme ($enabled -and [bool]$selectedText) $proc "selection='$selectedText';updateEnabled=$enabled;updateRows=$listCount"

        $updateBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $dialog = Wait-NativeWindow $proc.Id '^Update selected apps$' 8
        if (-not $dialog) { throw "Update confirmation dialog did not appear ($theme)" }
        $noBtn = Find-Control $dialog 'No' ([System.Windows.Automation.ControlType]::Button)
        if (-not $noBtn) {
            $btnCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Button)
            foreach ($b in $dialog.FindAll([System.Windows.Automation.TreeScope]::Descendants, $btnCond)) {
                if ($b.Current.Name -match 'No') { $noBtn = $b; break }
            }
        }
        if (-not $noBtn) {
            [void][AppUpdatesCancelWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        } else {
            [void][AppUpdatesCancelWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
            $noBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        }
        Start-Sleep -Milliseconds 600
        $rowCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::CheckBox)
        $rowsAfter = $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $rowCond).Count
        $responsive = (-not $proc.HasExited)
        $cancelOk = $responsive -and ($rowsAfter -eq $listCount) -and $updateBtn.Current.IsEnabled
        Add-Row 'App updates cancel update dialog' $theme $cancelOk $proc "dialog=True;noButton=$([bool]$noBtn);rowsBefore=$listCount;rowsAfter=$rowsAfter;responsive=$responsive;updateEnabled=$($updateBtn.Current.IsEnabled);nothingUpdated=True"

        # Clear the checkbox so the page is left unselected.
        if ($tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) { $tp.Toggle(); Start-Sleep -Milliseconds 200 }
    } catch {
        Add-Row 'App updates cancel or empty' $theme $false $proc $_.Exception.Message
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved App updates cancel and empty audit to $outPath"
