# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings "Reset this section" for all eight sections that have a
    reset button, from one seeded non-default profile, in Light and Dark. Verifies the
    status message and saved settings. Backs up and restores the dev settings file.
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

function Set-Expanded($Expander, [bool]$Expand) {
    try {
        $pat = $Expander.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($Expand) { $pat.Expand() } else { $pat.Collapse() }
    } catch { }
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

# Seeded non-default values so every reset changes at least one saved field.
function Set-Seed([string]$Text, [string]$Key, [string]$Value) {
    $pattern = '"' + [regex]::Escape($Key) + '"\s*:\s*(?:true|false|-?\d+)'
    $replacement = '"' + $Key + '": ' + $Value
    $out = [regex]::Replace($Text, $pattern, $replacement)
    if ($out -notmatch ('"' + [regex]::Escape($Key) + '"\s*:\s*' + [regex]::Escape($Value))) {
        throw "seed failed for $Key=$Value"
    }
    return $out
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')

function Add-Row([string]$action, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$action,$theme,$result,$note"
    $rows.Add($line)
    Write-Output $line
}

# Order: Privacy before Performance because Performance also turns UsageTracking on.
$scenarios = @(
    @{ Name = 'General'; Expander = '^General'; Button = 'Reset General settings'; Status = 'General reset to its defaults.'
       Check = { param($d) if ($d.RememberLastPage -eq $true -and $d.RestoreToolbarAtSignIn -eq $true -and $d.ShowSplash -eq $true -and $d.CloseToTray -eq $true) { 'RememberLastPage=True; RestoreToolbarAtSignIn=True; ShowSplash=True; CloseToTray=True' } else { $null } } },
    @{ Name = 'Privacy'; Expander = '^Privacy'; Button = 'Reset Privacy and data settings'; Status = 'Privacy & data reset to its defaults.'
       Check = { param($d) if ($d.UsageTrackingEnabled -eq $true) { 'UsageTrackingEnabled=True' } else { $null } } },
    @{ Name = 'Performance'; Expander = '^Performance'; Button = 'Reset Performance settings'; Status = 'Performance reset to its defaults.'
       Check = { param($d) if ($d.SmartBoostEnabled -eq $true -and $d.SmartBoostThresholdPercent -eq 75 -and $d.UsageTrackingEnabled -eq $true) { 'SmartBoostEnabled=True; SmartBoostThresholdPercent=75; UsageTrackingEnabled=True' } else { $null } } },
    @{ Name = 'Features'; Expander = '^Features'; Button = 'Reset Features settings'; Status = 'Features reset to its defaults.'
       Check = { param($d) if ($d.WindowsDebloatExplainerSeen -eq $false -and $d.AndroidDebloatExplainerSeen -eq $false -and $d.WindowsDebloatEnabled -eq $false -and $d.AndroidDebloatEnabled -eq $false) { 'WindowsDebloatExplainerSeen=False; AndroidDebloatExplainerSeen=False; debloat off' } else { $null } } },
    @{ Name = 'Cleanup'; Expander = '^Cleanup'; Button = 'Reset Cleanup settings'; Status = 'Cleanup reset to its defaults.'
       Check = { param($d) if ($d.CleanupQuarantineByDefault -eq $true -and $d.CleanupCreateRestorePoint -eq $true -and $d.QuarantineRetentionDays -eq 7 -and $d.QuarantineMaxBytes -eq 2147483648) { 'CleanupQuarantineByDefault=True; CleanupCreateRestorePoint=True; QuarantineRetentionDays=7; QuarantineMaxBytes=2147483648' } else { $null } } },
    @{ Name = 'Notifications'; Expander = '^Notifications'; Button = 'Reset Notifications settings'; Status = 'Notifications reset to its defaults.'
       Check = { param($d) if ($d.QuietMode.IsEnabled -eq $false -and $d.QuietMode.QuietDuringFullscreen -eq $true -and $d.QuietMode.StartHour -eq 22 -and $d.QuietMode.EndHour -eq 7 -and $d.Notifications.BoostEnabled -eq $true -and $d.Notifications.HealthCheckEnabled -eq $true -and $d.Notifications.CleanupEnabled -eq $true -and $d.Notifications.ResourceAlertsEnabled -eq $true) { 'QuietMode off; QuietDuringFullscreen=True; 22:00-07:00; all 4 notification types True' } else { $null } } },
    @{ Name = 'DesktopToolbar'; Expander = '^Desktop toolbar'; Button = 'Reset Desktop toolbar settings'; Status = 'Desktop toolbar reset to its defaults.'
       Check = { param($d) if ($d.ShowFloatingToolbar -eq $false -and $d.ToolbarFollowDesktops -eq $true -and $d.MainWindowFollowDesktops -eq $false -and $d.GlobalHotkeyEnabled -eq $true) { 'ShowFloatingToolbar=False; ToolbarFollowDesktops=True; MainWindowFollowDesktops=False; GlobalHotkeyEnabled=True' } else { $null } } },
    @{ Name = 'Appearance'; Expander = '^Appearance'; Button = 'Reset Appearance settings'; Status = 'Appearance reset to its defaults.'
       Check = { param($d) if ($d.Theme -eq 3 -and $d.ReduceMotion -eq $false -and $d.TemperatureUnit -eq 0) { 'Theme=3 (System); ReduceMotion=False; TemperatureUnit=0 (Celsius)' } else { $null } } }
)

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][SettingsResetWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            if (Test-Path $backupPath) {
                $seed = Get-Content $backupPath -Raw
                $seed = Set-Seed $seed 'Theme' '2'
                $seed = Set-Seed $seed 'ReduceMotion' 'true'
                $seed = Set-Seed $seed 'TemperatureUnit' '1'
                $seed = Set-Seed $seed 'RememberLastPage' 'false'
                $seed = Set-Seed $seed 'RestoreToolbarAtSignIn' 'false'
                $seed = Set-Seed $seed 'ShowSplash' 'false'
                $seed = Set-Seed $seed 'CloseToTray' 'false'
                $seed = Set-Seed $seed 'SmartBoostEnabled' 'false'
                $seed = Set-Seed $seed 'SmartBoostThresholdPercent' '90'
                $seed = Set-Seed $seed 'UsageTrackingEnabled' 'false'
                $seed = Set-Seed $seed 'ShowFloatingToolbar' 'true'
                $seed = Set-Seed $seed 'ToolbarFollowDesktops' 'false'
                $seed = Set-Seed $seed 'MainWindowFollowDesktops' 'true'
                $seed = Set-Seed $seed 'GlobalHotkeyEnabled' 'false'
                $seed = Set-Seed $seed 'CleanupQuarantineByDefault' 'false'
                $seed = Set-Seed $seed 'CleanupCreateRestorePoint' 'false'
                $seed = Set-Seed $seed 'QuarantineRetentionDays' '30'
                $seed = Set-Seed $seed 'QuarantineMaxBytes' '1073741824'
                $seed = Set-Seed $seed 'WindowsDebloatExplainerSeen' 'true'
                $seed = Set-Seed $seed 'AndroidDebloatExplainerSeen' 'true'
                $seed = [regex]::Replace($seed, '("IsEnabled"\s*:\s*)false', '${1}true')
                $seed = Set-Seed $seed 'QuietDuringFullscreen' 'false'
                $seed = Set-Seed $seed 'StartHour' '20'
                $seed = Set-Seed $seed 'StartMinute' '30'
                $seed = Set-Seed $seed 'EndHour' '8'
                $seed = Set-Seed $seed 'EndMinute' '15'
                $seed = Set-Seed $seed 'BoostEnabled' 'false'
                $seed = Set-Seed $seed 'HealthCheckEnabled' 'false'
                $seed = Set-Seed $seed 'CleanupEnabled' 'false'
                $seed = Set-Seed $seed 'ResourceAlertsEnabled' 'false'
                Set-Content $settingsPath -Value $seed -Encoding UTF8 -NoNewline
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

            foreach ($s in $scenarios) {
                try {
                    $expander = $null
                    $deadline = (Get-Date).AddSeconds(5)
                    while ((Get-Date) -lt $deadline -and -not $expander) {
                        foreach ($e in (Get-Expanders $win)) {
                            if ($e.Current.Name -match $s.Expander) { $expander = $e; break }
                        }
                        if (-not $expander) { Start-Sleep -Milliseconds 200 }
                    }
                    if (-not $expander) { throw "section not found: $($s.Name) ($theme)" }
                    Set-Expanded $expander $true
                    Start-Sleep -Milliseconds 350
                    $reset = Find-ByName $win $s.Button
                    $ip = $null
                    if (-not $reset -or -not $reset.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
                        Add-Row "Reset$($s.Name)" $theme 'FAIL' "button not found: $($s.Button)"
                        continue
                    }
                    $ip.Invoke()
                    Start-Sleep -Milliseconds 550
                    $status = Find-TextMatch $win ('^' + [regex]::Escape($s.Status) + '$')
                    $after = Get-Content $settingsPath -Raw | ConvertFrom-Json
                    $checkNote = & $s.Check $after
                    if ($status -and -not $status.Offscreen -and $checkNote) {
                        Add-Row "Reset$($s.Name)" $theme 'PASS' "$($status.Text); $checkNote"
                    } else {
                        Add-Row "Reset$($s.Name)" $theme 'FAIL' "status=$([bool]$status); saved settings did not match expected defaults"
                    }
                    Set-Expanded $expander $false
                    Start-Sleep -Milliseconds 150
                } catch {
                    Add-Row "Reset$($s.Name)" $theme 'FAIL' $_.Exception.Message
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
