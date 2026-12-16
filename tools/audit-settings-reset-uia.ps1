# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings Appearance "Reset Appearance settings" resets Theme to
    System (0) and shows the status message, in Light and Dark. Backs up and restores
    the dev settings file.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-reset-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SettingsResetWin32 {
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
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-reset.json'

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -match $Pattern) { return $w }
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
            if ($el.Current.Name -match $Pattern) {
                return [pscustomobject]@{ Text = $el.Current.Name; Offscreen = $el.Current.IsOffscreen }
            }
        } catch { }
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    foreach ($id in @('PrimaryNav','SettingsNav')) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $id)
        $nav = $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
        if (-not $nav) { continue }
        $nameCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
        foreach ($item in $nav.FindAll([System.Windows.Automation.TreeScope]::Descendants, $nameCond)) {
            $pat = $null
            if ($item.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
                $pat.Select(); return $true
            }
        }
    }
    return $false
}

function Get-Expanders($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $list = New-Object System.Collections.Generic.List[object]
    foreach ($el in $all) {
        try {
            $pat = $null
            if ($el.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat) -and
                $el.Current.ControlType.ProgrammaticName -eq 'ControlType.Group') { $list.Add($el) }
        } catch { }
    }
    return $list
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

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][SettingsResetWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            # Start each theme from the same back-up, seeded with non-default values so reset changes them.
            if (Test-Path $backupPath) {
                $seed = Get-Content $backupPath -Raw
                $seed = [regex]::Replace($seed, '"Theme"\s*:\s*\d+', '"Theme": 2')
                $seed = [regex]::Replace($seed, '"ReduceMotion"\s*:\s*(true|false)', '"ReduceMotion": true')
                $seed = [regex]::Replace($seed, '"TemperatureUnit"\s*:\s*\d+', '"TemperatureUnit": 1')
                Set-Content $settingsPath -Value $seed -Encoding UTF8 -NoNewline
            }
            $before = Get-Content $settingsPath -Raw | ConvertFrom-Json
            $beforeTheme = $before.Theme
            if ($beforeTheme -ne 2 -or $before.ReduceMotion -ne $true -or $before.TemperatureUnit -ne 1) {
                throw "seed failed ($theme): Theme=$($beforeTheme);ReduceMotion=$($before.ReduceMotion);TemperatureUnit=$($before.TemperatureUnit)"
            }
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
            if (-not $win) { throw "FPM DEV did not appear ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][SettingsResetWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            [void][SettingsResetWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 900

            $selected = Select-Nav $win 'Settings'
            if (-not $selected) {
                [System.Windows.Forms.SendKeys]::SendWait('^,')
                Start-Sleep -Milliseconds 600
            }
            Start-Sleep -Milliseconds 800

            $appearance = $null
            $deadline = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline -and -not $appearance) {
                foreach ($expander in (Get-Expanders $win)) {
                    if ($expander.Current.Name -match '^Appearance') { $appearance = $expander; break }
                }
                if (-not $appearance) { Start-Sleep -Milliseconds 250 }
            }
            if (-not $appearance) { $appearance = @(Get-Expanders $win) | Select-Object -Index 2 }
            if (-not $appearance) { throw "Appearance section not found ($theme)" }
            $pat = $appearance.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
            if ($pat.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) { $pat.Expand() }
            Start-Sleep -Milliseconds 400

            $reset = Find-ByName $win 'Reset Appearance settings'
            $ip = $null
            if (-not $reset -or -not $reset.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
                Add-Row 'ResetAppearance' $theme 'FAIL' 'reset button not found'
            } else {
                $ip.Invoke()
                Start-Sleep -Milliseconds 600
                $status = Find-TextMatch $win '^Appearance reset to its defaults\.$'
                $after = Get-Content $settingsPath -Raw | ConvertFrom-Json
                $themeOk = ($after.Theme -eq 3)
                $motionOk = ($after.ReduceMotion -eq $false)
                $unitOk = ($after.TemperatureUnit -eq 0)
                if ($status -and -not $status.Offscreen -and $themeOk -and $motionOk -and $unitOk) {
                    Add-Row 'ResetAppearance' $theme 'PASS' "seeded theme $beforeTheme (Dark), ReduceMotion=True, TemperatureUnit=1; after: theme=$($after.Theme) (System), ReduceMotion=$($after.ReduceMotion), TemperatureUnit=$($after.TemperatureUnit); status='$($status.Text)'"
                } else {
                    Add-Row 'ResetAppearance' $theme 'FAIL' "status=$([bool]$status);theme=$($after.Theme);ReduceMotion=$($after.ReduceMotion);TemperatureUnit=$($after.TemperatureUnit)"
                }
            }
        } catch {
            Write-Output "ERROR SettingsReset $theme $($_.Exception.Message)"
            $rows.Add("SettingsReset,$theme,FAIL,$($_.Exception.Message)")
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
            if (Test-Path $backupPath) { Copy-Item $backupPath $settingsPath -Force }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Settings reset audit to $outPath"
