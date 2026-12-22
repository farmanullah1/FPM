# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-06 UIA audit: FPM Rust shell window in Light and Dark at widths 360, 640 and 1280.
    Checks named required controls, unnamed focusables, element bounds inside the window,
    the active theme (pressed state and sampled background brightness) and responsiveness.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r1-06-shell-uia.csv',
    [int]$Height = 720
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellAuditWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr hWnd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
}
"@
[void][ShellAuditWin32]::SetProcessDPIAware()

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$themes = @('Light', 'Dark')
$widths = @(360, 640, 1280)
$required = @(
    @{ Name = 'Minimize'; Type = 'ControlType.Button' },
    @{ Name = 'Maximize'; Type = 'ControlType.Button' },
    @{ Name = 'Close'; Type = 'ControlType.Button' },
    @{ Name = 'Light'; Type = 'ControlType.Button' },
    @{ Name = 'Dark'; Type = 'ControlType.Button' },
    @{ Name = 'System'; Type = 'ControlType.Button' },
    @{ Name = 'Reduce motion'; Type = 'ControlType.CheckBox' }
)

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

function Find-Control($Window, [string]$Name, [string]$Type) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::$($Type -replace '^ControlType\.', ''))))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Invoke-Button($Element) {
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        $pat.Toggle()
        return $true
    }
    return $false
}

function Get-ToggleState($Element) {
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        return $pat.Current.ToggleState.ToString()
    }
    return 'n/a'
}

