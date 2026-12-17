# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Text cleaner panel options (Lower case, Title Case) and
    Copy result in Light and Dark. Leaves the clipboard holding the last result.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-text-cleaner-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class TextCleanerWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr state);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extraInfo);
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

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 35) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [TextCleanerWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Click-Tool($Window, [string]$Title) {
    $list = Find-ByName $Window 'Toolbox tools list'
    if (-not $list) { return $false }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
    foreach ($el in $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $ip = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke(); return $true }
    }
    return $false
}

function Set-Case($Panel, $CaseBox, [int]$Downs) {
    [void][TextCleanerWin32]::SetForegroundWindow([IntPtr]$Panel.Current.NativeWindowHandle)
    $CaseBox.SetFocus()
    Start-Sleep -Milliseconds 150
    [System.Windows.Forms.SendKeys]::SendWait('{HOME}')
    Start-Sleep -Milliseconds 100
    for ($i = 0; $i -lt $Downs; $i++) {
        [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
        Start-Sleep -Milliseconds 80
    }
    Start-Sleep -Milliseconds 150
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
    [void][TextCleanerWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][TextCleanerWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][TextCleanerWin32]::SetForegroundWindow($hwnd)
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
        if (-not (Click-Tool $win 'Text cleaner')) { throw "Text cleaner button not found ($theme)" }
        $panel = Find-Window -ProcessId $proc.Id -Pattern '^Text cleaner$|^FPM - Text cleaner$' -TimeoutSeconds 12
        if (-not $panel) { throw "Text cleaner panel did not open ($theme)" }
        Start-Sleep -Milliseconds 300

        $input = Find-ByName $panel 'Text to clean'
        $output = Find-ByName $panel 'Cleaned text'
        $clean = Find-ByName $panel 'Clean'
        $case = Find-ByName $panel 'Text case'
        $copy = Find-ByName $panel 'Copy result'
        if (-not ($input -and $output -and $clean -and $case -and $copy)) {
            throw "Text cleaner controls missing: input=$([bool]$input);output=$([bool]$output);clean=$([bool]$clean);case=$([bool]$case);copy=$([bool]$copy)"
        }
        $ivp = $null; $ovp = $null; $cip = $null; $cp = $null
        if (-not ($input.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ivp) -and
                  $output.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ovp) -and
                  $clean.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cip) -and
                  $copy.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cp))) {
            throw "Text cleaner missing Value/Invoke pattern"
        }

        # Lower case: Home + 1 Down.
        Set-Case $panel $case 1
        $ivp.SetValue('Hello   WORLD')
        $cip.Invoke()
        Start-Sleep -Milliseconds 250
        $lower = $ovp.Current.Value
        Add-Row 'Text cleaner lower' $theme ($lower -eq 'hello world') $proc "output='$lower' (expected 'hello world')"
        Set-Case $panel $case 0

        # Title Case: Home + 3 Downs.
        Set-Case $panel $case 3
        $ivp.SetValue('hello world')
        $cip.Invoke()
        Start-Sleep -Milliseconds 250
        $title = $ovp.Current.Value
        Add-Row 'Text cleaner title' $theme ($title -eq 'Hello World') $proc "output='$title' (expected 'Hello World')"
        Set-Case $panel $case 0

        # Copy result: copy the cleaned output to the clipboard.
        $ivp.SetValue('copy check 123')
        $cip.Invoke()
        Start-Sleep -Milliseconds 200
        $expected = $ovp.Current.Value
        try { Set-Clipboard -Value 'before-copy' } catch { }
        $invokeErr = ''
        try { $cp.Invoke() }
        catch { $invokeErr = $_.Exception.Message }
        $clip = ''
        for ($i = 0; $i -lt 10; $i++) {
            Start-Sleep -Milliseconds 150
            try { $clip = [System.Windows.Forms.Clipboard]::GetText() } catch { $clip = '' }
            if ($clip -eq $expected) { break }
        }
        if ($null -eq $clip) { $clip = '' }
        $clipText = ($clip -replace "`r", '' -replace "`n", ' ')
        if ($clipText.Length -gt 60) { $clipText = $clipText.Substring(0, 60) }
        Add-Row 'Text cleaner copy' $theme ($clipText -eq $expected -and $expected -eq 'copy check 123') $proc "output='$expected'; clipboard='$clipText'; invokeErr='$invokeErr'"
    } catch {
        Add-Row 'Text cleaner' $theme $false $proc $_.Exception.Message
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Text cleaner audit to $outPath"
