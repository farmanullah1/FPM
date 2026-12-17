# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Undocked FloatingToolbarWindow right-click context menu actions
    (dock left, undock, opacity, always on top, reset position, hide) in Light and Dark.
    The dev settings file is backed up and restored at the end.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbar-menu-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ToolbarMenuWin32 {
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extraInfo);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-toolbar-menu.json'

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

function Read-Settings {
    return Get-Content $settingsPath -Raw | ConvertFrom-Json
}

function Open-Menu($Window) {
    [void][ToolbarMenuWin32]::SetForegroundWindow([IntPtr]$Window.Current.NativeWindowHandle)
    Start-Sleep -Milliseconds 150
    $rect = $Window.Current.BoundingRectangle
    $cx = [int]($rect.Left + [math]::Min(20, $rect.Width / 2))
    $cy = [int]($rect.Top + [math]::Min(20, $rect.Height / 2))
    [void][ToolbarMenuWin32]::SetCursorPos($cx, $cy)
    Start-Sleep -Milliseconds 150
    [ToolbarMenuWin32]::mouse_event(0x0008, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
    [ToolbarMenuWin32]::mouse_event(0x0010, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
}

function Find-MenuItem([int]$ProcessId, [string]$Name) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
    foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
        try {
            $itemCond = New-Object System.Windows.Automation.AndCondition(
                (New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
                (New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                    [System.Windows.Automation.ControlType]::MenuItem)))
            $mi = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $itemCond)
            if ($mi) { return $mi }
        } catch { }
    }
    return $null
}

