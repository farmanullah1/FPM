# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: for the 7 local Toolbox panels in Light and Dark, check
    (1) the idle/empty prompt shown on open and (2) Tab traversal stays inside
    the panel with named focusable controls. Closes each panel without running
    any tool action.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-keyboard-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ToolboxKeyboardWin32 {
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

# Keep in sync with AiToolWindowViewModel idle status strings.
$tools = @(
    @{ Title = 'OCR text & table'; Window = 'OCR text & table'; Idle = '^Capture a region to read its text\.$' },
    @{ Title = 'Text cleaner'; Window = 'Text cleaner'; Idle = '^Paste text, choose a cleanup and copy the result\.$' },
    @{ Title = 'Color picker'; Window = 'Color picker'; Idle = '^Pick a pixel to read its color\.$' },
    @{ Title = 'File hash checker'; Window = 'File hash checker'; Idle = '^Choose a file to calculate its hashes\.$' },
    @{ Title = 'Image resize & convert'; Window = 'Image resize & convert'; Idle = '^Choose an image and a new output path\.$' },
    @{ Title = 'Unit converter'; Window = 'Unit converter'; Idle = '^Choose units and enter a value\.$' },
    @{ Title = 'Focus timer'; Window = 'Focus timer'; Idle = '^Focus timer is ready\.$' }
)

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 35) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [ToolboxKeyboardWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Click-Tool($Window, [string]$Title) {
    $list = Find-ByName $Window 'Toolbox tools list'
    if (-not $list) { return $false }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
    foreach ($el in $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $ip = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
            $ip.Invoke(); return $true
        }
    }
    return $false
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

function Get-TopWindowHandle($Element) {
    try {
        $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
        $cur = $Element
        for ($i = 0; $i -lt 40; $i++) {
            $parent = $walker.GetParent($cur)
            if ($null -eq $parent) { break }
            if ($parent.Current.ControlType -eq [System.Windows.Automation.ControlType]::Window) {
                return [IntPtr]$parent.Current.NativeWindowHandle
            }
            $cur = $parent
        }
    } catch { }
    return [IntPtr]::Zero
}

function Test-TabTraversal($Panel, [int]$PanelHandle, [int]$ProcessId, [int]$Presses = 10) {
    [void][ToolboxKeyboardWin32]::SetForegroundWindow([IntPtr]$PanelHandle)
    try { $Panel.SetFocus() } catch { }
    Start-Sleep -Milliseconds 200
    $names = New-Object System.Collections.Generic.List[string]
    $outside = 0; $unnamed = 0; $nullFocus = 0
    for ($i = 0; $i -lt $Presses; $i++) {
        [System.Windows.Forms.SendKeys]::SendWait('{TAB}')
        Start-Sleep -Milliseconds 120
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        if ($null -eq $focused) { $nullFocus++; continue }
        try {
            $name = $focused.Current.Name
            if ([string]::IsNullOrWhiteSpace($name)) { $unnamed++ } else { $names.Add($name) }
            if ($focused.Current.ProcessId -ne $ProcessId) { $outside++ }
            $top = Get-TopWindowHandle $focused
            if ($top -ne [IntPtr]::Zero -and [int]$top -ne $PanelHandle) { $outside++ }
        } catch { $nullFocus++ }
    }
    $distinct = ($names | Select-Object -Unique).Count
    return [pscustomobject]@{
        Ok = ($outside -eq 0 -and $unnamed -eq 0 -and $nullFocus -eq 0 -and $distinct -ge 2)
        Outside = $outside; Unnamed = $unnamed; NullFocus = $nullFocus
        Distinct = $distinct; Names = (($names | Select-Object -Unique) -join ' > ')
    }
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
    [void][ToolboxKeyboardWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][ToolboxKeyboardWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][ToolboxKeyboardWin32]::SetForegroundWindow($hwnd)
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

        foreach ($tool in $tools) {
            $panel = $null
            try {
                if (-not (Click-Tool $win $tool.Title)) {
                    Add-Row "$($tool.Title) idle" $theme $false $proc 'tool button not found'
                    Add-Row "$($tool.Title) keyboard" $theme $false $proc 'tool button not found'
                    continue
                }
                $pattern = '^' + [regex]::Escape($tool.Window) + '$|^FPM - ' + [regex]::Escape($tool.Window) + '$'
                $panel = Find-Window -ProcessId $proc.Id -Pattern $pattern -TimeoutSeconds 12
                if (-not $panel) {
                    Add-Row "$($tool.Title) idle" $theme $false $proc 'panel window did not open'
                    Add-Row "$($tool.Title) keyboard" $theme $false $proc 'panel window did not open'
                    continue
                }
                Start-Sleep -Milliseconds 350

                # Idle / empty state: the panel opens with its prompt and no fake data.
                $idle = Find-TextMatch $panel $tool.Idle
                Add-Row "$($tool.Title) idle" $theme ([bool]$idle) $proc "status='$idle'"

                # Empty result on open for the tools that have an editable result box.
                if ($tool.Title -eq 'Text cleaner') {
                    $out = Find-ByName $panel 'Cleaned text'
                    $val = ''
                    if ($out) {
                        $vp = $null
                        if ($out.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { $val = $vp.Current.Value }
                    }
                    Add-Row 'Text cleaner empty output' $theme ([bool]$out -and $val -eq '') $proc "output='$val'"
                }
                if ($tool.Title -eq 'Focus timer') {
                    # Default minutes is 25, so the idle timer shows 25:00.
                    $remain = Find-TextMatch $panel '^25:00$'
                    Add-Row 'Focus timer initial time' $theme ([bool]$remain) $proc "remaining='$remain' (expected '25:00' with default 25 minutes)"
                }

                $panelHandle = [int]$panel.Current.NativeWindowHandle
                $tab = Test-TabTraversal $panel $panelHandle $proc.Id
                Add-Row "$($tool.Title) keyboard" $theme $tab.Ok $proc "outside=$($tab.Outside);unnamed=$($tab.Unnamed);nullFocus=$($tab.NullFocus);distinct=$($tab.Distinct);order=$($tab.Names)"
            } catch {
                Add-Row "$($tool.Title) idle" $theme $false $proc $_.Exception.Message
                Add-Row "$($tool.Title) keyboard" $theme $false $proc $_.Exception.Message
            } finally {
                if ($panel) {
                    $wp = $null
                    if ($panel.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                    Start-Sleep -Milliseconds 350
                }
            }
        }
    } catch {
        Write-Output "ERROR ToolboxKeyboardEmpty $theme $($_.Exception.Message)"
        $rows.Add("ToolboxKeyboardEmpty,$theme,FAIL,0,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox keyboard and idle audit to $outPath"
