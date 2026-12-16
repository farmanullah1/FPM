# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Tab order in all 11 pop-out windows, in Light and Dark.
    Opens each pop-out from the Command Palette, walks Tab inside it, then closes it.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-keyboard-popouts-uia.csv',
    [int]$MaxSteps = 10
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class KeyboardPopoutsWin32 {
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

$popouts = @(
    @{ Command = 'Open Health score window'; Title = 'FPM - Health score' },
    @{ Command = 'Open Tips window'; Title = 'FPM - Tips' },
    @{ Command = 'Open Growth watch window'; Title = 'FPM - Growth watch' },
    @{ Command = 'Open Disk analysis window'; Title = 'FPM - Disk analysis' },
    @{ Command = 'Open Process window'; Title = 'FPM - Process' },
    @{ Command = 'Open Startup window'; Title = 'FPM - Startup' },
    @{ Command = 'Open Troubleshoot window'; Title = 'FPM - Troubleshoot' },
    @{ Command = 'Open Files window'; Title = 'FPM - Files' },
    @{ Command = 'Open Downloads window'; Title = 'FPM - Downloads' },
    @{ Command = 'Open Deep uninstall window'; Title = 'FPM - Deep uninstall' },
    @{ Command = 'Open App updates window'; Title = 'FPM - App updates' }
)

function Test-Foreground([int]$ProcessId) {
    $handle = [KeyboardPopoutsWin32]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { return $false }
    $owner = 0
    [void][KeyboardPopoutsWin32]::GetWindowThreadProcessId($handle, [ref]$owner)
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

function Find-ById($Window, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Invoke-TabWalk($Root, [int]$ProcessId, [IntPtr]$Handle, [int]$Steps) {
    try { $Root.SetFocus() } catch { }
    [void][KeyboardPopoutsWin32]::ShowWindow($Handle, 9)
    for ($attempt = 0; $attempt -lt 20 -and -not (Test-Foreground $ProcessId); $attempt++) {
        [void][KeyboardPopoutsWin32]::SetForegroundWindow($Handle)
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

function Exit-App([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 600
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,TabSteps,FocusStayedInside,NullFocused,Result,Note')

function Add-Row([string]$surface, [string]$theme, $walk) {
    $line = "$surface,$theme,$($walk.Steps),$($walk.Inside),$($walk.Null),$(if ($walk.Inside) { 'PASS' } else { 'FAIL' }),"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        [void][KeyboardPopoutsWin32]::SetCursorPos(400, 10)
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][KeyboardPopoutsWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        foreach ($entry in $popouts) {
            $pop = $null
            try {
                [void][KeyboardPopoutsWin32]::SetCursorPos(400, 10)
                [void][KeyboardPopoutsWin32]::SetForegroundWindow($hwnd)
                $homeNav = Find-ByName $win 'Home'
                if ($homeNav) { try { $homeNav.SetFocus() } catch { } } else { try { $win.SetFocus() } catch { } }
                Start-Sleep -Milliseconds 350
                [System.Windows.Forms.SendKeys]::SendWait('^k')
                $query = $null
                for ($try = 0; $try -lt 8 -and -not $query; $try++) {
                    Start-Sleep -Milliseconds 250
                    $query = Find-ById $win 'PaletteQuery'
                    if (-not $query -and $try -eq 3) {
                        [void][KeyboardPopoutsWin32]::SetForegroundWindow($hwnd)
                        if ($homeNav) { try { $homeNav.SetFocus() } catch { } }
                        [System.Windows.Forms.SendKeys]::SendWait('^k')
                    }
                }
                if (-not $query) { throw "Palette query not found" }
                $vp = $null
                if (-not $query.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vp)) { throw "Palette query has no ValuePattern" }
                $vp.SetValue($entry.Command)
                Start-Sleep -Milliseconds 280
                $query.SetFocus()
                Start-Sleep -Milliseconds 120
                [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
                $pop = Find-Window -ProcessId $proc.Id -Title $entry.Title -TimeoutSeconds 12
                if (-not $pop) { throw "Window '$($entry.Title)' did not open" }
                Start-Sleep -Milliseconds 500
                $phwnd = [IntPtr]$pop.Current.NativeWindowHandle
                [void][KeyboardPopoutsWin32]::SetWindowPos($phwnd, [IntPtr]::Zero, 60, 40, 1280, 900, 0x0040)
                Start-Sleep -Milliseconds 350
                $walk = Invoke-TabWalk $pop $proc.Id $phwnd $MaxSteps
                Add-Row "PopOut/$($entry.Title -replace '^FPM - ','')" $theme $walk
            } catch {
                Write-Output "ERROR popout $($entry.Title) $theme $($_.Exception.Message)"
                $rows.Add("PopOut/$($entry.Title -replace '^FPM - ',''),$theme,ERROR,,,,$($_.Exception.Message)")
            } finally {
                if ($pop) {
                    $wp = $null
                    if ($pop.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                    Start-Sleep -Milliseconds 450
                }
            }
        }
    } catch {
        Write-Output "ERROR popouts $theme $($_.Exception.Message)"
        $rows.Add("PopOuts,$theme,ERROR,,,,$($_.Exception.Message)")
    } finally {
        if ($proc) { Exit-App $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved popout keyboard audit to $outPath"
