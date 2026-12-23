# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-07 keyboard audit for the FPM Rust shell, in Light and Dark:
    tab order, Ctrl+K palette (filter, no-results, arrows, Enter, Esc), Ctrl+/ shortcuts sheet,
    Ctrl+, Settings, Ctrl+1..7 routes (Windows extras hidden), Alt+Left/Right history, F1 help,
    F5 refresh, and overlay tab walks.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r1-07-shell-keyboard-uia.csv',
    [int]$Height = 720
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellKeysWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int command);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[void][ShellKeysWin32]::SetProcessDPIAware()

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Check,Result,Detail')
$failed = 0

function Add-Row([string]$theme, [string]$check, [bool]$ok, [string]$detail) {
    $res = if ($ok) { 'PASS' } else { 'FAIL' }
    if (-not $ok) { $script:failed++ }
    $line = "$theme,$check,$res,$detail"
    $script:rows.Add($line)
    Write-Output $line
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

function Find-ById($Window, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-Control($Window, [string]$Name, [string]$TypeName) {
    $type = [System.Windows.Automation.ControlType]::$TypeName
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Test-Foreground([int]$ProcessId) {
    $handle = [ShellKeysWin32]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { return $false }
    $owner = 0
    [void][ShellKeysWin32]::GetWindowThreadProcessId($handle, [ref]$owner)
    return $owner -eq $ProcessId
}

function Focus-Window($Window, [int]$ProcessId, [IntPtr]$Handle) {
    try { $Window.SetFocus() } catch { }
    for ($attempt = 0; $attempt -lt 25 -and -not (Test-Foreground $ProcessId); $attempt++) {
        [void][ShellKeysWin32]::SetForegroundWindow($Handle)
        Start-Sleep -Milliseconds 100
    }
    if (-not (Test-Foreground $ProcessId)) { return $false }
    # Click a non-interactive part of the page header so the WebView owns keyboard focus.
    $rect = New-Object ShellKeysWin32+RECT
    if ([ShellKeysWin32]::GetWindowRect($Handle, [ref]$rect)) {
        $clickX = $rect.Left + 300
        $clickY = $rect.Top + 110
        [void][ShellKeysWin32]::SetCursorPos($clickX, $clickY)
        Start-Sleep -Milliseconds 60
        [ShellKeysWin32]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
        [ShellKeysWin32]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
        [void][ShellKeysWin32]::SetCursorPos(4, 4)
        Start-Sleep -Milliseconds 120
    }
    return $true
}

function Send-Key([string]$Keys, [int]$WaitMs = 350) {
    [System.Windows.Forms.SendKeys]::SendWait($Keys)
    Start-Sleep -Milliseconds $WaitMs
}

function Find-TextPrefix($Window, [string]$Prefix) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -like ($Prefix + '*')) { return $el }
        } catch { }
    }
    return $null
}

function Get-PageTitle($Window) {
    $el = Find-ById $Window 'page-title'
    if (-not $el) { return '' }
    return $el.Current.Name
}

function Wait-PageTitle($Window, [string]$Expected, [int]$TimeoutMs = 2500) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        if ((Get-PageTitle $Window) -eq $Expected) { return $true }
        Start-Sleep -Milliseconds 120
    }
    return ((Get-PageTitle $Window) -eq $Expected)
}

