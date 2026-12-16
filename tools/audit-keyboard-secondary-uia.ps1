# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Tab order in the Health check and Deep cleanup windows and the
    Command Palette / Help sheet, in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-keyboard-secondary-uia.csv',
    [int]$MaxSteps = 20
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class KeyboardSecondaryWin32 {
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
    $handle = [KeyboardSecondaryWin32]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { return $false }
    $owner = 0
    [void][KeyboardSecondaryWin32]::GetWindowThreadProcessId($handle, [ref]$owner)
    return $owner -eq $ProcessId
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
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Invoke-TabWalk($Root, [int]$ProcessId, [IntPtr]$Handle, [int]$Steps) {
    try { $Root.SetFocus() } catch { }
    [void][KeyboardSecondaryWin32]::ShowWindow($Handle, 9)
    for ($attempt = 0; $attempt -lt 20 -and -not (Test-Foreground $ProcessId); $attempt++) {
        [void][KeyboardSecondaryWin32]::SetForegroundWindow($Handle)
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
$rows.Add('Surface,Theme,State,TabSteps,FocusStayedInside,NullFocused,Result,Note')

function Add-Row([string]$surface, [string]$theme, [string]$state, $walk, [string]$note = '') {
    $line = "$surface,$theme,$state,$($walk.Steps),$($walk.Inside),$($walk.Null),$(if ($walk.Inside) { 'PASS' } else { 'FAIL' }),$note"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][KeyboardSecondaryWin32]::SetCursorPos(400, 10)

    # --- Health check: running then result ---
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--health-smoke' -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Health check' -TimeoutSeconds 30
        if (-not $win) { throw "Health check window did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardSecondaryWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 600
        $running = Invoke-TabWalk $win $proc.Id $hwnd $MaxSteps
        Add-Row 'HealthCheck' $theme 'running' $running
        Start-Sleep -Milliseconds 4200
        $result = Invoke-TabWalk $win $proc.Id $hwnd $MaxSteps
        Add-Row 'HealthCheck' $theme 'result' $result
    } catch {
        Write-Output "ERROR HealthCheck $theme $($_.Exception.Message)"
        $rows.Add("HealthCheck,$theme,ERROR,,,,,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }

    # --- Deep cleanup ---
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--cleanup-smoke' -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Deep cleanup' -TimeoutSeconds 30
        if (-not $win) { throw "Deep cleanup window did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardSecondaryWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 1200
        $walk = Invoke-TabWalk $win $proc.Id $hwnd $MaxSteps
        Add-Row 'DeepCleanup' $theme 'ready' $walk
    } catch {
        Write-Output "ERROR DeepCleanup $theme $($_.Exception.Message)"
        $rows.Add("DeepCleanup,$theme,ERROR,,,,,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }

    # --- Command Palette and Help sheet in the main window ---
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardSecondaryWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        Start-Sleep -Milliseconds 400
        $homeNav = Find-ByName $win 'Home'
        if ($homeNav) { try { $homeNav.SetFocus() } catch { } }
        [void][KeyboardSecondaryWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 200
        [System.Windows.Forms.SendKeys]::SendWait('^k')
        Start-Sleep -Milliseconds 500
        $palette = Find-ByName $win 'Search commands'
        if (-not $palette) { $palette = $win }
        $walk = Invoke-TabWalk $win $proc.Id $hwnd 8
        Add-Row 'CommandPalette' $theme 'open' $walk
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 400
        try { $homeNav = Find-ByName $win 'Home'; if ($homeNav) { $homeNav.SetFocus() } } catch { }
        [void][KeyboardSecondaryWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 200
        [System.Windows.Forms.SendKeys]::SendWait('^/')
        Start-Sleep -Milliseconds 500
        $walkHelp = Invoke-TabWalk $win $proc.Id $hwnd 8
        Add-Row 'HelpSheet' $theme 'open' $walkHelp
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Milliseconds 300
    } catch {
        Write-Output "ERROR PaletteHelp $theme $($_.Exception.Message)"
        $rows.Add("PaletteHelp,$theme,ERROR,,,,,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved secondary keyboard audit to $outPath"
