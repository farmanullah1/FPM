# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Undocked FloatingToolbarWindow (CompactShell) individual widget
    actions and right-click context menu in Light and Dark (--toolbar-only, ToolbarDock=0).
    Focus timer is started then paused; Open opens the main window; no dock/opacity
    menu action is invoked.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbar-widgets-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ToolbarWidgetWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-toolbar-widgets.json'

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

function Find-WindowByTitle([string]$Title, [int]$TimeoutSeconds = 20) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Window)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-TextLike($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($t in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { if ($t.Current.Name -match $Pattern) { return $t } } catch { }
    }
    return $null
}

function Find-Button($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ButtonLike($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($b in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { if ($b.Current.Name -match $Pattern) { return $b } } catch { }
    }
    return $null
}

function Invoke-Button($Button) {
    $pat = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    return $false
}

function Get-MenuItems([int]$ProcessId) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $names = New-Object System.Collections.Generic.List[string]
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
    foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
        try {
            $itemCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::MenuItem)
            foreach ($mi in $w.FindAll([System.Windows.Automation.TreeScope]::Descendants, $itemCond)) {
                if (-not [string]::IsNullOrWhiteSpace($mi.Current.Name)) { $names.Add($mi.Current.Name) }
            }
        } catch { }
    }
    return $names
}

