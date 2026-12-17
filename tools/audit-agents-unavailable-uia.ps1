# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Agents page unavailable state on this Windows Home PC
    (Windows Sandbox unavailable with reason; read-only page has no Cancel
    control) in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-agents-unavailable-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AgentsUnavailableWin32 {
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

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-Button($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Count-CancelButtons($Window) {
    $count = 0
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { if ($el.Current.Name -match '^Cancel') { $count++ } } catch { }
    }
    return $count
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
        [void][AgentsUnavailableWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][AgentsUnavailableWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'Agents')) { throw "Agents nav not found ($theme)" }
        Start-Sleep -Milliseconds 600

        $refreshBtn = Find-Button $win 'Agent management: Refresh'
        if ($refreshBtn) {
            $enDeadline = (Get-Date).AddSeconds(15)
            while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
            if ($refreshBtn.Current.IsEnabled) {
                $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                Start-Sleep -Milliseconds 400
                $deadline = (Get-Date).AddSeconds(25)
                while (-not $refreshBtn.Current.IsEnabled -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
            }
        }

        $status = Wait-TextMatch $win '^Windows Sandbox unavailable$' 6000
        $homeEdition = Wait-TextMatch $win '^Not available on Windows Home$' 6000
        $reason = Wait-TextMatch $win '^Windows Sandbox is not available on Windows Home\. FPM will not pretend to deploy one\.$' 6000
        $edition = Wait-TextMatch $win '^Windows edition: Core$' 6000

        Add-Row 'Agents sandbox unavailable' $theme ([bool]$status) $proc "status='$status'"
        Add-Row 'Agents sandbox Home reason' $theme ([bool]$homeEdition -and [bool]$reason -and [bool]$edition) $proc "home='$homeEdition'; edition='$edition'; reason='$reason'"

        $createBtn = Find-Button $win 'Create sandbox and deploy'
        $createDisabled = $createBtn -and -not $createBtn.Current.IsEnabled
        Add-Row 'Agents sandbox action disabled' $theme ([bool]$createDisabled) $proc "createButton=$([bool]$createBtn); enabled=$(if ($createBtn) { $createBtn.Current.IsEnabled } else { 'missing' })"

        # Cancel: the read-only page has no Cancel control and Refresh finishes on its own.
        $cancelCount = Count-CancelButtons $win
        $refreshReady = $refreshBtn -and $refreshBtn.Current.IsEnabled
        Add-Row 'Agents no cancel needed' $theme ($cancelCount -eq 0 -and [bool]$refreshReady) $proc "cancelButtons=$cancelCount; refreshFinished=$([bool]$refreshReady)"
    } catch {
        Add-Row 'Agents unavailable state' $theme $false $proc $_.Exception.Message
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Agents unavailable state audit to $outPath"
