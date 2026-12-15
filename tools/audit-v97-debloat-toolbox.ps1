# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA audit for FloatingToolbar (real window), opt-in Debloat (4 widths x 2 themes),
    Toolbox 25 tools + category filters, and Command Palette Esc close.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-debloat-toolbox-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class V97DTWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Find-WindowNamed([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) {
            if ($w.Current.Name -match $Pattern) { return $w }
        }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Measure-Element($Root, [int]$ProcessId) {
    $all = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) { $unnamed++ }
            }
        } catch { }
    }
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; FocusInside = $focusInside }
}

function Find-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Select-Named($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) { $pat.Toggle(); return $true }
    }
    return $false
}

function Stop-DevApp($proc) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,Responsive,Notes')

foreach ($theme in @('Light', 'Dark')) {
    $tArg = $theme.ToLowerInvariant()

    # 1. FloatingToolbar real window ("FPM - Toolbar")
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--toolbar-only' -PassThru
    try {
        $tbWin = Find-WindowNamed -ProcessId $proc.Id -Pattern 'FPM - Toolbar' -TimeoutSeconds 25
        if (-not $tbWin) { throw "FPM - Toolbar did not appear for $theme" }
        Start-Sleep -Milliseconds 600
        $m = Measure-Element $tbWin $proc.Id
        $rows.Add("FloatingToolbar,$theme,native,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$(if (-not $proc.HasExited) {'yes'} else {'no'}),$($tbWin.Current.Name)")
        Write-Output "FloatingToolbar ($theme): total=$($m.Total) focusable=$($m.Focusable) unnamed=$($m.Unnamed)"
    } finally { Stop-DevApp $proc }

    # 2. Main window: Debloat opt-in + Toolbox + Command Palette Esc close
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $tArg -PassThru
    try {
        $win = Find-WindowNamed -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 35
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][V97DTWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 300

        # 2a. Command Palette Esc close check
        $before = (Measure-Element $win $proc.Id).Total
        [void][V97DTWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 120
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        Start-Sleep -Milliseconds 350
        $during = (Measure-Element $win $proc.Id).Total
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 300
        $after = (Measure-Element $win $proc.Id).Total
        $rows.Add("CommandPaletteEsc,$theme,1280,$after,0,0,yes,yes,before=$before during=$during after=$after")
        Write-Output "CommandPaletteEsc ($theme): before=$before during=$during after=$after"

        # 2b. Toolbox 25 tools + category tabs
        [void](Select-Named $win 'Toolbox')
        Start-Sleep -Milliseconds 400
        $toolsList = Find-Named $win 'Toolbox tools'
        $toolCount = 0
        if ($toolsList) {
            $items = $toolsList.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)
            $toolCount = $items.Count
        }
        $mTb = Measure-Element $win $proc.Id
        $rows.Add("Toolbox,$theme,1280,$($mTb.Total),$($mTb.Focusable),$($mTb.Unnamed),$($mTb.FocusInside),yes,tools=$toolCount")
        Write-Output "Toolbox ($theme): total=$($mTb.Total) focusable=$($mTb.Focusable) unnamed=$($mTb.Unnamed) tools=$toolCount"

        # 2c. Opt-in Debloat via Settings -> Features
        [void](Select-Named $win 'Settings')
        Start-Sleep -Milliseconds 400
        $featExpander = Find-Named $win 'Features settings section'
        if ($featExpander) {
            $ep = $null
            if ($featExpander.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$ep)) {
                $ep.Expand()
                Start-Sleep -Milliseconds 300
            }
        }
        $winToggle = Find-Named $win 'Windows debloat'
        if ($winToggle) {
            $tp = $null
            if ($winToggle.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
                if ($tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::Off) {
                    $tp.Toggle()
                    Start-Sleep -Milliseconds 250
                    [void](Select-Named $win 'Turn on Windows debloat')
                    Start-Sleep -Milliseconds 300
                }
            }
        }
        $debloatNav = Select-Named $win 'Debloat'
        Start-Sleep -Milliseconds 500
        if ($debloatNav) {
            foreach ($wPx in @(360, 460, 640, 1280)) {
                [void][V97DTWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $wPx, 860, 0x0040)
                Start-Sleep -Milliseconds 250
                $mD = Measure-Element $win $proc.Id
                $rows.Add("Debloat,$theme,$wPx,$($mD.Total),$($mD.Focusable),$($mD.Unnamed),$($mD.FocusInside),$(if (-not $proc.HasExited) {'yes'} else {'no'}),opt-in")
                Write-Output "Debloat ($theme, $wPx): total=$($mD.Total) focusable=$($mD.Focusable) unnamed=$($mD.Unnamed)"
            }
        } else {
            $rows.Add("Debloat,$theme,1280,0,0,0,no,yes,nav-not-found")
            Write-Output "Debloat ($theme): nav-not-found"
        }

        # Restore Windows debloat off so dev settings stay clean
        [void](Select-Named $win 'Settings')
        Start-Sleep -Milliseconds 300
        $winToggle2 = Find-Named $win 'Windows debloat'
        if ($winToggle2) {
            $tp2 = $null
            if ($winToggle2.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp2)) {
                if ($tp2.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) {
                    $tp2.Toggle()
                    Start-Sleep -Milliseconds 250
                }
            }
        }
    } finally { Stop-DevApp $proc }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved V9-97 debloat/toolbox audit to $outPath"
