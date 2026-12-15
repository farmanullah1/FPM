# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: opt-in Debloat page. Verifies the nav item is hidden before opt-in,
    turns both debloat features on in Settings -> Features, audits the Debloat page and
    its tabs at 360/460/640/1280 in Light and Dark, then restores both toggles to off.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-debloat-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DebloatAuditWin32 {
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

$widths = @(360, 460, 640, 1280)
$heights = @{ 360 = 760; 460 = 760; 640 = 800; 1280 = 900 }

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

function Measure-Window($Window, [int]$ProcessId) {
    $winRect = $Window.Current.BoundingRectangle
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0; $out = 0
    $unnamedList = New-Object System.Collections.Generic.List[string]
    $outList = New-Object System.Collections.Generic.List[string]
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) {
                    $unnamed++
                    $unnamedList.Add("$($c.ControlType.ProgrammaticName)/$($c.ClassName)/id=$($c.AutomationId)")
                }
                $r = $c.BoundingRectangle
                if ($r.Width -gt 0 -and ($r.Left -lt ($winRect.Left - 1) -or $r.Right -gt ($winRect.Right + 1))) {
                    $out++
                    $parentName = ''
                    try {
                        $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
                        $p = $walker.GetParent($el)
                        if ($p) {
                            $parentName = $p.Current.Name
                            $pr = $p.Current.BoundingRectangle
                            $parentName += " L=$([int]$pr.Left),R=$([int]$pr.Right)"
                        }
                    } catch { }
                    $outList.Add("$($c.ControlType.ProgrammaticName):'$($c.Name)':parent='$parentName':L=$([int]$r.Left),R=$([int]$r.Right),winW=$([int]$winRect.Width)")
                }
            }
        } catch { }
    }
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; FocusInside = $focusInside; OutOfBounds = $out
        UnnamedDetails = ($unnamedList -join ' | '); OutsideDetails = ($outList -join ' | ') }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,TotalElements,Focusable,UnnamedFocusable,FocusInsideApp,FocusablesOutsideWindow,Responsive,Note')

function Add-Row([string]$surface, [string]$theme, [string]$width, $m, [bool]$alive, [string]$note = '') {
    $responsive = if ($alive) { 'yes' } else { 'no' }
    $line = "$surface,$theme,$width,$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.FocusInside),$($m.OutOfBounds),$responsive,$note"
    $rows.Add($line); Write-Output $line
    if ($m.Unnamed -gt 0) { Write-Output "DETAIL unnamed $surface $theme $width : $($m.UnnamedDetails)" }
    if ($m.OutOfBounds -gt 0) { Write-Output "DETAIL outside $surface $theme $width : $($m.OutsideDetails)" }
}

foreach ($theme in @('Light', 'Dark')) {
    [void][DebloatAuditWin32]::SetCursorPos(400, 10)
    $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
    try {
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV'
        if (-not $win) { throw "FPM DEV did not appear for $theme" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][DebloatAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][DebloatAuditWin32]::SetForegroundWindow($hwnd)
        [void](Select-Nav $win 'Home')
        Start-Sleep -Milliseconds 500

        $hidden = if (Find-ByName $win 'Debloat') { 'no' } else { 'yes' }
        $hiddenRow = "DebloatHiddenBeforeOptIn,$theme,1280,,,,,,$(if (-not $proc.HasExited) { 'yes' } else { 'no' }),hidden=$hidden"
        $rows.Add($hiddenRow); Write-Output $hiddenRow

        $features = $null
        for ($try = 0; $try -lt 6 -and -not $features; $try++) {
            [void](Select-Nav $win 'Settings')
            Start-Sleep -Milliseconds 700
            $allExpanders = @(Get-Expanders $win)
            if ($allExpanders.Count -eq 0) {
                [void][DebloatAuditWin32]::SetForegroundWindow($hwnd)
                [System.Windows.Forms.SendKeys]::SendWait('^,')
                Start-Sleep -Milliseconds 900
                $allExpanders = @(Get-Expanders $win)
            }
            $features = $allExpanders | Where-Object { $_.Current.Name -match 'Features' } | Select-Object -First 1
        }
        if (-not $features) { throw "Features expander not found for $theme" }
        try {
            $ep = $features.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
            if ($ep.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) { $ep.Expand(); Start-Sleep -Milliseconds 350 }
        } catch { }
        Set-Feature $win 'Windows debloat' 'Turn on Windows debloat' $true
        Set-Feature $win 'Android debloat' 'Turn on Android debloat' $true
        Start-Sleep -Milliseconds 500

        $selected = $false
        for ($try = 0; $try -lt 5 -and -not $selected; $try++) {
            $selected = Select-Nav $win 'Debloat'
            if (-not $selected) { Start-Sleep -Milliseconds 400 }
        }
        if (-not $selected) { throw "Debloat nav item not found after opt-in ($theme)" }
        Start-Sleep -Milliseconds 700
        if (-not (Find-ByName $win 'Windows Debloat')) { throw "Debloat page did not open after selecting the nav item ($theme)" }

        foreach ($width in $widths) {
            [void][DebloatAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, $width, $heights[$width], 0x0040)
            Start-Sleep -Milliseconds 350
            $m = Measure-Window $win $proc.Id
            Add-Row 'DebloatWindowsTab' $theme "$width" $m (-not $proc.HasExited)
        }

        [void][DebloatAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 300
        foreach ($tab in @('Windows tab','Apps tab','Android tab')) {
            $ok = Select-ByName $win $tab
            Start-Sleep -Milliseconds 350
            $m = Measure-Window $win $proc.Id
            Add-Row "DebloatPage-$($tab -replace ' ','')" $theme '1280' $m (-not $proc.HasExited) "selected=$ok"
        }

        # Restore the opt-in toggles to off so the dev profile stays hidden by default.
        $features = $null
        $lastNav = 'not-tried'; $lastExpanders = -1
        for ($try = 0; $try -lt 6 -and -not $features; $try++) {
            $navOk = Select-Nav $win 'Settings'
            if (-not $navOk) { $navOk = Select-ByName $win 'Settings' }
            $lastNav = "$navOk"
            Start-Sleep -Milliseconds 800
            $allExpanders = @(Get-Expanders $win)
            if ($allExpanders.Count -eq 0) {
                [void][DebloatAuditWin32]::SetForegroundWindow($hwnd)
                [System.Windows.Forms.SendKeys]::SendWait('^,')
                Start-Sleep -Milliseconds 900
                $allExpanders = @(Get-Expanders $win)
            }
            $lastExpanders = $allExpanders.Count
            $features = $allExpanders | Where-Object { $_.Current.Name -match 'Features' } | Select-Object -First 1
        }
        if (-not $features) { throw "Features expander not found during restore ($theme) nav=$lastNav expanders=$lastExpanders" }
        try {
            $ep = $features.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
            if ($ep.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) { $ep.Expand(); Start-Sleep -Milliseconds 350 }
        } catch { }
        Set-Feature $win 'Windows debloat' '' $false
        Set-Feature $win 'Android debloat' '' $false
        Start-Sleep -Milliseconds 300
    } catch {
        Write-Output "ERROR $theme $($_.Exception.Message)"
        $rows.Add("Error,$theme,ERROR,$($_.Exception.Message)")
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 500
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved debloat audit to $outPath"
