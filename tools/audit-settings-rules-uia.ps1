# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings → Rules with a seeded override. Checks the "1 changed" summary,
    clicks "Reset to shipped values" and verifies the override file is removed and the summary
    returns to shipped, then clicks "Test now" and waits for a measured result. Backs up and
    restores the dev overrides file.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-rules-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SettingsRulesWin32 {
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
$overridesPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\rules\overrides.json'
$backupPath = Join-Path $repoRoot 'artifacts/overrides-dev-backup.json'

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

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t -and -not $t.Offscreen) { return $t.Text }
        Start-Sleep -Milliseconds 200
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

if (Test-Path $overridesPath) { Copy-Item $overridesPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][SettingsRulesWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            $dir = Split-Path -Parent $overridesPath
            New-Item -ItemType Directory -Force $dir | Out-Null
            Set-Content -Path $overridesPath -Encoding UTF8 -Value '{ "schemaVersion": 1, "rules": [ { "id": "memory.high-sustained", "enabled": false } ] }'

            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
            if (-not $win) { throw "FPM DEV did not appear ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][SettingsRulesWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            [void][SettingsRulesWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 900

            if (-not (Select-Nav $win 'Settings')) {
                [System.Windows.Forms.SendKeys]::SendWait('^,')
                Start-Sleep -Milliseconds 600
            }
            Start-Sleep -Milliseconds 800

            $rulesExp = $null
            $deadline = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline -and -not $rulesExp) {
                foreach ($e in (Get-Expanders $win)) {
                    if ($e.Current.Name -match '^Rules') { $rulesExp = $e; break }
                }
                if (-not $rulesExp) { Start-Sleep -Milliseconds 200 }
            }
            if (-not $rulesExp) { throw "Rules section not found ($theme)" }
            $pat = $rulesExp.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
            if ($pat.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) { $pat.Expand() }
            Start-Sleep -Milliseconds 400

            # 1. Seeded override changes one rule.
            $seeded = Wait-Text $win '^5 rules, 1 changed\.$' 4000
            if ($seeded) {
                Add-Row 'SeededOverride' $theme 'PASS' $seeded
            } else {
                Add-Row 'SeededOverride' $theme 'FAIL' 'summary did not show 5 rules, 1 changed.'
            }

            # 2. Reset to shipped values removes the overrides file and resets the summary.
            $reset = Find-ByName $win 'Reset to shipped values'
            $ri = $null
            if (-not $reset -or -not $reset.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ri)) {
                Add-Row 'ResetRules' $theme 'FAIL' 'Reset to shipped values button not found'
            } else {
                $ri.Invoke()
                $status = Wait-Text $win '^Overrides removed; the shipped rules are back\.$' 4000
                $summary = Wait-Text $win '^5 rules, all at their shipped values\.$' 3000
                $fileGone = -not (Test-Path $overridesPath)
                if ($status -and $summary -and $fileGone) {
                    Add-Row 'ResetRules' $theme 'PASS' "$status; $summary; overrides.json removed"
                } else {
                    Add-Row 'ResetRules' $theme 'FAIL' "status='$status';summary='$summary';fileGone=$fileGone"
                }
            }

            # 3. Test now runs a read-only measurement pass.
            $test = Find-ByName $win 'Test now'
            $ti = $null
            if (-not $test -or -not $test.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ti)) {
                Add-Row 'TestNow' $theme 'FAIL' 'Test now button not found'
            } else {
                $ti.Invoke()
                $testStatus = Wait-Text $win '^(Every fact was measured\.|Not measured: .+)$' 12000
                if ($testStatus) {
                    Add-Row 'TestNow' $theme 'PASS' $testStatus
                } else {
                    Add-Row 'TestNow' $theme 'FAIL' 'no measured or not-measured status appeared within 12 s'
                }
            }
        } catch {
            Write-Output "ERROR SettingsRules $theme $($_.Exception.Message)"
            $rows.Add("SettingsRules,$theme,FAIL,$($_.Exception.Message)")
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
            if (Test-Path $backupPath) { Copy-Item $backupPath $overridesPath -Force }
            elseif (Test-Path $overridesPath) { Remove-Item $overridesPath -Force }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        New-Item -ItemType Directory -Force (Split-Path -Parent $overridesPath) | Out-Null
        Copy-Item $backupPath $overridesPath -Force
        Remove-Item $backupPath -Force
    } elseif (Test-Path $overridesPath) {
        Remove-Item $overridesPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Settings Rules audit to $outPath"