function Invoke-MenuItem($Item) {
    $pat = $null
    if ($Item.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    $tp = $null
    if ($Item.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
        $tp.Toggle()
        return $true
    }
    return $false
}

function Run-Action([int]$ProcessId, [string]$Name) {
    for ($try = 0; $try -lt 3; $try++) {
        $win = Find-Window -ProcessId $ProcessId -Title 'FPM - Toolbar' -TimeoutSeconds 5
        if (-not $win) { Start-Sleep -Milliseconds 400; continue }
        try { [void]$win.SetFocus() } catch { }
        Start-Sleep -Milliseconds 200
        Open-Menu $win
        $item = Find-MenuItem $ProcessId $Name
        if ($item) {
            $ok = Invoke-MenuItem $item
            Start-Sleep -Milliseconds 700
            if ($ok) { return $true }
        }
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 400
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
$rows.Add('Theme,Action,Observed,Responsive,Result')

function Add-Row([string]$theme, [string]$action, [string]$observed, $proc, [bool]$ok) {
    $responsive = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $res = if ($ok) { 'PASS' } else { 'FAIL' }
    $line = "$theme,$action,$observed,$responsive,$res"
    $rows.Add($line); Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        if (Test-Path $backupPath) {
            $seed = Get-Content $backupPath -Raw
            $seed = [regex]::Replace($seed, '"ToolbarDock"\s*:\s*\d+', '"ToolbarDock": 0')
            Set-Content -Path $settingsPath -Value $seed -Encoding UTF8
        }

        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--toolbar-only', '--theme', $theme.ToLowerInvariant() -PassThru
        try {
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 30
            if (-not $win) { throw "FloatingToolbar window did not appear for $theme" }
            [void][ToolbarMenuWin32]::SetWindowPos([IntPtr]$win.Current.NativeWindowHandle, [IntPtr]::Zero, 120, 120, 0, 0, 0x0015)
            Start-Sleep -Milliseconds 500

            # 1. Dock left -> ToolbarDock becomes Left (1).
            $ran = Run-Action $proc.Id 'Dock left'
            $s = Read-Settings
            $ok = $ran -and ($s.ToolbarDock -eq 1)
            Add-Row $theme 'DockLeft' "ran=$ran;dock=$($s.ToolbarDock)" $proc $ok

            # 2. Undock -> ToolbarDock becomes None (0).
            $ran = Run-Action $proc.Id 'Undock'
            $s = Read-Settings
            $ok = $ran -and ($s.ToolbarDock -eq 0)
            Add-Row $theme 'Undock' "ran=$ran;dock=$($s.ToolbarDock)" $proc $ok

            # 3. Opacity 80% then 100%.
            $ran = Run-Action $proc.Id 'Opacity 80%'
            $s = Read-Settings
            $ok80 = $ran -and ([math]::Abs($s.ToolbarOpacity - 0.8) -lt 0.01)
            Add-Row $theme 'Opacity80' "ran=$ran;opacity=$($s.ToolbarOpacity)" $proc $ok80
            $ran = Run-Action $proc.Id 'Opacity 100%'
            $s = Read-Settings
            $ok100 = $ran -and ([math]::Abs($s.ToolbarOpacity - 1.0) -lt 0.01)
            Add-Row $theme 'Opacity100' "ran=$ran;opacity=$($s.ToolbarOpacity)" $proc $ok100

            # 4. Always on top toggles ToolbarTopmost, then toggle back.
            $before = (Read-Settings).ToolbarTopmost
            $ran = Run-Action $proc.Id 'Always on top'
            $after = (Read-Settings).ToolbarTopmost
            $ok = $ran -and ($after -ne $before)
            Add-Row $theme 'AlwaysOnTop' "ran=$ran;before=$before;after=$after" $proc $ok
            [void](Run-Action $proc.Id 'Always on top')

            # 5. Reset position -> ToolbarDock 0 and FloatingToolbarLeft/Top null.
            $ran = Run-Action $proc.Id 'Reset position'
            $s = Read-Settings
            $resetWin = Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 3
            $visible = ($null -ne $resetWin)
            $expanded = $visible -and ($resetWin.Current.BoundingRectangle.Width -gt 100)
            $ok = $ran -and ($s.ToolbarDock -eq 0) -and $visible -and $expanded
            Add-Row $theme 'ResetPosition' "ran=$ran;dock=$($s.ToolbarDock);left=$($s.FloatingToolbarLeft);top=$($s.FloatingToolbarTop);visible=$visible;expanded=$expanded" $proc $ok

            # 5b. Deep cleanup -> opens FPM - Deep cleanup window, then close it.
            $ran = Run-Action $proc.Id 'Deep cleanup'
            $cleanupWin = $null
            $deadline = (Get-Date).AddSeconds(15)
            $rootEl = [System.Windows.Automation.AutomationElement]::RootElement
            while ((Get-Date) -lt $deadline -and -not $cleanupWin) {
                $tCond = New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::NameProperty, 'FPM - Deep cleanup')
                $cleanupWin = $rootEl.FindFirst([System.Windows.Automation.TreeScope]::Children, $tCond)
                if (-not $cleanupWin) { Start-Sleep -Milliseconds 200 }
            }
            $cleanupShown = ($null -ne $cleanupWin)
            if ($cleanupWin) {
                $wp = $null
                if ($cleanupWin.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) {
                    $wp.Close()
                    Start-Sleep -Milliseconds 500
                }
            }
            $ok = $ran -and $cleanupShown
            Add-Row $theme 'DeepCleanup' "ran=$ran;cleanupShown=$cleanupShown" $proc $ok

            # 6. Hide toolbar -> ShowFloatingToolbar false and window hidden.
            $ran = Run-Action $proc.Id 'Hide toolbar'
            $s = Read-Settings
            Start-Sleep -Milliseconds 400
            $stillVisible = ($null -ne (Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 1))
            $ok = $ran -and (-not $s.ShowFloatingToolbar) -and (-not $stillVisible)
            Add-Row $theme 'HideToolbar' "ran=$ran;show=$($s.ShowFloatingToolbar);windowVisible=$stillVisible" $proc $ok
        } finally {
            Stop-DevApp $proc
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved toolbar menu audit to $outPath"
