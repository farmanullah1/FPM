# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Files page Scan (Downloads tab) and tab switching
    (Downloads / Large files / Duplicates / Downloads) in Light and Dark.
    Read-only (no files moved or deleted).
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-files-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FilesAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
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

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][FilesAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][FilesAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Files')) { throw "Files nav not found ($theme)" }

        $scanBtn = Wait-Control $win 'Files: Scan' ([System.Windows.Automation.ControlType]::Button)
        if (-not $scanBtn) { throw "Files: Scan button not found ($theme)" }
        $enDeadline = (Get-Date).AddSeconds(15)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
        $scanBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400
        $enDeadline2 = (Get-Date).AddSeconds(25)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline2) { Start-Sleep -Milliseconds 200 }
        Add-Row 'ScanDownloads' $theme $(if ($scanBtn.Current.IsEnabled -and -not $proc.HasExited) { 'PASS' } else { 'FAIL' }) 'completed cleanly'

        $largeTab = Find-Control $win 'Large files tab' ([System.Windows.Automation.ControlType]::Button)
        $dupTab = Find-Control $win 'Duplicates tab' ([System.Windows.Automation.ControlType]::Button)
        $dlTab = Find-Control $win 'Downloads tab' ([System.Windows.Automation.ControlType]::Button)
        if (-not $largeTab -or -not $dupTab -or -not $dlTab) { throw "Files tabs missing ($theme)" }

        $largeTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 300
        $scanBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 300
        $enLarge = (Get-Date).AddSeconds(35)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $enLarge) { Start-Sleep -Milliseconds 200 }
        $tCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        $largeSummary = $null
        foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
            try {
                if ($t.Current.Name -match '^(\d+ files ·|No files .+ found\.)') { $largeSummary = $t.Current.Name; break }
            } catch { }
        }
        Add-Row 'ScanLargeFiles' $theme $(if ($scanBtn.Current.IsEnabled -and -not $proc.HasExited -and $largeSummary) { 'PASS' } else { 'FAIL' }) "summary='$largeSummary'"

        $dupTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 300
        $scanBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 300
        $enDup = (Get-Date).AddSeconds(35)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $enDup) { Start-Sleep -Milliseconds 200 }
        $dupSummary = $null
        foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
            try {
                if ($t.Current.Name -match '^(\d+ duplicate sets ·|No duplicate files were found\.)') { $dupSummary = $t.Current.Name; break }
            } catch { }
        }
        Add-Row 'ScanDuplicates' $theme $(if ($scanBtn.Current.IsEnabled -and -not $proc.HasExited -and $dupSummary) { 'PASS' } else { 'FAIL' }) "summary='$dupSummary'"

        $dlTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $dlFilter = Wait-Control $win 'Downloads filter' ([System.Windows.Automation.ControlType]::ComboBox)
        $responsive = (-not $proc.HasExited) -and [bool]$dlFilter
        Add-Row 'TabSwitch' $theme $(if ($responsive) { 'PASS' } else { 'FAIL' }) "LargeFiles -> Duplicates -> Downloads; filterFound=$([bool]$dlFilter)"
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Files actions audit to $outPath"