function Get-BackgroundBrightness([IntPtr]$Handle) {
    $rect = New-Object ShellAuditWin32+RECT
    if (-not [ShellAuditWin32]::GetWindowRect($Handle, [ref]$rect)) { return -1 }
    $w = $rect.Right - $rect.Left
    $h = $rect.Bottom - $rect.Top
    if ($w -le 0 -or $h -le 0) { return -1 }
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($rect.Left, $rect.Top, 0, 0, (New-Object System.Drawing.Size $w, $h))
    $g.Dispose()
    $sx = [Math]::Max(2, $w - 12)
    $sy = [Math]::Max(2, $h - 12)
    $sum = 0.0
    $n = 0
    for ($dy = -2; $dy -le 2; $dy++) {
        for ($dx = -2; $dx -le 2; $dx++) {
            $c = $bmp.GetPixel($sx + $dx, $sy + $dy)
            $sum += (0.2126 * $c.R) + (0.7152 * $c.G) + (0.0722 * $c.B)
            $n++
        }
    }
    $bmp.Dispose()
    if ($n -eq 0) { return -1 }
    return [math]::Round($sum / $n, 1)
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Width,WidthDip,Required,UnnamedFocusables,OutOfBounds,ThemeState,Brightness,Responsive,Result')
$failed = 0
$proc = $null
try {
    $proc = Start-Process -FilePath $exe -PassThru
    $win = Find-Window -ProcessId $proc.Id -Title 'FPM' -TimeoutSeconds 30
    if (-not $win) { throw 'Shell window FPM not found' }
    Start-Sleep -Milliseconds 800
    $hwnd = [IntPtr]$win.Current.NativeWindowHandle
    $scale = [ShellAuditWin32]::GetDpiForWindow($hwnd) / 96.0
    if ($scale -le 0) { $scale = 1.0 }

    foreach ($width in $widths) {
        $pxW = [int][math]::Round($width * $scale)
        $pxH = [int][math]::Round($Height * $scale)
        [void][ShellAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 30, $pxW, $pxH, 0x0040)
        [void][ShellAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 350

        foreach ($theme in $themes) {
            $themeEl = Find-Control $win $theme 'ControlType.Button'
            if (-not $themeEl) { throw "Theme button not found: $theme" }
            if (-not (Invoke-Button $themeEl)) { throw "Theme button cannot be invoked: $theme" }
            Start-Sleep -Milliseconds 400

            $winRect = New-Object ShellAuditWin32+RECT
            [void][ShellAuditWin32]::GetWindowRect($hwnd, [ref]$winRect)
            $missing = New-Object System.Collections.Generic.List[string]
            foreach ($r in $required) {
                $el = Find-Control $win $r.Name $r.Type
                if (-not $el) { $missing.Add($r.Name); continue }
                $cur = $el.Current
                $b = $cur.BoundingRectangle
                if ($cur.IsOffscreen -or (-not $cur.IsEnabled) -or $b.Width -lt 1 -or $b.Height -lt 1 -or
                    $b.Left -lt ($winRect.Left - 2) -or $b.Right -gt ($winRect.Right + 2) -or
                    $b.Top -lt ($winRect.Top - 2) -or $b.Bottom -gt ($winRect.Bottom + 2)) {
                    $missing.Add($r.Name)
                }
            }
            $requiredOk = ($missing.Count -eq 0)

            $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants,
                [System.Windows.Automation.Condition]::TrueCondition)
            $unnamed = 0
            $outOfBounds = 0
            foreach ($el in $all) {
                try {
                    $cur = $el.Current
                    $name = $cur.Name
                    if ($cur.IsKeyboardFocusable -and [string]::IsNullOrWhiteSpace($name)) {
                        # Chromium's hidden EmbeddedBrowserTabRootView pane has no visible rect; skip it.
                        $ub = $cur.BoundingRectangle
                        if (-not [double]::IsNaN($ub.Width) -and -not [double]::IsNaN($ub.Height) -and
                            $ub.Width -gt 0 -and $ub.Height -gt 0) { $unnamed++ }
                    }
                    if (-not [string]::IsNullOrWhiteSpace($name)) {
                        $b = $cur.BoundingRectangle
                        if ($b.Width -gt 0 -and $b.Height -gt 0) {
                            if ($b.Left -lt ($winRect.Left - 2) -or $b.Right -gt ($winRect.Right + 2) -or
                                $b.Top -lt ($winRect.Top - 2) -or $b.Bottom -gt ($winRect.Bottom + 2)) {
                                $outOfBounds++
                            }
                        }
                    }
                } catch { }
            }

            $pressed = Get-ToggleState $themeEl
            $brightness = Get-BackgroundBrightness $hwnd
            $pixelOk = if ($theme -eq 'Light') { $brightness -ge 128 } else { $brightness -lt 128 }
            $toggleOk = ($pressed -eq 'n/a') -or ($pressed -eq 'On')
            $responsive = (-not $proc.HasExited)
            $widthDip = [math]::Round(($winRect.Right - $winRect.Left) / $scale, 1)
            $res = if ($requiredOk -and $unnamed -eq 0 -and $outOfBounds -eq 0 -and $pixelOk -and $toggleOk -and $responsive) { 'PASS' } else { 'FAIL' }
            if ($res -eq 'FAIL') { $failed++ }
            $line = "$theme,$width,$widthDip,$requiredOk,$unnamed,$outOfBounds,$pressed,$brightness,$responsive,$res"
            $rows.Add($line)
            Write-Output $line
        }
    }

    # Reduced-motion checkbox toggles on and back off.
    $rmEl = Find-Control $win 'Reduce motion' 'ControlType.CheckBox'
    $rmBefore = Get-ToggleState $rmEl
    [void](Invoke-Button $rmEl)
    Start-Sleep -Milliseconds 250
    $rmAfter = Get-ToggleState $rmEl
    [void](Invoke-Button $rmEl)
    Start-Sleep -Milliseconds 250
    $rmBack = Get-ToggleState $rmEl
    $rmOk = ($rmBefore -ne 'n/a') -and ($rmAfter -ne $rmBefore) -and ($rmBack -eq $rmBefore)
    $rmRes = if ($rmOk) { 'PASS' } else { 'FAIL' }
    if ($rmRes -eq 'FAIL') { $failed++ }
    $rmLine = "ReducedMotion,$rmBefore->$rmAfter->$rmBack,-,-,-,-,-,-,-,$rmRes"
    $rows.Add($rmLine)
    Write-Output $rmLine

    # Title-bar buttons: maximize, restore, then close the window.
    $maxEl = Find-Control $win 'Maximize' 'ControlType.Button'
    [void](Invoke-Button $maxEl)
    Start-Sleep -Milliseconds 500
    $maxOk = [ShellAuditWin32]::IsZoomed($hwnd)
    [void](Invoke-Button $maxEl)
    Start-Sleep -Milliseconds 500
    $restoreRect = New-Object ShellAuditWin32+RECT
    [void][ShellAuditWin32]::GetWindowRect($hwnd, [ref]$restoreRect)
    $restoreDip = [math]::Round(($restoreRect.Right - $restoreRect.Left) / $scale, 1)
    $restoreOk = (-not [ShellAuditWin32]::IsZoomed($hwnd)) -and ([math]::Abs($restoreDip - $widths[$widths.Count - 1]) -le 2)
    $closeEl = Find-Control $win 'Close' 'ControlType.Button'
    [void](Invoke-Button $closeEl)
    $deadline = (Get-Date).AddSeconds(4)
    while (-not $proc.HasExited -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 150 }
    $closeOk = $proc.HasExited
    $tbRes = if ($maxOk -and $restoreOk -and $closeOk) { 'PASS' } else { 'FAIL' }
    if ($tbRes -eq 'FAIL') { $failed++ }
    $tbLine = "TitleBar,Maximize+Restore ($restoreDip dip),-$maxOk,Restore=$restoreOk,Close=$closeOk,$tbRes"
    $rows.Add($tbLine)
    Write-Output $tbLine
} finally {
    if ($proc) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved shell UIA audit to $outPath (failed=$failed)"
if ($failed -gt 0) { exit 1 }