function Stop-DevApp($proc) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Step,Detail,Responsive,Result')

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
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][ToolbarWidgetWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 120, 120, 0, 0, 0x0015)
            [void][ToolbarWidgetWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 600

            $quickBtn = Find-Button $win 'Quick tools'
            if (-not $quickBtn) { throw "Quick tools button missing ($theme)" }
            if (-not (Invoke-Button $quickBtn)) { throw "Failed to invoke Quick tools ($theme)" }
            Start-Sleep -Milliseconds 500

            # 1. Focus timer widget: start then pause.
            $focusBtn = Find-ButtonLike $win '^Focus$'
            if (-not $focusBtn) { $focusBtn = Find-Button $win 'Start or pause the focus timer' }
            if (-not $focusBtn) { $focusBtn = Find-ButtonLike $win 'Focus' }
            $focusOk = $false
            $focusDetail = 'button-missing'
            if (-not $focusBtn) {
                $bCond = New-Object System.Windows.Automation.PropertyCondition(
                    [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                    [System.Windows.Automation.ControlType]::Button)
                $bNames = @()
                foreach ($b in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $bCond)) { $bNames += $b.Current.Name }
                $focusDetail = "button-missing:buttons=$($bNames -join '|')"
            }
            if ($focusBtn) {
                if (Invoke-Button $focusBtn) {
                    Start-Sleep -Milliseconds 500
                    $running = Find-TextLike $win '^Focus \d{2}:\d{2}$'
                    if ($running) {
                        $runningName = $running.Current.Name
                        [void](Invoke-Button $focusBtn)
                        Start-Sleep -Milliseconds 400
                        $focusOk = $true
                        $focusDetail = "started='$runningName';paused=clicked"
                    } else {
                        $bCond2 = New-Object System.Windows.Automation.PropertyCondition(
                            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                            [System.Windows.Automation.ControlType]::Button)
                        $after = @()
                        foreach ($b in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $bCond2)) { $after += $b.Current.Name }
                        $focusDetail = "no-timer-label-after-start:clicked='$($focusBtn.Current.Name)';buttons=$($after -join '|')"
                    }
                }
            }
            $resp1 = (-not $proc.HasExited)
            $res1 = if ($focusOk -and $resp1) { 'PASS' } else { 'FAIL' }
            $row1 = "$theme,WidgetFocusTimer,$focusDetail,$resp1,$res1"
            $rows.Add($row1); Write-Output $row1

            # 2. Right-click context menu: open, list items, Esc close.
            [void][ToolbarWidgetWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 200
            $rect = $win.Current.BoundingRectangle
            $cx = [int]($rect.Left + [math]::Min(20, $rect.Width / 2))
            $cy = [int]($rect.Top + [math]::Min(20, $rect.Height / 2))
            [void][ToolbarWidgetWin32]::SetCursorPos($cx, $cy)
            Start-Sleep -Milliseconds 150
            [ToolbarWidgetWin32]::mouse_event(0x0008, 0, 0, 0, [UIntPtr]::Zero)
            Start-Sleep -Milliseconds 80
            [ToolbarWidgetWin32]::mouse_event(0x0010, 0, 0, 0, [UIntPtr]::Zero)
            Start-Sleep -Milliseconds 600
            $items = @(Get-MenuItems $proc.Id)
            $menuOk = ($items.Count -ge 8)
            $menuDetail = "items=$($items.Count):$($items -join '|')"
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
            Start-Sleep -Milliseconds 400
            $afterEsc = @(Get-MenuItems $proc.Id)
            $closed = ($afterEsc.Count -eq 0)
            $resp3 = (-not $proc.HasExited)
            $res3 = if ($menuOk -and $closed -and $resp3) { 'PASS' } else { 'FAIL' }
            $row3 = "$theme,ContextMenu,$menuDetail;closedAfterEsc=$closed,$resp3,$res3"
            $rows.Add($row3); Write-Output $row3

            # 3. Open widget: opens the main FPM window (last, because it covers the toolbar).
            [void][ToolbarWidgetWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 200
            $openBtn = Find-Button $win 'Open FPM Window'
            if (-not $openBtn) {
                $quickAgain = Find-Button $win 'Quick tools'
                if ($quickAgain) { [void](Invoke-Button $quickAgain); Start-Sleep -Milliseconds 500 }
                $openBtn = Find-Button $win 'Open FPM Window'
            }
            $openFound = ($null -ne $openBtn)
            $openOk = $false
            if ($openBtn) {
                [void](Invoke-Button $openBtn)
                $main = Find-WindowByTitle 'FPM DEV' -TimeoutSeconds 20
                $openOk = ($null -ne $main)
            }
            Start-Sleep -Milliseconds 500
            $resp2 = $openOk
            $res2 = if ($openOk) { 'PASS' } else { 'FAIL' }
            $row2 = "$theme,WidgetOpenFpm,buttonFound=$openFound;mainWindowShown=$openOk;handedOff=$openOk,$resp2,$res2"
            $rows.Add($row2); Write-Output $row2
            if ($openOk) {
                try { & $exe --dev --exit | Out-Null } catch { }
                Start-Sleep -Milliseconds 700
            }
        } finally {
            Stop-DevApp $proc
        }

        # 4. Edit toolbar widget from full UI (ShowFloatingToolbar=true, ToolbarDock=0).
        if (Test-Path $backupPath) {
            $seed2 = Get-Content $backupPath -Raw
            $seed2 = [regex]::Replace($seed2, '"ToolbarDock"\s*:\s*\d+', '"ToolbarDock": 0')
            $seed2 = [regex]::Replace($seed2, '"ShowFloatingToolbar"\s*:\s*(true|false)', '"ShowFloatingToolbar": true')
            Set-Content -Path $settingsPath -Value $seed2 -Encoding UTF8
        }
        $proc2 = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        try {
            $main2 = Find-Window -ProcessId $proc2.Id -Title 'FPM DEV' -TimeoutSeconds 30
            $tb2 = Find-Window -ProcessId $proc2.Id -Title 'FPM - Toolbar' -TimeoutSeconds 20
            $editOk = $false
            $editDetail = 'window-missing'
            if ($main2 -and $tb2) {
                $q2 = Find-Button $tb2 'Quick tools'
                if ($q2) { [void](Invoke-Button $q2); Start-Sleep -Milliseconds 500 }
                $editBtn = Find-ButtonLike $tb2 'Edit|Toolbar|Customize'
                if ($editBtn) {
                    $btnName = $editBtn.Current.Name
                    if (Invoke-Button $editBtn) {
                        Start-Sleep -Milliseconds 800
                        $unavailList = $main2.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
                            (New-Object System.Windows.Automation.PropertyCondition(
                                [System.Windows.Automation.AutomationElement]::NameProperty, 'Unavailable metrics')))
                        $editOk = ($null -ne $unavailList)
                        $editDetail = "button='$btnName';editorOpened=$editOk"
                    } else {
                        $editDetail = "invoke-failed:button='$btnName'"
                    }
                } else {
                    $bCond3 = New-Object System.Windows.Automation.PropertyCondition(
                        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                        [System.Windows.Automation.ControlType]::Button)
                    $names3 = @()
                    foreach ($b in $tb2.FindAll([System.Windows.Automation.TreeScope]::Descendants, $bCond3)) { $names3 += $b.Current.Name }
                    $editDetail = "button-missing:buttons=$($names3 -join '|')"
                }
            }
            $resp4 = (-not $proc2.HasExited)
            $res4 = if ($editOk -and $resp4) { 'PASS' } else { 'FAIL' }
            $row4 = "$theme,WidgetEditToolbar,$editDetail,$resp4,$res4"
            $rows.Add($row4); Write-Output $row4
        } finally {
            Stop-DevApp $proc2
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved toolbar widgets audit to $outPath"
