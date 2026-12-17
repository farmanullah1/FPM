# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: open the Toolbox page, expand the Desktop toolbar editor and
    check that the 7 unavailable toolbar metrics show their "Unavailable — ..."
    reason with no fake values, in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-unavailable-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ToolboxUnavailableWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr state);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public static IntPtr[] WindowsOf(uint wanted) {
        var handles = new List<IntPtr>();
        EnumWindows((handle, state) => {
            uint owner;
            GetWindowThreadProcessId(handle, out owner);
            if (owner == wanted && IsWindowVisible(handle)) handles.Add(handle);
            return true;
        }, IntPtr.Zero);
        return handles.ToArray();
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

# Keep in sync with ToolboxViewModel.UnavailableMetricItems.
$metrics = @(
    @{ Title = 'CPU'; Status = 'Unavailable — CPU percentage requires a running performance sampler' },
    @{ Title = 'GPU'; Status = 'Unavailable — GPU telemetry needs a verified vendor probe' },
    @{ Title = 'Disk'; Status = 'Unavailable — disk activity is not measured here' },
    @{ Title = 'Network'; Status = 'Unavailable — upload/download is one paired metric' },
    @{ Title = 'Battery time'; Status = 'Unavailable — remaining-time estimate needs a measured battery source' },
    @{ Title = 'CPU temperature'; Status = 'Unavailable — needs owner-approved hardware sensors' },
    @{ Title = 'GPU temperature'; Status = 'Unavailable — needs owner-approved hardware sensors' }
)

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 35) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [ToolboxUnavailableWin32]::WindowsOf([uint32]$ProcessId)) {
            try {
                $element = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
                if ($element.Current.Name -match $Pattern) { return $element }
            } catch { }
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

function Wait-ByName($Window, [string]$Name, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $el = Find-ByName $Window $Name
        if ($el) { return $el }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Open-ToolbarEditor($Window) {
    # The Edit toolbar button sits inside the collapsed Tools settings expander.
    $settings = Find-ByName $Window 'Tools settings'
    if ($settings) {
        $sp = $null
        if ($settings.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$sp)) {
            try { $sp.Expand() } catch { }
            Start-Sleep -Milliseconds 500
        }
    }
    $btnCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($btn in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $btnCond)) {
        try {
            if ($btn.Current.Name -match '^Edit toolbar') {
                $ip = $null
                if ($btn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
                    $ip.Invoke(); Start-Sleep -Milliseconds 500
                    return "button '$($btn.Current.Name)'"
                }
            }
        } catch { }
    }
    $expander = Find-ByName $Window 'Desktop toolbar'
    if ($expander) {
        $tp = $null
        if ($expander.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$tp)) {
            $tp.Expand(); Start-Sleep -Milliseconds 400; return 'expander Desktop toolbar'
        }
    }
    return ''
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
    [void][ToolboxUnavailableWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][ToolboxUnavailableWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][ToolboxUnavailableWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 1500
        $nav = $false
        for ($i = 0; $i -lt 12 -and -not $nav; $i++) {
            $nav = Select-Nav $win 'Toolbox'
            if (-not $nav) {
                if ($i -eq 3) {
                    [void](Select-Nav $win 'Agents')
                    Start-Sleep -Milliseconds 200
                    [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                }
                Start-Sleep -Milliseconds 400
            }
        }
        if (-not $nav) { throw "Toolbox nav not found ($theme)" }
        Start-Sleep -Milliseconds 500

        $openedBy = Open-ToolbarEditor $win
        if (-not $openedBy) { throw "Toolbar editor control not found ($theme)" }
        $list = Wait-ByName $win 'Unavailable metrics list' 4000
        if (-not $list) { throw "Unavailable metrics list not found ($theme; opened by $openedBy)" }

        # Collect visible Text names under the unavailable metrics list.
        $textCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        $labels = New-Object System.Collections.Generic.List[string]
        foreach ($el in $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $textCond)) {
            try {
                $n = $el.Current.Name
                if (-not [string]::IsNullOrWhiteSpace($n)) { $labels.Add($n) }
            } catch { }
        }

        $allStartUnavailable = $true
        foreach ($n in $labels) {
            if ($n -match '^Unavailable — ') { continue }
            if ($n -in @('CPU', 'GPU', 'Disk', 'Network', 'Battery time', 'CPU temperature', 'GPU temperature')) { continue }
            $allStartUnavailable = $false
        }
        $statusCount = ($labels | Where-Object { $_ -match '^Unavailable — ' }).Count
        Add-Row 'Unavailable metrics count' $theme ($statusCount -eq 7 -and $allStartUnavailable) $proc "list='Unavailable metrics list'; statuses=$statusCount; labels=$($labels.Count); openedBy='$openedBy'; onlyUnavailableReasons=$allStartUnavailable"

        foreach ($metric in $metrics) {
            # Title "CPU"/"GPU" appears twice (plain + temperature); check status text and matching title occurrence.
            $hasStatus = $labels -contains $metric.Status
            $hasTitle = $labels -contains $metric.Title
            $ok = $hasStatus -and $hasTitle
            Add-Row "$($metric.Title) metric" $theme $ok $proc "title='$($metric.Title)' present=$hasTitle; status='$($metric.Status)' present=$hasStatus"
        }
    } catch {
        Write-Output "ERROR ToolboxUnavailable $theme $($_.Exception.Message)"
        $rows.Add("ToolboxUnavailable,$theme,FAIL,0,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox unavailable metrics audit to $outPath"
