# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Toolbox Capture & Act shortcut recorder error paths in
    Light and Dark. Seeds GlobalHotkeyEnabled=false so the reserved
    Ctrl+Alt+Shift+H chord reaches the focused recorder instead of the global
    hotkey; sends it plus a key without a modifier and checks the validation
    message. The recorded shortcut and settings file must stay unchanged.
    Backs up and restores the dev settings file.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-shortcut-errors-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ToolboxShortcutWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] private static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    public static void SendCtrlAltShiftH() {
        keybd_event(0x11, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x10, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x12, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x48, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(0x48, 0, 2, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x12, 0, 2, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x10, 0, 2, UIntPtr.Zero);
        System.Threading.Thread.Sleep(50);
        keybd_event(0x11, 0, 2, UIntPtr.Zero);
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-toolbox-shortcut.json'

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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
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
        Start-Sleep -Milliseconds 150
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
        $found = Find-TextMatch $Window $Pattern
        if ($found) { return $found }
        Start-Sleep -Milliseconds 150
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

function Get-ShortcutSetting {
    try {
        $raw = Get-Content $settingsPath -Raw -ErrorAction Stop
        $m = [regex]::Match($raw, '"CircleToActShortcut"\s*:\s*"([^"]*)"')
        if ($m.Success) { return $m.Groups[1].Value.Replace('\u002B', '+') }
    } catch { }
    return ''
}

function Activate-App([int]$ProcessId) {
    try {
        $shell = New-Object -ComObject WScript.Shell
        [void]$shell.AppActivate($ProcessId)
    } catch { }
    Start-Sleep -Milliseconds 350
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
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$($note -replace ',', ';')"
    $rows.Add($line); Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (-not (Test-Path $backupPath)) { throw "Dev settings backup missing ($theme)" }
            $raw = Get-Content $backupPath -Raw
            $seeded = [regex]::Replace($raw, '"GlobalHotkeyEnabled"\s*:\s*true', '"GlobalHotkeyEnabled": false')
            if ($seeded -notmatch '"GlobalHotkeyEnabled"\s*:\s*false') { throw "Could not seed GlobalHotkeyEnabled=false ($theme)" }
            Set-Content -Path $settingsPath -Value $seeded -Encoding UTF8
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][ToolboxShortcutWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][ToolboxShortcutWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            $nav = $false
            for ($i = 0; $i -lt 12 -and -not $nav; $i++) {
                $nav = Select-Nav $win 'Toolbox'
                if (-not $nav) {
                    if ($i -eq 3) {
                        [void](Select-Nav $win 'Agents')
                        Start-Sleep -Milliseconds 200
                        [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                    }
                    Start-Sleep -Milliseconds 400
                }
            }
            if (-not $nav) { throw "Toolbox nav not found ($theme)" }
            Start-Sleep -Milliseconds 600

            $expander = Find-ByName $win 'Tools settings'
            if (-not $expander) { throw "Tools settings expander not found ($theme)" }
            $ep = $null
            if ($expander.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$ep)) {
                $ep.Expand()
            }
            Start-Sleep -Milliseconds 500

            $box = Wait-Control $win 'Capture & Act shortcut' ([System.Windows.Automation.ControlType]::Edit) 5000
            if (-not $box) { throw "Capture & Act shortcut box not found ($theme)" }
            $initialText = $null
            $vp = $null
            if ($box.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
                $initialText = $vp.Current.Value
            }
            $initialStatus = Wait-TextMatch $win '^Default shortcut\. It is recorded here; Windows registration is part of the later global-hotkey card\.$' 3000
            Add-Row 'ShortcutInitial' $theme (($initialText -eq 'Ctrl+Alt+Shift+Y') -and [bool]$initialStatus) $proc "text='$initialText';status='$initialStatus';setting='$(Get-ShortcutSetting)'"

            # Focus the recorder box and send the reserved Ctrl+Alt+Shift+H chord (global hotkey off while seeded).
            Activate-App $proc.Id
            [void][ToolboxShortcutWin32]::SetForegroundWindow($hwnd)
            $box.SetFocus()
            Start-Sleep -Milliseconds 250
            [void][ToolboxShortcutWin32]::SendCtrlAltShiftH()
            $reserved = Wait-TextMatch $win '^Ctrl\+Alt\+Shift\+H is reserved by Windows or FPM\. Choose another shortcut\.$' 4000
            $afterReserved = if ($vp) { $vp.Current.Value } else { '' }
            $reservedSetting = Get-ShortcutSetting
            Add-Row 'ShortcutReservedChord' $theme ([bool]$reserved -and ($afterReserved -eq 'Ctrl+Alt+Shift+Y') -and ($reservedSetting -eq 'Ctrl+Alt+Shift+Y')) $proc "status='$reserved';box='$afterReserved';setting='$reservedSetting'"

            # Send a plain key without any modifier.
            Activate-App $proc.Id
            $box.SetFocus()
            Start-Sleep -Milliseconds 250
            [System.Windows.Forms.SendKeys]::SendWait('b')
            $noModifier = Wait-TextMatch $win '^The shortcut needs a modifier \(Ctrl, Alt, Shift or Win\) and a key\.$' 4000
            $afterNoModifier = if ($vp) { $vp.Current.Value } else { '' }
            $noModifierSetting = Get-ShortcutSetting
            Add-Row 'ShortcutNoModifier' $theme ([bool]$noModifier -and ($afterNoModifier -eq 'Ctrl+Alt+Shift+Y') -and ($noModifierSetting -eq 'Ctrl+Alt+Shift+Y')) $proc "status='$noModifier';box='$afterNoModifier';setting='$noModifierSetting'"
        } catch {
            Add-Row 'ToolboxShortcut' $theme $false $proc ($_.Exception.Message)
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox shortcut error audit to $outPath"
