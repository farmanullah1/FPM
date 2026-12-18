# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Downloads page live error paths (invalid URL scheme and
    invalid save folder path) in Light and Dark. No network request or queue mutation.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-downloads-errors-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DownloadsErrWin32 {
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

        $hwnd = [IntPtr]::Zero
        $hDeadline = (Get-Date).AddSeconds(5)
        while ($hwnd -eq [IntPtr]::Zero -and (Get-Date) -lt $hDeadline) {
            try { $hwnd = [IntPtr]$win.Current.NativeWindowHandle } catch { $hwnd = [IntPtr]::Zero }
            if ($hwnd -eq [IntPtr]::Zero) { Start-Sleep -Milliseconds 150 }
        }
        [void][DownloadsErrWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][DownloadsErrWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Downloads')) { throw "Downloads nav not found ($theme)" }
        Start-Sleep -Milliseconds 700

        $openAddBtn = Wait-Control $win 'Add download' ([System.Windows.Automation.ControlType]::Button) 8000
        if (-not $openAddBtn) { throw "Add download button not found ($theme)" }
        $openAddBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

        $urlBox = Wait-Control $win 'Download link, starting with http, https or magnet' ([System.Windows.Automation.ControlType]::Edit) 5000
        $folderBox = Wait-Control $win 'Folder to save the download into' ([System.Windows.Automation.ControlType]::Edit) 5000
        $goBtn = Wait-Control $win 'Add this link to the queue' ([System.Windows.Automation.ControlType]::Button) 5000
        if (-not $urlBox -or -not $folderBox -or -not $goBtn) { throw "Downloads Add controls missing ($theme)" }

        # 1. Invalid URL scheme refused (stays open, URL preserved)
        $urlVal = $urlBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $urlVal.SetValue('ftp://example.invalid')
        Start-Sleep -Milliseconds 200
        $goBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 800
        $stillOpen1 = [bool](Find-Control $win 'Add this link to the queue' ([System.Windows.Automation.ControlType]::Button))
        $keptUrl1 = $urlVal.Current.Value
        $ok1 = ($stillOpen1 -and $keptUrl1 -eq 'ftp://example.invalid' -and -not $proc.HasExited)
        Add-Row 'InvalidUrlRefused' $theme $(if ($ok1) { 'PASS' } else { 'FAIL' }) "panelOpen=$stillOpen1;url='$keptUrl1'"

        # 2. Invalid folder path refused (stays open, URL preserved)
        $folderVal = $folderBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $urlVal.SetValue('https://example.invalid/test.zip')
        $folderVal.SetValue('C:\invalid<>folder')
        Start-Sleep -Milliseconds 200
        $goBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 800
        $stillOpen2 = [bool](Find-Control $win 'Add this link to the queue' ([System.Windows.Automation.ControlType]::Button))
        $keptUrl2 = $urlVal.Current.Value
        $ok2 = ($stillOpen2 -and $keptUrl2 -eq 'https://example.invalid/test.zip' -and -not $proc.HasExited)
        Add-Row 'InvalidFolderRefused' $theme $(if ($ok2) { 'PASS' } else { 'FAIL' }) "panelOpen=$stillOpen2;url='$keptUrl2'"
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Downloads error audit to $outPath"
