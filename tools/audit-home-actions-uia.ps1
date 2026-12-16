# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Home / Boost live workflow and reduced motion in Light and Dark.
    Seeds ReduceMotion=true (restored in finally), tests Smart boost toggle, Boost action
    (skipping temp-file deletion if inline consent appears), and Set Smart boost navigation.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-home-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class HomeAuditWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-home.json'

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

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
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

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    while ((Get-Date) -lt $deadline) {
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            try {
                if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
            } catch { }
        }
        Start-Sleep -Milliseconds 150
    }
    return $null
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
        $proc = $null
        try {
            if (Test-Path $backupPath) {
                $seed = Get-Content $backupPath -Raw
                $seed = [regex]::Replace($seed, '"ReduceMotion"\s*:\s*(?:true|false)', '"ReduceMotion": true')
                Set-Content -Path $settingsPath -Value $seed -Encoding UTF8
            }

            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }

            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][HomeAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][HomeAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            if (-not (Select-Nav $win 'Home')) { throw "Home nav not found ($theme)" }
            Start-Sleep -Milliseconds 600

            # 1. Smart boost toggle
            $sbToggle = Find-Control $win 'Smart boost' ([System.Windows.Automation.ControlType]::CheckBox)
            if (-not $sbToggle) { throw "Smart boost CheckBox not found ($theme)" }
            $togPat = $sbToggle.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            $togPat.Toggle()
            $sbMsg1 = Wait-Text $win 'Smart Boost (on|off)'
            $togPat.Toggle()
            $sbMsg2 = Wait-Text $win 'Smart Boost (on|off)'
            Add-Row 'SmartBoostToggle' $theme $(if ($sbMsg1 -and $sbMsg2) { 'PASS' } else { 'FAIL' }) "$($sbMsg1 -replace ',', ';') -> $($sbMsg2 -replace ',', ';')"

            # 2. Boost button (with ReduceMotion=true)
            $boostBtn = Find-Control $win 'Boost' ([System.Windows.Automation.ControlType]::Button)
            if (-not $boostBtn) { throw "Boost button not found ($theme)" }
            $boostBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 500

            # Handle inline temp-file consent if it appears (skip temp deletion)
            $skipBtn = Find-Control $win 'Skip temporary files' ([System.Windows.Automation.ControlType]::Button)
            $consentHandled = 'direct'
            if ($skipBtn) {
                $skipBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                $consentHandled = 'skipped-temp'
            }

            Start-Sleep -Milliseconds 1500
            $responsive = (-not $proc.HasExited)
            Add-Row 'BoostReducedMotion' $theme $(if ($responsive) { 'PASS' } else { 'FAIL' }) "consent=$consentHandled; responsive=$responsive"

            # 3. Capture & Act -> opens Capture & Act tool window, close cleanly
            $captureBtn = Find-Control $win 'Capture' ([System.Windows.Automation.ControlType]::Button)
            if (-not $captureBtn) { throw "Capture button not found ($theme)" }
            $captureBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $capWin = Wait-Control $win 'Capture & Act' ([System.Windows.Automation.ControlType]::Window)
            if (-not $capWin) { $capWin = Find-Window -ProcessId $proc.Id -Title 'Capture & Act' -TimeoutSeconds 5 }
            if (-not $capWin) { throw "Capture & Act window did not open ($theme)" }
            $capWinPat = $capWin.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern)
            $capWinPat.Close()
            Start-Sleep -Milliseconds 400
            $responsiveCap = (-not $proc.HasExited)
            Add-Row 'CaptureAndAct' $theme $(if ($responsiveCap) { 'PASS' } else { 'FAIL' }) "opened='Capture & Act'; closed; responsive=$responsiveCap"

            # 4. Set Smart boost -> Settings
            $setSbBtn = Find-Control $win 'Set Smart boost' ([System.Windows.Automation.ControlType]::Button)
            if (-not $setSbBtn) { throw "Set Smart boost button not found ($theme)" }
            $setSbBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $settingsHeader = Wait-Text $win 'Search every setting|General|Appearance'
            Add-Row 'SetSmartBoostNav' $theme $(if ($settingsHeader) { 'PASS' } else { 'FAIL' }) 'Navigated to Settings'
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
Write-Output "Saved Home actions audit to $outPath"
