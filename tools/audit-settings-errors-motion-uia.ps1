# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings error paths (protected path whitelist validation)
    and Reduced motion toggle live in Light and Dark.
    Dev settings are backed up and restored.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-errors-motion-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SettingsErrWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-err-motion.json'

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

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 4000) {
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
$rows.Add('Check,Theme,Result,Note')

function Add-Row([string]$check, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$check,$theme,$result,$note"
    $rows.Add($line)
    Write-Output $line
}

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }

            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][SettingsErrWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][SettingsErrWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500

            if (-not (Select-Nav $win 'Settings')) { throw "Settings nav not found ($theme)" }
            Start-Sleep -Milliseconds 800

            $expanders = Get-Expanders $win
            $cleanupExp = $expanders | Where-Object { $_.Current.Name -match '^Cleanup' } | Select-Object -First 1
            if (-not $cleanupExp) { throw "Cleanup expander not found ($theme)" }
            Set-Expanded $cleanupExp $true
            Start-Sleep -Milliseconds 400

            $addBtn = Find-Control $win 'Add path' ([System.Windows.Automation.ControlType]::Button)
            if (-not $addBtn) { throw "Add path button not found ($theme)" }
            $addBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $emptyMsg = Wait-Text $win 'Enter a folder or file to protect\.'
            Add-Row 'WhitelistEmptyError' $theme $(if ($emptyMsg) { 'PASS' } else { 'FAIL' }) ($emptyMsg -replace ',', ';')

            # Find the whitelist Edit control near Add path
            $editCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Edit)
            $edits = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $editCond)
            $wlEdit = $null
            foreach ($ed in $edits) {
                if ($ed.Current.HelpText -match 'Projects|Source' -or $ed.Current.Name -match 'Projects|Source') {
                    $wlEdit = $ed; break
                }
            }
            if (-not $wlEdit -and $edits.Count -ge 2) { $wlEdit = $edits[$edits.Count - 1] }
            if (-not $wlEdit) { throw "Whitelist Edit not found ($theme)" }

            $valPat = $wlEdit.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
            $valPat.SetValue('C:\fpm-audit-nonexistent-path-999')
            Start-Sleep -Milliseconds 150
            $addBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            $missingMsg = Wait-Text $win 'Choose an existing folder or file\. Nothing was added\.'
            Add-Row 'WhitelistMissingPathError' $theme $(if ($missingMsg) { 'PASS' } else { 'FAIL' }) ($missingMsg -replace ',', ';')

            Set-Expanded $cleanupExp $false
            Start-Sleep -Milliseconds 250

            $appExp = $expanders | Where-Object { $_.Current.Name -match '^Appearance' } | Select-Object -First 1
            if (-not $appExp) { throw "Appearance expander not found ($theme)" }
            Set-Expanded $appExp $true
            Start-Sleep -Milliseconds 400

            $rmCheck = Find-Control $win 'Reduce motion' ([System.Windows.Automation.ControlType]::CheckBox)
            if (-not $rmCheck) { throw "Reduce motion CheckBox not found ($theme)" }
            $togPat = $rmCheck.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            if ($togPat.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) {
                $togPat.Toggle(); Start-Sleep -Milliseconds 200
            }
            $togPat.Toggle()
            $rmOnMsg = Wait-Text $win 'Reduced motion: fades only\.'
            Add-Row 'ReduceMotionOn' $theme $(if ($rmOnMsg) { 'PASS' } else { 'FAIL' }) ($rmOnMsg -replace ',', ';')

            $togPat.Toggle()
            $rmOffMsg = Wait-Text $win 'Full motion enabled\.'
            Add-Row 'ReduceMotionOff' $theme $(if ($rmOffMsg) { 'PASS' } else { 'FAIL' }) ($rmOffMsg -replace ',', ';')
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
Write-Output "Saved Settings errors/motion audit to $outPath"
