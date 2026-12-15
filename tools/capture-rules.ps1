param(
    [string]$OutDir = "",
    [string]$ExePath = "app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe"
)

# Card V9-05 evidence helper: opens the dev instance on Settings, scrolls the Rules section into
# view and captures the window. The owner's instance, settings and data are never used (--dev).

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSCommandPath)
if (-not $OutDir) { $OutDir = Join-Path $repoRoot 'artifacts\captures' }
New-Item -ItemType Directory -Force $OutDir | Out-Null

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Drawing
$drawingAssembly = [System.Drawing.Bitmap].Assembly.Location

Add-Type -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
public static class FpmRulesCapture
{
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    public static void Save(IntPtr hwnd, string path)
    {
        RECT rect; GetWindowRect(hwnd, out rect);
        int w = rect.Right - rect.Left, h = rect.Bottom - rect.Top;
        using (var bitmap = new Bitmap(w, h))
        using (var graphics = Graphics.FromImage(bitmap))
        {
            IntPtr hdc = graphics.GetHdc();
            PrintWindow(hwnd, hdc, 2);
            graphics.ReleaseHdc(hdc);
            bitmap.Save(path, ImageFormat.Png);
        }
    }
}
"@ -ReferencedAssemblies $drawingAssembly

$exe = if ([System.IO.Path]::IsPathRooted($ExePath)) { $ExePath } else { Join-Path $repoRoot $ExePath }
if (-not (Test-Path $exe)) { throw "Not found: $exe" }

function Find-DevWindow {
    param([int]$ProcessId)
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    for ($i = 0; $i -lt 60; $i++) {
        $condition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $windows = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $condition)
        foreach ($window in $windows) {
            if ($window.Current.Name -eq 'FPM DEV') { return $window }
        }
        Start-Sleep -Milliseconds 400
    }
    return $null
}

function Invoke-NamedElement {
    param($Root, [string]$Name)
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)
    foreach ($element in $matches) {
        try {
            $element.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
            return $true
        } catch {
            try {
                $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                return $true
            } catch { }
        }
    }
    return $false
}

$process = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash' -PassThru

try {
    $window = Find-DevWindow -ProcessId $process.Id
    if (-not $window) { throw 'The dev window did not appear.' }

    if (-not (Invoke-NamedElement -Root $window -Name 'Settings')) {
        throw "The Settings view was not found."
    }
    Start-Sleep -Milliseconds 1200

    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'Rules section')
    $rules = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
    if (-not $rules) { throw 'The Rules section was not found.' }

    try {
        $expand = $rules.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($expand.Current.ExpandCollapseState -ne 'Expanded') { $expand.Expand() }
    } catch { }

    try {
        $rules.GetCurrentPattern([System.Windows.Automation.ScrollItemPattern]::Pattern).ScrollIntoView()
    } catch { }

    # Scroll the first rule card into view so the section's content, not just its header, is shown.
    for ($i = 0; $i -lt 12; $i++) {
        $cardCondition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, 'memory.high-sustained')
        $card = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cardCondition)
        if ($card) {
            try {
                $card.GetCurrentPattern([System.Windows.Automation.ScrollItemPattern]::Pattern).ScrollIntoView()
                break
            } catch { }
        }

        $scrollCondition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Pane)
        $panes = $window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $scrollCondition)
        foreach ($pane in $panes) {
            try {
                $pane.GetCurrentPattern([System.Windows.Automation.ScrollPattern]::Pattern).Scroll(
                    [System.Windows.Automation.ScrollAmount]::NoAmount,
                    [System.Windows.Automation.ScrollAmount]::LargeIncrement)
                break
            } catch { }
        }

        Start-Sleep -Milliseconds 400
    }

    Start-Sleep -Milliseconds 800

    $path = Join-Path $OutDir 'settings-rules-1280.png'
    [FpmRulesCapture]::Save([IntPtr]$process.MainWindowHandle, $path)
    Write-Host "Captured $path"
}
finally {
    if (-not $process.HasExited) {
        $process.CloseMainWindow() | Out-Null
        Start-Sleep -Milliseconds 800
        if (-not $process.HasExited) { $process.Kill() }
    }
}
