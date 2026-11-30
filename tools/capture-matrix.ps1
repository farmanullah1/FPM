param(
    [int[]]$Widths = @(360, 460, 640, 1280),
    [ValidateSet("Light", "Dark")]
    [string[]]$Themes = @("Light", "Dark"),
    [string]$View = "Home",
    [string]$OutDir = "",
    [string]$ExePath = "",
    [switch]$SkipBuild
)

# v8.2 V8-00b: captures the dev instance only. The window is found by the deterministic
# "FPM DEV" title and its own process id, and the instance is launched with --dev, so the
# owner's FPM window, settings and data are never used or touched.

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
[void][System.Reflection.Assembly]::LoadWithPartialName("System.Drawing")
$drawingAssembly = [System.Drawing.Bitmap].Assembly.Location

Add-Type -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class FpmMatrixCapture
{
    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint nFlags);

    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);

    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);

    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr hwnd);

    [StructLayout(LayoutKind.Sequential)]
    public struct Rect
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    public static Bitmap Capture(IntPtr hwnd)
    {
        Rect rect;
        if (!GetWindowRect(hwnd, out rect))
        {
            throw new InvalidOperationException("Could not read the window rectangle.");
        }

        int width = rect.Right - rect.Left;
        int height = rect.Bottom - rect.Top;
        var bitmap = new Bitmap(width, height, PixelFormat.Format32bppArgb);
        using (Graphics graphics = Graphics.FromImage(bitmap))
        {
            IntPtr hdc = graphics.GetHdc();
            try
            {
                if (!PrintWindow(hwnd, hdc, 2))
                {
                    throw new InvalidOperationException("PrintWindow failed.");
                }
            }
            finally
            {
                graphics.ReleaseHdc(hdc);
            }
        }
        return bitmap;
    }
}
"@ -ReferencedAssemblies $drawingAssembly

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$devOutput = Join-Path $repoRoot "app\artifacts\dev"

if (-not $OutDir) { $OutDir = Join-Path $repoRoot "artifacts\captures" }
New-Item -ItemType Directory -Force $OutDir | Out-Null

# Height per width keeps the 460x680 reference ratio where the screen allows it.
$heights = @{ 360 = 640; 460 = 680; 640 = 800; 1280 = 900 }

if (-not $SkipBuild) {
    Write-Host "Building the dev instance into $devOutput ..."
    & dotnet build (Join-Path $repoRoot "app\PCManager.sln") -nodeReuse:false -m:1 --no-restore `
        -p:BaseOutputPath="$devOutput/" | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "The dev build failed." }
}

function Resolve-DevExe {
    param([string]$Preferred)
    if ($Preferred) {
        if (-not (Test-Path $Preferred)) { throw "FPM.exe was not found at $Preferred." }
        return (Resolve-Path $Preferred).Path
    }
    $candidate = Get-ChildItem -Path $devOutput -Recurse -Filter "FPM.exe" -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -notmatch '\\obj\\' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $candidate) { throw "No dev build found under $devOutput." }
    return $candidate.FullName
}

function Find-DevWindow {
    param([int]$ProcessId, [int]$TimeoutSeconds = 60)
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $condition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $windows = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $condition)
        foreach ($window in $windows) {
            if ($window.Current.Name -eq "FPM DEV") { return $window }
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

$exe = Resolve-DevExe $ExePath
$written = New-Object System.Collections.Generic.List[string]
$failures = New-Object System.Collections.Generic.List[string]

foreach ($theme in $Themes) {
    Write-Host ""
    Write-Host "== $theme =="

    $proc = Start-Process -FilePath $exe -ArgumentList "--dev", "--no-splash", "--theme", $theme.ToLowerInvariant() -PassThru
    try {
        $window = Find-DevWindow -ProcessId $proc.Id
        if (-not $window) { throw "The dev window did not appear for $theme." }

        if ($View -and -not (Invoke-NamedElement -Root $window -Name $View)) {
            throw "The view '$View' was not found."
        }
        Start-Sleep -Milliseconds 1200

        $dpi = [FpmMatrixCapture]::GetDpiForWindow([IntPtr]$proc.MainWindowHandle)
        if ($dpi -eq 0) { $dpi = 96 }
        $scale = $dpi / 96.0

        foreach ($width in $Widths) {
            $height = if ($heights.ContainsKey($width)) { $heights[$width] } else { [int]($width * 1.48) }
            $pxWidth = [int][Math]::Round($width * $scale)
            $pxHeight = [int][Math]::Round($height * $scale)

            $flags = 0x0002 -bor 0x0004   # SWP_NOMOVE | SWP_NOZORDER
            if (-not [FpmMatrixCapture]::SetWindowPos([IntPtr]$proc.MainWindowHandle, [IntPtr]::Zero, 0, 0, $pxWidth, $pxHeight, $flags)) {
                $failures.Add("$theme ${width}: resize failed")
                continue
            }
            Start-Sleep -Milliseconds 900

            $bitmap = [FpmMatrixCapture]::Capture([IntPtr]$proc.MainWindowHandle)
            try {
                $path = Join-Path $OutDir ("{0}-{1}-{2}.png" -f $View.ToLowerInvariant(), $theme.ToLowerInvariant(), $width)
                $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
            } finally {
                $bitmap.Dispose()
            }

            $file = Get-Item $path
            if ($file.Length -lt 5000) {
                $failures.Add("$theme ${width}: capture was only $($file.Length) bytes")
            } else {
                $written.Add("$($file.FullName) ($($file.Length) bytes)")
                Write-Host "captured $($file.Name) ($([int]$file.Length) bytes, $($file.Length / 1KB -as [int]) KB)"
            }
        }
    } catch {
        $failures.Add("${theme}: $_")
        Write-Warning "$theme failed: $_"
    } finally {
        # Close only the process this script started, through its own dev pipe.
        try {
            & $exe --dev --exit | Out-Null
        } catch { }
        Start-Sleep -Milliseconds 800
        if (-not $proc.HasExited) {
            try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        }
    }
}

Write-Host ""
Write-Host "Captured $($written.Count) file(s) into $OutDir"
if ($failures.Count -gt 0) {
    $failures | ForEach-Object { Write-Warning $_ }
    exit 1
}
if ($written.Count -eq 0) {
    throw "No captures were written."
}
exit 0
