# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R1-10 screenshots of the FPM Rust shell Language page: Urdu RTL in Light and Dark at
    360/640/1280 px, Hindi LTR and Sindhi RTL at 640/1280 px. Uses an isolated FPM_DATA_DIR.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutDir = 'artifacts',
    [int]$Height = 500
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellLanguageShotWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[void][ShellLanguageShotWin32]::SetProcessDPIAware()

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutDir
New-Item -ItemType Directory -Force $outPath | Out-Null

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

function Find-Control($Window, [string]$Name, [string]$TypeName) {
    $type = [System.Windows.Automation.ControlType]::$TypeName
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ById($Window, [string]$Id) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Activate($Element) {
    if (-not $Element) { return $false }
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

function Save-Shot([IntPtr]$Handle, [string]$Path) {
    $rect = New-Object ShellLanguageShotWin32+RECT
    if (-not [ShellLanguageShotWin32]::GetWindowRect($Handle, [ref]$rect)) { throw "no window rect for $Path" }
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    if ($width -le 0 -or $height -le 0) { throw "bad window rect for $Path" }
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, (New-Object System.Drawing.Size $width, $height))
        $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
    }
    finally {
        $graphics.Dispose()
        $bitmap.Dispose()
    }
    return "$width x $height"
}

$tempDir = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-language-shots-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $tempDir | Out-Null
[System.IO.File]::WriteAllText((Join-Path $tempDir 'settings.json'), '{"SchemaVersion":1}', (New-Object System.Text.UTF8Encoding($false)))
$savedEnv = $env:FPM_DATA_DIR
$proc = $null

try {
    $env:FPM_DATA_DIR = $tempDir
    $proc = Start-Process -FilePath $exe -PassThru
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not appear' }
    $deadline = (Get-Date).AddSeconds(8)
    while ((Get-Date) -lt $deadline -and -not (Find-Control $win 'Home' 'Button')) { Start-Sleep -Milliseconds 150 }
    [void](Activate (Find-Control $win 'Settings' 'Button'))
    $deadline = (Get-Date).AddSeconds(5)
    while ((Get-Date) -lt $deadline -and -not (Find-Control $win 'Urdu' 'Button')) { Start-Sleep -Milliseconds 150 }
    $handle = [IntPtr]$win.Current.NativeWindowHandle
    [void][ShellLanguageShotWin32]::SetForegroundWindow($handle)
    $dpi = [ShellLanguageShotWin32]::GetDpiForWindow($handle)
    if ($dpi -le 0) { $dpi = 96 }
    $scale = [double]$dpi / 96.0

    function Set-Theme([string]$ThemeId) {
        [void](Activate (Find-ById $win $ThemeId))
        Start-Sleep -Milliseconds 500
    }

    function Set-Width([int]$Width) {
        $pxWidth = [int][Math]::Round($Width * $scale)
        $pxHeight = [int][Math]::Round($Height * $scale)
        [void][ShellLanguageShotWin32]::SetWindowPos($handle, [IntPtr](-1), 30, [int][Math]::Round(30 * $scale), $pxWidth, $pxHeight, 0)
        [void][ShellLanguageShotWin32]::SetForegroundWindow($handle)
        Start-Sleep -Milliseconds 700
    }

    function Reset-ScrollTop() {
        $content = Find-ById $win 'content'
        if (-not $content) { return }
        $pattern = $null
        if ($content.TryGetCurrentPattern([System.Windows.Automation.ScrollPattern]::Pattern, [ref]$pattern)) {
            try { $pattern.SetScrollPercent(-1, 0) } catch { }
        }
        Start-Sleep -Milliseconds 200
    }

    function Save-LanguageShot([string]$Tag, [string]$Theme, [int]$Width) {
        Set-Width $Width
        Reset-ScrollTop
        $file = Join-Path $outPath ("v10-r1-10-language-{0}-{1}-{2}.png" -f $Tag.ToLowerInvariant(), $Theme.ToLowerInvariant(), $Width)
        $size = Save-Shot $handle $file
        Write-Output ("{0}: {1}" -f $file, $size)
    }

    [void](Activate (Find-Control $win 'Urdu' 'Button'))
    Start-Sleep -Milliseconds 700
    foreach ($theme in @('Light', 'Dark')) {
        Set-Theme ("theme-" + $theme.ToLowerInvariant())
        foreach ($width in @(360, 640, 1280)) {
            Save-LanguageShot 'ur' $theme $width
        }
    }

    [void](Activate (Find-Control $win 'Hindi' 'Button'))
    Start-Sleep -Milliseconds 700
    Set-Theme 'theme-light'
    foreach ($width in @(640, 1280)) {
        Save-LanguageShot 'hi' 'Light' $width
    }

    [void](Activate (Find-Control $win 'Sindhi' 'Button'))
    Start-Sleep -Milliseconds 700
    foreach ($width in @(640, 1280)) {
        Save-LanguageShot 'sd' 'Light' $width
    }
}
finally {
    if ($proc) { try { if (-not $proc.HasExited) { $proc.Kill() } } catch { } }
    if ($null -eq $savedEnv) { Remove-Item Env:FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Start-Sleep -Milliseconds 300
    Remove-Item -Recurse -Force $tempDir -ErrorAction SilentlyContinue
}
