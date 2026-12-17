# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Storage / Cleanup Center plan approval then Cancel in Light and Dark.
    Opens the Deep cleanup window Advanced tab, reviews a plan with "proceed", clicks
    Cancel, and verifies the plan is dropped with nothing deleted. Never clicks Confirm.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-storage-cancel-plan-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class StorageCancelWin32 {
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
$historyPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\cleanup_history.json'

function Get-HistoryHash {
    if (-not (Test-Path $historyPath)) { return 'missing' }
    try { return (Get-FileHash $historyPath -Algorithm SHA256).Hash } catch { return 'unreadable' }
}

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ButtonMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el }
        } catch { }
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        } catch { }
    }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 7000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-ShownEdit($Window) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Edit)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if (-not $el.Current.IsOffscreen -and $el.Current.IsEnabled) { return $el }
        } catch { }
    }
    return $null
}

function Is-Shown($Element) {
    if (-not $Element) { return $false }
    try { return -not $Element.Current.IsOffscreen } catch { return $false }
}

function Invoke-Button($Element) {
    if (-not $Element) { return $false }
    $ip = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
        $ip.Invoke()
        return $true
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
$rows.Add('Check,Theme,Result,Responsive,Note')

function Add-Row([string]$check, [string]$theme, [bool]$ok, $proc, [string]$note) {
    $resp = if ($proc -and -not $proc.HasExited) { 'True' } else { 'False' }
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$note"
    $rows.Add($line); Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][StorageCancelWin32]::SetCursorPos(400, 10)
    $proc = $null
    $beforeHash = Get-HistoryHash
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--cleanup-smoke' -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Deep cleanup' -TimeoutSeconds 30
        if (-not $win) { throw "Deep cleanup window did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][StorageCancelWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)

        $advancedBtn = Find-ByName $win 'Show the Advanced tab'
        if (-not $advancedBtn) { throw "Advanced tab button not found ($theme)" }
        [void](Invoke-Button $advancedBtn)
        Start-Sleep -Milliseconds 500

        $summary = Wait-TextMatch $win 'rows? measured|Nothing has been measured yet' 25000
        if ($summary -notmatch 'rows? measured') {
            $quick = Find-ButtonMatch $win '^Quick Scan$'
            if ($quick) { [void](Invoke-Button $quick) }
            $summary = Wait-TextMatch $win 'rows? measured' 30000
        }
        if (-not $summary) { throw "Cleanup Center scan summary not found ($theme)" }

        $edit = Find-ShownEdit $win
        if (-not $edit) { throw "Approval command text box not found ($theme)" }
        $vp = $null
        if (-not $edit.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) {
            throw "Approval command text box has no ValuePattern ($theme)"
        }
        $vp.SetValue('proceed')
        Start-Sleep -Milliseconds 200

        $review = Find-ButtonMatch $win '^Review command$'
        if (-not $review -or -not $review.Current.IsEnabled) { throw "Review command button not enabled ($theme)" }
        [void](Invoke-Button $review)
        $readyText = Wait-TextMatch $win 'Confirm below to run the plan\.' 8000
        $confirm = $null
        $deadline = (Get-Date).AddSeconds(6)
        while ((Get-Date) -lt $deadline -and -not (Is-Shown $confirm)) {
            $confirm = Find-ButtonMatch $win '^Confirm and clean$'
            if (-not (Is-Shown $confirm)) { Start-Sleep -Milliseconds 150 }
        }
        $planReady = [bool]$readyText -and (Is-Shown $confirm)
        Add-Row 'Plan review ready' $theme $planReady $proc "summary='$summary';ready='$readyText';confirmShown=$(Is-Shown $confirm)"

        $cancel = Find-ButtonMatch $win '^Cancel$'
        if (-not (Is-Shown $cancel)) { throw "Cancel plan button not shown ($theme)" }
        [void](Invoke-Button $cancel)
        $cancelledText = Wait-TextMatch $win '^Plan cancelled\. Nothing was deleted\.$' 6000
        $confirmAfter = Find-ButtonMatch $win '^Confirm and clean$'
        $historyAfter = Get-HistoryHash
        $ok = [bool]$cancelledText -and (-not (Is-Shown $confirmAfter)) -and (-not $proc.HasExited) -and ($historyAfter -eq $beforeHash)
        Add-Row 'Cancel plan' $theme $ok $proc "text='$cancelledText';confirmShownAfter=$(Is-Shown $confirmAfter);historyUnchanged=$($historyAfter -eq $beforeHash)"
    } catch {
        Add-Row 'Cancel plan' $theme $false $proc ($_.Exception.Message -replace ',', ';')
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Storage cancel plan audit to $outPath"
