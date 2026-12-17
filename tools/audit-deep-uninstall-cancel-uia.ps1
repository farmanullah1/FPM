# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Deep uninstall Refresh and Cancel (No) in the
    'Uninstall application' confirmation dialog, in Light and Dark.
    Read-only: no application is uninstalled.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-deep-uninstall-cancel-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class DeepUninstallCancelWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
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
        foreach ($handle in [DeepUninstallCancelWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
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
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][DeepUninstallCancelWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][DeepUninstallCancelWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'Deep uninstall')) { throw "Deep uninstall nav not found ($theme)" }

        $refreshBtn = Find-Control $win 'Deep uninstall: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if (-not $refreshBtn) { throw "Deep uninstall: Refresh button not found ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(10)
        while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
        $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 600
        $enDeadline2 = (Get-Date).AddSeconds(15)
        while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline2) { Start-Sleep -Milliseconds 200 }

        $appsList = Find-ByName $win 'Installed apps list'
        if (-not $appsList) { throw "Installed apps list not found ($theme)" }
        $before = Get-ChildCount $appsList
        if ($before -le 0) { throw "No installed apps listed ($theme)" }

        # Find the first 'Uninstall app' button inside the installed apps list.
        $uninstallBtn = $null
        $btnCond = New-Object System.Windows.Automation.AndCondition(
            (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, 'Uninstall app')),
            (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
        $uninstallBtn = $appsList.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $btnCond)
        if (-not $uninstallBtn) { throw "Uninstall app button not found in installed apps ($theme)" }
        $uninstallBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

        $dialog = Wait-NativeWindow $proc.Id '^Uninstall application$' 8
        if (-not $dialog) { throw "Uninstall confirmation dialog did not appear ($theme)" }
        $noBtn = Find-Control $dialog 'No' ([System.Windows.Automation.ControlType]::Button)
        if (-not $noBtn) {
            $dBtnCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Button)
            foreach ($b in $dialog.FindAll([System.Windows.Automation.TreeScope]::Descendants, $dBtnCond)) {
                if ($b.Current.Name -match 'No') { $noBtn = $b; break }
            }
        }
        if (-not $noBtn) {
            [void][DeepUninstallCancelWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        } else {
            [void][DeepUninstallCancelWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
            $noBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        }
        Start-Sleep -Milliseconds 700
        $after = Get-ChildCount $appsList
        $responsive = (-not $proc.HasExited) -and $refreshBtn.Current.IsEnabled
        $ok = $responsive -and ($after -eq $before)
        Add-Row 'Deep uninstall cancel uninstall dialog' $theme $ok $proc "dialog=True;noButton=$([bool]$noBtn);appsBefore=$before;appsAfter=$after;responsive=$responsive;nothingUninstalled=True"
    } catch {
        Add-Row 'Deep uninstall cancel uninstall dialog' $theme $false $proc ($_.Exception.Message -replace ',', ';')
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Deep uninstall cancel audit to $outPath"
