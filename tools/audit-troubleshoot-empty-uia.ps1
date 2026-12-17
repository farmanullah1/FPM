# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Troubleshoot initial empty result state, fix preview,
    Cancel with the cancelled message, and return to the empty result state,
    in Light and Dark. Read-only: no fix is run.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-troubleshoot-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TroubleshootEmptyWin32 {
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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 7000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        }
    } catch { }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-FixButton($Window, [string]$Name) {
    $btn = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Button)
    if ($btn) { return $btn }
    $list = Find-Control $Window 'Troubleshoot fixes list' ([System.Windows.Automation.ControlType]::List)
    if (-not $list) { return $null }
    $itemCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $item = $list.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $itemCond)
    if (-not $item) { return $null }
    if ($item.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button) { return $item }
    $btnCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    return $item.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $btnCond)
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
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$note"
    $rows.Add($line); Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][TroubleshootEmptyWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][TroubleshootEmptyWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'Troubleshoot')) { throw "Troubleshoot nav not found ($theme)" }
        Start-Sleep -Milliseconds 500

        $refreshBtn = Wait-Control $win 'Troubleshoot: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if ($refreshBtn) {
            $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 400
        }

        # Initial state: empty result text, no fix selected, confirm bar hidden.
        $empty = Wait-TextMatch $win '^No troubleshoot action has been run\.$' 4000
        $barHidden = -not (Find-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button))
        Add-Row 'Troubleshoot initial empty result' $theme ([bool]$empty -and $barHidden) $proc "result='$empty';confirmBarHidden=$barHidden"

        $diagBtn = Find-FixButton $win 'Diagnose network'
        if (-not $diagBtn) { throw "Diagnose network fix button not found ($theme)" }
        $diagBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 350
        $preview = Wait-TextMatch $win '^Run read-only network diagnostics\. No network settings are changed\.$' 3000
        $selectedTitle = Wait-TextMatch $win '^Diagnose network$' 3000
        $cancelBtn = Wait-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button) 4000
        if (-not $cancelBtn) { throw "Confirm bar Cancel button not shown ($theme)" }
        $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400

        $barAfter = -not (Find-Control $win 'Cancel' ([System.Windows.Automation.ControlType]::Button))
        $cancelled = Wait-TextMatch $win '^Fix cancelled\. Nothing was run\.$' 3000
        $ok = $barAfter -and [bool]$cancelled -and (-not $proc.HasExited) -and [bool]$selectedTitle -and [bool]$preview
        $previewClean = if ($preview) { ($preview.Substring(0, [Math]::Min(60, $preview.Length))) -replace ',', ';' } else { '' }
        Add-Row 'Troubleshoot cancel returns to empty result' $theme $ok $proc "selected='$selectedTitle';preview='$previewClean';confirmBarHiddenAfter=$barAfter;result='$cancelled'"
    } catch {
        Add-Row 'Troubleshoot empty result' $theme $false $proc ($_.Exception.Message -replace ',', ';')
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Troubleshoot empty result audit to $outPath"
