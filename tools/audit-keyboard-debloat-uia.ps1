# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Tab order on the opt-in Debloat page tabs in Light and Dark.
    Enables both debloat features in Settings -> Features, selects the Debloat page,
    walks Tab on Windows, Apps and Android tabs, then restores both toggles to off.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-keyboard-debloat-uia.csv',
    [int]$MaxSteps = 20
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class KeyboardDebloatWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int command);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

function Test-Foreground([int]$ProcessId) {
    $handle = [KeyboardDebloatWin32]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { return $false }
    $owner = 0
    [void][KeyboardDebloatWin32]::GetWindowThreadProcessId($handle, [ref]$owner)
    return $owner -eq $ProcessId
}

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Select-Nav($Window, [string]$Name) {
    foreach ($id in @('PrimaryNav','SettingsNav')) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $id)
        $nav = $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
        if (-not $nav) { continue }
        $nameCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
        foreach ($item in $nav.FindAll([System.Windows.Automation.TreeScope]::Descendants, $nameCond)) {
            $pat = $null
            if ($item.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
                $pat.Select(); return $true
            }
        }
    }
    return $false
}

function Select-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
    }
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Get-Expanders($Window) {
    $list = New-Object System.Collections.Generic.List[object]
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
        try {
            $pat = $null
            if ($el.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat) -and
                $el.Current.ControlType.ProgrammaticName -eq 'ControlType.Group') { $list.Add($el) }
        } catch { }
    }
    return $list
}

function Set-Feature($Window, [string]$Label, [string]$TurnOnName, [bool]$On) {
    $box = Find-ByName $Window $Label
    if (-not $box) { throw "Checkbox '$Label' not found" }
    $tp = $null
    if (-not $box.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) { throw "No TogglePattern on '$Label'" }
    $isOn = $tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On
    if ($isOn -ne $On) {
        $tp.Toggle()
        Start-Sleep -Milliseconds 350
    }
    if ($On) {
        $button = Find-ByName $Window $TurnOnName
        if ($button) {
            $ip = $null
            if ($button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke() }
            Start-Sleep -Milliseconds 700
        }
    }
}

function Open-Features($Window, [int]$ProcessId, [IntPtr]$Handle) {
    $features = $null
    for ($try = 0; $try -lt 6 -and -not $features; $try++) {
        $navOk = Select-Nav $Window 'Settings'
        if (-not $navOk) { $navOk = Select-ByName $Window 'Settings' }
        Start-Sleep -Milliseconds 800
        $allExpanders = @(Get-Expanders $Window)
        if ($allExpanders.Count -eq 0) {
            [void][KeyboardDebloatWin32]::SetForegroundWindow($Handle)
            [System.Windows.Forms.SendKeys]::SendWait('^,')
            Start-Sleep -Milliseconds 900
            $allExpanders = @(Get-Expanders $Window)
        }
        $features = $allExpanders | Where-Object { $_.Current.Name -match 'Features' } | Select-Object -First 1
    }
    if (-not $features) { throw 'Features expander not found' }
    try {
        $ep = $features.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($ep.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) {
            $ep.Expand(); Start-Sleep -Milliseconds 350
        }
    } catch { }
    return $features
}

function Invoke-TabWalk($Root, [int]$ProcessId, [IntPtr]$Handle, [int]$Steps) {
    try { $Root.SetFocus() } catch { }
    [void][KeyboardDebloatWin32]::ShowWindow($Handle, 9)
    for ($attempt = 0; $attempt -lt 20 -and -not (Test-Foreground $ProcessId); $attempt++) {
        [void][KeyboardDebloatWin32]::SetForegroundWindow($Handle)
        Start-Sleep -Milliseconds 100
    }
    if (-not (Test-Foreground $ProcessId)) {
        return [pscustomobject]@{ Steps = 0; Inside = $false; Escaped = 'no-foreground'; Null = 0 }
    }
    $nullFocus = 0
    $escaped = ''
    $stepsDone = 0
    for ($step = 1; $step -le $Steps; $step++) {
        if (-not (Test-Foreground $ProcessId)) { $escaped = "step$step-foreground"; break }
        [System.Windows.Forms.SendKeys]::SendWait('{TAB}')
        Start-Sleep -Milliseconds 55
        $stepsDone = $step
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        if (-not $focused) { $nullFocus++; continue }
        $cursor = $focused
        $inside = $false
        for ($depth = 0; $depth -lt 40 -and $cursor; $depth++) {
            if ($cursor.Equals($Root)) { $inside = $true; break }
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

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,TabSteps,FocusStayedInside,NullFocused,Result,Note')

function Add-Row([string]$surface, [string]$theme, $walk, [string]$note = '') {
    $line = "$surface,$theme,$($walk.Steps),$($walk.Inside),$($walk.Null),$(if ($walk.Inside) { 'PASS' } else { 'FAIL' }),$note"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][KeyboardDebloatWin32]::SetCursorPos(400, 10)
    $proc = $null
    $win = $null
    $hwnd = [IntPtr]::Zero
    $toggled = $false
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV'
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardDebloatWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][KeyboardDebloatWin32]::SetForegroundWindow($hwnd)
        [void](Select-Nav $win 'Home')
        Start-Sleep -Milliseconds 400

        $null = Open-Features $win $proc.Id $hwnd
        Set-Feature $win 'Windows debloat' 'Turn on Windows debloat' $true
        $toggled = $true
        Set-Feature $win 'Android debloat' 'Turn on Android debloat' $true
        Start-Sleep -Milliseconds 500

        $selected = $false
        for ($try = 0; $try -lt 5 -and -not $selected; $try++) {
            $selected = Select-Nav $win 'Debloat'
            if (-not $selected) { Start-Sleep -Milliseconds 400 }
        }
        if (-not $selected) { throw "Debloat nav item not found after opt-in ($theme)" }
        Start-Sleep -Milliseconds 700
        if (-not (Find-ByName $win 'Windows Debloat')) { throw "Debloat page did not open ($theme)" }

        foreach ($tab in @('Windows tab','Apps tab','Android tab')) {
            $null = Select-ByName $win $tab
            Start-Sleep -Milliseconds 400
            $walk = Invoke-TabWalk $win $proc.Id $hwnd $MaxSteps
            Add-Row "DebloatPage-$($tab -replace ' ','')" $theme $walk
        }
    } catch {
        Write-Output "ERROR DebloatKeyboard $theme $($_.Exception.Message)"
        $rows.Add("DebloatPage,$theme,ERROR,,,,,$($_.Exception.Message)")
    } finally {
        if ($win -and $proc -and -not $proc.HasExited) {
            try {
                $null = Open-Features $win $proc.Id $hwnd
                Set-Feature $win 'Windows debloat' '' $false
                Set-Feature $win 'Android debloat' '' $false
                Start-Sleep -Milliseconds 300
            } catch {
                Write-Output "WARN restore failed $theme $($_.Exception.Message)"
            }
        }
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved debloat keyboard audit to $outPath"
