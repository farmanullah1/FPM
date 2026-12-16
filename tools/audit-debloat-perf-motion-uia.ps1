# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Opt-in Debloat page (Windows, Apps, Android tabs) perf trace and
    live ReduceMotion=true check in Light and Dark (restores dev settings in finally).
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-debloat-perf-motion-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DebloatPerfWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-debloatpm.json'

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

function Select-Item($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
            $pat.Invoke(); return $true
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

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Tab,Theme,NavMs,WorkingSetMB,Handles,UnnamedFocusables,Responsive,Result')

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            if (Test-Path $backupPath) {
                $seed = Get-Content $backupPath -Raw
                $seed = [regex]::Replace($seed, '"ReduceMotion"\s*:\s*(?:true|false)', '"ReduceMotion": true')
                $seed = [regex]::Replace($seed, '"WindowsDebloatEnabled"\s*:\s*(?:true|false)', '"WindowsDebloatEnabled": true')
                $seed = [regex]::Replace($seed, '"AndroidDebloatEnabled"\s*:\s*(?:true|false)', '"AndroidDebloatEnabled": true')
                Set-Content -Path $settingsPath -Value $seed -Encoding UTF8
            }

            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }

            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][DebloatPerfWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][DebloatPerfWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 400

            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            if (-not (Select-Item $win 'Debloat')) { throw "Debloat nav not found ($theme)" }
            Start-Sleep -Milliseconds 350
            $sw.Stop()
            $navMs = $sw.ElapsedMilliseconds

            foreach ($tab in @('Windows tab', 'Apps tab', 'Android tab')) {
                $tabSw = [System.Diagnostics.Stopwatch]::StartNew()
                if (-not (Select-Item $win $tab)) { throw "Debloat tab '$tab' not found ($theme)" }
                Start-Sleep -Milliseconds 250
                $tabSw.Stop()

                $pInfo = Get-Process -Id $proc.Id
                $wsMb = [math]::Round($pInfo.WorkingSet64 / 1MB, 2)
                $handles = $pInfo.HandleCount

                $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
                $unnamed = 0
                foreach ($el in $all) {
                    try {
                        if ($el.Current.IsKeyboardFocusable -and [string]::IsNullOrWhiteSpace($el.Current.Name)) {
                            $unnamed++
                        }
                    } catch { }
                }

                $responsive = (-not $proc.HasExited)
                $ms = if ($tab -eq 'Windows tab') { $navMs } else { $tabSw.ElapsedMilliseconds }
                $res = if ($unnamed -eq 0 -and $responsive) { 'PASS' } else { 'FAIL' }
                $line = "$tab,$theme,$ms,$wsMb,$handles,$unnamed,$responsive,$res"
                $rows.Add($line)
                Write-Output $line
            }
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
Write-Output "Saved Debloat perf & reduced-motion audit to $outPath"