function Set-Query($Window, [string]$Value) {
    $box = Find-ById $Window 'PaletteQuery'
    if (-not $box) { return $false }
    $vp = $null
    if (-not $box.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { return $false }
    $vp.SetValue($Value)
    Start-Sleep -Milliseconds 350
    return $true
}

function Palette-Open($Window) {
    $box = Find-ById $Window 'PaletteQuery'
    return ($box -and -not $box.Current.IsOffscreen)
}

function Invoke-TabWalk($Window, [int]$ProcessId, [IntPtr]$Handle, [int]$Steps = 12) {
    if (-not (Focus-Window $Window $ProcessId $Handle)) {
        return [pscustomobject]@{ Steps = 0; Inside = $false; Escaped = 'no-foreground'; Null = 0 }
    }
    $nullFocus = 0
    $escaped = ''
    $stepsDone = 0
    for ($step = 1; $step -le $Steps; $step++) {
        if (-not (Test-Foreground $ProcessId)) { $escaped = "step$step-foreground"; break }
        Send-Key '{TAB}' 60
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

function Get-VisibleUnnamedFocusables($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    $count = 0
    $names = New-Object System.Collections.Generic.List[string]
    foreach ($el in $all) {
        try {
            $cur = $el.Current
            if ($cur.IsKeyboardFocusable -and [string]::IsNullOrWhiteSpace($cur.Name)) {
                $b = $cur.BoundingRectangle
                if (-not [double]::IsNaN($b.Width) -and -not [double]::IsNaN($b.Height) -and
                    $b.Width -gt 0 -and $b.Height -gt 0) {
                    $count++
                    $names.Add($cur.ClassName)
                }
            }
        } catch { }
    }
    return [pscustomobject]@{ Count = $count; Names = ($names -join ';') }
}

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM' -TimeoutSeconds 30
        if (-not $win) { throw "Shell window FPM not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        $scale = [ShellKeysWin32]::GetDpiForWindow($hwnd) / 96.0
        if ($scale -le 0) { $scale = 1.0 }
        [void][ShellKeysWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 30,
            [int][math]::Round(1280 * $scale), [int][math]::Round($Height * $scale), 0x0040)
        [void][ShellKeysWin32]::ShowWindow($hwnd, 9)
        Start-Sleep -Milliseconds 900
        [void](Focus-Window $win $proc.Id $hwnd)

        $themeBtn = Find-Control $win $theme 'Button'
        if ($themeBtn) {
            $tp = $null
            if ($themeBtn.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
                $tp.Toggle()
                Start-Sleep -Milliseconds 400
            }
        }

        # 1. Tab walk in the default page.
        $walk = Invoke-TabWalk $win $proc.Id $hwnd 16
        Add-Row $theme 'TabWalkMain' $walk.Inside "steps=$($walk.Steps);escaped=$($walk.Escaped);null=$($walk.Null)"
        $unnamed = Get-VisibleUnnamedFocusables $win
        Add-Row $theme 'UnnamedFocusables' ($unnamed.Count -eq 0) "count=$($unnamed.Count);$($unnamed.Names)"

        # 2. Ctrl+K opens the palette with focus in the search box.
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^k' 450
        $open = Palette-Open $win
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusId = if ($focused) { $focused.Current.AutomationId } else { '' }
        $focusName = if ($focused) { $focused.Current.Name } else { '' }
        $focusOk = ($focusId -eq 'PaletteQuery') -or ($focusName -like 'Navigate to *') -or ($focusId -like 'palette-option-*')
        Add-Row $theme 'CtrlK_Open' ($open -and $focusOk) "open=$open;focusId=$focusId;focus=$focusName"

        # 3. Filter finds a known command.
        $set = Set-Query $win 'stor'
        $match = Find-ByName $win 'Navigate to Storage'
        $other = Find-ByName $win 'Navigate to Home'
        Add-Row $theme 'Palette_Filter' ($set -and [bool]$match -and -not $other) "set=$set;match=$([bool]$match);home=$([bool]$other)"

        # 4. No-results state.
        $set = Set-Query $win 'zzzz-no-such-command'
        $empty = Find-ByName $win 'No command matches this search'
        $stale = Find-ByName $win 'Navigate to Home'
        $emptyOk = ($set -and [bool]$empty -and -not $empty.Current.IsOffscreen -and -not $stale)
        Add-Row $theme 'Palette_NoResults' $emptyOk "set=$set;empty=$([bool]$empty);visible=$(if ($empty) { -not $empty.Current.IsOffscreen } else { $false });stale=$([bool]$stale)"

        # 5. Esc closes the palette.
        Send-Key '{ESC}' 400
        $closed = -not (Palette-Open $win)
        Add-Row $theme 'Palette_Escape' ($closed -and -not $proc.HasExited) "closed=$closed;alive=$(-not $proc.HasExited)"

        # 6. Reopen, filter, press Enter to run the selected command.
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^k' 450
        $set = Set-Query $win 'storage'
        Send-Key '{DOWN}' 200
        Send-Key '{UP}' 200
        Send-Key '{ENTER}' 550
        $navOk = Wait-PageTitle $win 'Storage'
        $closedAfter = -not (Palette-Open $win)
        Add-Row $theme 'Palette_ArrowEnter' ($set -and $navOk -and $closedAfter) "page=$(Get-PageTitle $win);closed=$closedAfter"

        # 7. Ctrl+/ opens the shortcuts sheet; Esc closes it.
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^/' 450
        $rowName = 'Ctrl + K, Open the command palette'
        $shortcutRow = Find-ByName $win $rowName
        $shortcutsTitle = Find-ById $win 'shortcuts-title'
        $sheetOk = ([bool]$shortcutRow -and [bool]$shortcutsTitle)
        Send-Key '{ESC}' 400
        $keysGone = -not (Find-ByName $win $rowName)
        Add-Row $theme 'CtrlSlash_Shortcuts' ($sheetOk -and $keysGone) "open=$sheetOk;escClosed=$keysGone"

        # 8. Ctrl+, opens Settings.
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^,' 450
        $settingsOk = Wait-PageTitle $win 'Settings'
        Add-Row $theme 'CtrlComma_Settings' $settingsOk "page=$(Get-PageTitle $win)"

        # 9. Ctrl+1..6 routes; Ctrl+7 stays put while Windows extras is hidden.
        Send-Key '^1' 350
        $homeOk = Wait-PageTitle $win 'Home'
        Add-Row $theme 'Ctrl1_Home' $homeOk "page=$(Get-PageTitle $win)"
        Send-Key '^2' 350
        $processOk = Wait-PageTitle $win 'Process'
        Add-Row $theme 'Ctrl2_MemoryAlias' $processOk "page=$(Get-PageTitle $win)"
        Send-Key '^7' 350
        $hiddenOk = ((Get-PageTitle $win) -eq 'Process') -and -not (Find-ByName $win 'Windows extras')
        Add-Row $theme 'Ctrl7_HiddenDebloat' $hiddenOk "page=$(Get-PageTitle $win);debloatRail=$([bool](Find-ByName $win 'Windows extras'))"
        Send-Key '^6' 350
        $toolboxOk = Wait-PageTitle $win 'Toolbox'
        Add-Row $theme 'Ctrl6_Toolbox' $toolboxOk "page=$(Get-PageTitle $win)"

        # 10. Alt+Left / Alt+Right move through history.
        Send-Key '%{LEFT}' 450
        $backOk = Wait-PageTitle $win 'Process'
        Send-Key '%{RIGHT}' 450
        $fwdOk = Wait-PageTitle $win 'Toolbox'
        Add-Row $theme 'AltLeftRight_History' ($backOk -and $fwdOk) "back=$(Get-PageTitle $win);backOk=$backOk;fwdOk=$fwdOk"

        # 11. F1 opens help for the current page; Esc closes it.
        Send-Key '{F1}' 450
        $helpSummary = Find-ByName $win 'Local utilities, the AI tool grid and the desktop-toolbar controls.'
        $helpOk = [bool]$helpSummary
        Send-Key '{ESC}' 400
        $helpGone = -not (Find-ByName $win 'Local utilities, the AI tool grid and the desktop-toolbar controls.')
        Add-Row $theme 'F1_Help' ($helpOk -and $helpGone) "open=$helpOk;escClosed=$helpGone"

        # 12. F5 refreshes the current page without reloading it.
        Send-Key '{F5}' 450
        $statusEl = Find-ById $win 'page-status'
        $statusText = if ($statusEl) { $statusEl.Current.Name } else { '' }
        if ($statusText -notlike 'Last refresh:*') {
            $textEl = Find-TextPrefix $win 'Last refresh:'
            if ($textEl) { $statusText = $textEl.Current.Name }
        }
        $refreshOk = ($statusText -like 'Last refresh:*') -and ((Get-PageTitle $win) -eq 'Toolbox')
        Add-Row $theme 'F5_Refresh' $refreshOk "status=$statusText;page=$(Get-PageTitle $win)"

        # 13. Tab walks stay inside the window with the palette and shortcuts sheet open.
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^k' 450
        $walkOpen = Invoke-TabWalk $win $proc.Id $hwnd 8
        Add-Row $theme 'TabWalkPalette' $walkOpen.Inside "steps=$($walkOpen.Steps);escaped=$($walkOpen.Escaped);null=$($walkOpen.Null)"
        Send-Key '{ESC}' 350
        [void](Focus-Window $win $proc.Id $hwnd)
        Send-Key '^/' 450
        $walkSheet = Invoke-TabWalk $win $proc.Id $hwnd 8
        Add-Row $theme 'TabWalkShortcuts' $walkSheet.Inside "steps=$($walkSheet.Steps);escaped=$($walkSheet.Escaped);null=$($walkSheet.Null)"
        Send-Key '{ESC}' 350

        # 14. Close the window with the title-bar Close button.
        $closeEl = Find-Control $win 'Close' 'Button'
        $pat = $null
        if ($closeEl -and $closeEl.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
            $pat.Invoke()
        }
        $deadline = (Get-Date).AddSeconds(4)
        while (-not $proc.HasExited -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 150 }
        Add-Row $theme 'CloseWindow' $proc.HasExited "exited=$($proc.HasExited)"
    } catch {
        Add-Row $theme 'Exception' $false $_.Exception.Message
    } finally {
        if ($proc -and -not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved shell keyboard audit to $outPath (failed=$failed)"
if ($failed -gt 0) { exit 1 }
