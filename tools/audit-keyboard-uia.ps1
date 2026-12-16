# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Tab order on every nav rail page in Light and Dark.
    Presses Tab repeatedly and verifies focus stays inside the main window.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-keyboard-uia.csv',
    [int]$MaxSteps = 20
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class KeyboardAuditWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int command);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$pages = @(
    'Home', 'Process', 'Protection', 'Troubleshoot', 'Storage', 'Apps',
    'Deep uninstall', 'Startup', 'Files', 'Downloads', 'App updates',
    'Restore', 'Agents', 'Toolbox', 'Settings', 'Feedback'
)

function Test-Foreground([int]$ProcessId) {
    $handle = [KeyboardAuditWin32]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { return $false }
    $owner = 0
    [void][KeyboardAuditWin32]::GetWindowThreadProcessId($handle, [ref]$owner)
    return $owner -eq $ProcessId
}

function Find-DevWindow([int]$ProcessId, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq 'FPM DEV') { return $w }
        }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Select-Page($Window, [string]$Name) {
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

function Invoke-TabWalk($Window, [int]$ProcessId, [IntPtr]$Handle) {
    try { $Window.SetFocus() } catch { }
    [void][KeyboardAuditWin32]::ShowWindow($Handle, 9)
    for ($attempt = 0; $attempt -lt 20 -and -not (Test-Foreground $ProcessId); $attempt++) {
        [void][KeyboardAuditWin32]::SetForegroundWindow($Handle)
        Start-Sleep -Milliseconds 100
    }
    if (-not (Test-Foreground $ProcessId)) {
        return [pscustomobject]@{ Steps = 0; Inside = $false; Escaped = 'no-foreground'; Null = 0 }
    }

    $nullFocus = 0
    $escaped = ''
    $stepsDone = 0
    for ($step = 1; $step -le $MaxSteps; $step++) {
        if (-not (Test-Foreground $ProcessId)) { $escaped = "step$step-foreground"; break }
        [System.Windows.Forms.SendKeys]::SendWait('{TAB}')
        Start-Sleep -Milliseconds 55
        $stepsDone = $step
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        if (-not $focused) { $nullFocus++; continue }
        $cursor = $focused
        $inside = $false
        for ($depth = 0; $depth -lt 40 -and $cursor; $depth++) {
            if ($cursor.Equals($Window)) { $inside = $true; break }
            try { $cursor = [System.Windows.Automation.TreeWalker]::RawViewWalker.GetParent($cursor) }
            catch { break }
        }
        if (-not $inside) { $escaped = "step$step-outside"; break }
    }

    return [pscustomobject]@{
        Steps = $stepsDone
        Inside = ($escaped -eq '' -and $nullFocus -eq 0)
        Escaped = $(if ($escaped -eq '') { 'none' } else { $escaped })
        Null = $nullFocus
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Page,Theme,TabSteps,FocusStayedInside,NullFocused,Result,Note')

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-DevWindow -ProcessId $proc.Id
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 300

        foreach ($page in $pages) {
            [void][KeyboardAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            Start-Sleep -Milliseconds 120
            $selected = Select-Page $win $page
            Start-Sleep -Milliseconds 350
            $walk = Invoke-TabWalk $win $proc.Id $hwnd
            $note = if ($selected) { '' } else { 'page-not-selected' }
            if ($walk.Escaped -ne 'none') { $note = ($note + ';' + $walk.Escaped).TrimStart(';') }
            $line = "$page,$theme,$($walk.Steps),$($walk.Inside),$($walk.Null),$(if ($walk.Inside) { 'PASS' } else { 'FAIL' }),$note"
            $rows.Add($line)
            Write-Output $line
        }
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 500
        if ($proc -and -not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved keyboard audit to $outPath"
