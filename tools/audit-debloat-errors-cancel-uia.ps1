# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: opt-in Debloat Windows tab Review -> Cancel and invalid
    preset JSON import error path in Light and Dark. Restores dev settings.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-debloat-errors-cancel-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DebloatErrWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-debloat-err.json'
$hadSettings = Test-Path $settingsPath
if ($hadSettings) { Copy-Item $settingsPath $backupPath -Force }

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

function Find-Dialog([int]$ProcessId, $OwnerWin, [string]$Title, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
        $d = $OwnerWin.FindFirst([System.Windows.Automation.TreeScope]::Children, $cond)
        if ($d) { return $d }
        $d2 = Find-Window -ProcessId $ProcessId -Title $Title -TimeoutSeconds 1
        if ($d2) { return $d2 }
        Start-Sleep -Milliseconds 200
    }
    return $null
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

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

function Seed-DebloatOptIn {
    New-Item -ItemType Directory -Force (Split-Path -Parent $settingsPath) | Out-Null
    $obj = if (Test-Path $settingsPath) { Get-Content $settingsPath -Raw | ConvertFrom-Json } else { [pscustomobject]@{} }
    $obj | Add-Member -NotePropertyName 'WindowsDebloatEnabled' -NotePropertyValue $true -Force
    $obj | Add-Member -NotePropertyName 'AndroidDebloatEnabled' -NotePropertyValue $true -Force
    $obj | Add-Member -NotePropertyName 'OnboardingCompleted' -NotePropertyValue $true -Force
    $obj | ConvertTo-Json -Depth 12 | Set-Content -Path $settingsPath -Encoding UTF8
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')

function Add-Row([string]$action, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$action,$theme,$result,$note"
    $rows.Add($line)
    Write-Output $line
}

$badPresetPath = Join-Path $repoRoot 'artifacts/v9-97-bad-debloat-preset.json'

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            Seed-DebloatOptIn
            Set-Content -Path $badPresetPath -Value '{not valid json' -Encoding UTF8

            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }

            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][DebloatErrWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][DebloatErrWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500

            if (-not (Select-Nav $win 'Debloat')) { throw "Debloat nav not found ($theme)" }
            Start-Sleep -Milliseconds 800

            # 1. Review -> Cancel
            $revBtn = Wait-Control $win 'Review debloat changes' ([System.Windows.Automation.ControlType]::Button) 10000
            if (-not $revBtn) { throw "Review debloat changes button not found ($theme)" }
            $revBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $cancelBtn = Wait-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button) 5000
            $cancelGone = $false
            if ($cancelBtn) {
                $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                $deadline = (Get-Date).AddSeconds(5)
                while ((Get-Date) -lt $deadline -and -not $cancelGone) {
                    if (-not (Find-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button))) {
                        $cancelGone = $true
                    } else {
                        Start-Sleep -Milliseconds 150
                    }
                }
            }
            Add-Row 'ReviewCancel' $theme $(if ($cancelBtn -and $cancelGone -and -not $proc.HasExited) { 'PASS' } else { 'FAIL' }) "opened=$([bool]$cancelBtn);closed=$cancelGone"

            # 2. Invalid preset JSON import error
            $impBtn = Wait-Control $win 'Import debloat preset' ([System.Windows.Automation.ControlType]::Button) 5000
            if (-not $impBtn) { throw "Import debloat preset button not found ($theme)" }
            $impBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $dlg = Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Import FPM debloat preset' -TimeoutMs 8000
            if (-not $dlg) { throw "Import FPM debloat preset dialog did not open ($theme)" }

            [void][DebloatErrWin32]::SetForegroundWindow([IntPtr]$dlg.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 350
            [System.Windows.Forms.SendKeys]::SendWait('%n')
            Start-Sleep -Milliseconds 250
            [System.Windows.Forms.SendKeys]::SendWait($badPresetPath)
            Start-Sleep -Milliseconds 250
            [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')

            $deadline2 = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline2 -and (Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Import FPM debloat preset' -TimeoutMs 400)) {
                Start-Sleep -Milliseconds 150
            }

            $errMsg = $null
            $deadline3 = (Get-Date).AddSeconds(5)
            $tCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Text)
            while ((Get-Date) -lt $deadline3 -and -not $errMsg) {
                foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
                    try {
                        if ($t.Current.Name -match '^Import refused:') {
                            $errMsg = $t.Current.Name; break
                        }
                    } catch { }
                }
                if (-not $errMsg) { Start-Sleep -Milliseconds 150 }
            }
            Add-Row 'InvalidPresetImport' $theme $(if ($errMsg -and -not $proc.HasExited) { 'PASS' } else { 'FAIL' }) "msg='$errMsg'"
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    Remove-Item $badPresetPath -Force -ErrorAction SilentlyContinue
    if ($hadSettings -and (Test-Path $backupPath)) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    } elseif (-not $hadSettings -and (Test-Path $settingsPath)) {
        Remove-Item $settingsPath -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Debloat errors/cancel audit to $outPath"
