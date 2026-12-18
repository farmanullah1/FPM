# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: first-run Onboarding (temporary first-run profile, settings backed up),
    Exit dialog (--exit-smoke), and all 11 page Pop-out FeatureWindows in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-dialogs-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DialogAuditWin32 {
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
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts\settings-dev-backup.json'

$widths = @(360, 460, 640, 1280)
$heights = @{ 360 = 760; 460 = 760; 640 = 800; 1280 = 900 }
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

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
            $childCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
            foreach ($sub in $w.FindAll([System.Windows.Automation.TreeScope]::Children, $childCond)) {
                if ($sub.Current.ControlType -eq [System.Windows.Automation.ControlType]::Window) { return $sub }
            }
        }
        Start-Sleep -Milliseconds 300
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

function Invoke-ByName($Window, [string]$Name) {
    $el = Find-ByName $Window $Name
    if (-not $el) { return $false }
    $ip = $null
    if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke(); return $true }
    return $false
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
                    $outList.Add("$($c.ControlType.ProgrammaticName):'$($c.Name)':L=$([int]$r.Left),R=$([int]$r.Right)")
                }
            }
        } catch { }
    }
    $focusInside = 'unknown'
    try {
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        $focusInside = if ($focused -and $focused.Current.ProcessId -eq $ProcessId) { 'yes' } else { 'no' }
    } catch { }
    return [pscustomobject]@{
        ActualWidth = [int]$winRect.Width; Total = $all.Count; Focusable = $focusable
        Unnamed = $unnamed; OutOfBounds = $out; FocusInside = $focusInside
        UnnamedDetails = ($unnamedList -join ' | '); OutsideDetails = ($outList -join ' | ')
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Surface,Theme,Width,ActualWidth,TotalElements,Focusable,UnnamedFocusable,FocusablesOutsideWindow,FocusInsideApp,Responsive,Note')

function Add-Row([string]$surface, [string]$theme, [string]$width, $m, [bool]$alive, [string]$note = '') {
    $responsive = if ($alive) { 'yes' } else { 'no' }
    $line = "$surface,$theme,$width,$($m.ActualWidth),$($m.Total),$($m.Focusable),$($m.Unnamed),$($m.OutOfBounds),$($m.FocusInside),$responsive,$note"
    $rows.Add($line); Write-Output $line
    if ($m.Unnamed -gt 0) { Write-Output "DETAIL unnamed $surface $theme $width : $($m.UnnamedDetails)" }
    if ($m.OutOfBounds -gt 0) { Write-Output "DETAIL outside $surface $theme $width : $($m.OutsideDetails)" }
}

function Exit-App([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 700
    if (Get-Process -Id $ProcessId -ErrorAction SilentlyContinue) {
        Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue
    }
}

try {
    if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }
    foreach ($theme in @('Light', 'Dark')) {
        # --- Onboarding with a temporary first-run profile ---
        $proc = $null
        try {
            [void][DialogAuditWin32]::SetCursorPos(400, 10)
            if (Test-Path $backupPath) {
                $json = Get-Content $backupPath -Raw | ConvertFrom-Json
                $json.OnboardingCompleted = $false
                $json | ConvertTo-Json -Depth 8 | Set-Content $settingsPath -Encoding UTF8
            } elseif (Test-Path $settingsPath) {
                Remove-Item $settingsPath -Force
            }
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $welcome = Find-Window -ProcessId $proc.Id -Title 'First-run onboarding' -TimeoutSeconds 35
            if (-not $welcome) { throw "Onboarding window did not appear ($theme)" }
            Start-Sleep -Milliseconds 400
            [void][DialogAuditWin32]::SetForegroundWindow([IntPtr]$welcome.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 250
            $m = Measure-Window $welcome $proc.Id
            $skip = Invoke-ByName $welcome 'Skip onboarding'
            Start-Sleep -Milliseconds 800
            $closed = if (Find-Window -ProcessId $proc.Id -Title 'First-run onboarding' -TimeoutSeconds 1) { 'no' } else { 'yes' }
            $main = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 15
            Add-Row 'Onboarding' $theme 'fixed' $m (-not $proc.HasExited) "bounds=600x720;skipClicked=$skip;closed=$closed;mainShown=$([bool]$main)"
            Start-Sleep -Milliseconds 300
        } catch {
            Write-Output "ERROR onboarding $theme $($_.Exception.Message)"
            $rows.Add("Onboarding,$theme,ERROR,$($_.Exception.Message)")
        } finally {
            if ($proc) { Exit-App $proc.Id }
            if (Test-Path $backupPath) { Copy-Item $backupPath $settingsPath -Force }
        }

        # --- Exit dialog via --exit-smoke ---
        $proc = $null
        try {
            [void][DialogAuditWin32]::SetCursorPos(400, 10)
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant(),'--exit-smoke' -PassThru
            $dialog = Find-Window -ProcessId $proc.Id -Title 'FPM - Exit' -TimeoutSeconds 35
            if (-not $dialog) { throw "Exit dialog did not appear ($theme)" }
            Start-Sleep -Milliseconds 400
            [void][DialogAuditWin32]::SetForegroundWindow([IntPtr]$dialog.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 250
            $m = Measure-Window $dialog $proc.Id
            $hasCancel = [bool](Find-ByName $dialog 'Cancel')
            $cancel = Invoke-ByName $dialog 'Cancel'
            Start-Sleep -Milliseconds 500
            $closed = if (Find-Window -ProcessId $proc.Id -Title 'FPM - Exit' -TimeoutSeconds 1) { 'no' } else { 'yes' }
            $main = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 5
            Add-Row 'ExitDialog' $theme 'fixed' $m (-not $proc.HasExited) "cancelPresent=$hasCancel;cancelClicked=$cancel;closed=$closed;mainAlive=$([bool]$main)"
            Start-Sleep -Milliseconds 300
        } catch {
            Write-Output "ERROR exit $theme $($_.Exception.Message)"
            $rows.Add("ExitDialog,$theme,ERROR,$($_.Exception.Message)")
        } finally {
            if ($proc) { Exit-App $proc.Id }
        }

        # --- Page Pop-out windows via Command Palette ---
        $proc = $null
        try {
            [void][DialogAuditWin32]::SetCursorPos(400, 10)
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 40
            if (-not $win) { throw "FPM DEV did not appear for pop-outs ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][DialogAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            foreach ($entry in $popouts) {
                $pop = $null
                try {
                    [void][DialogAuditWin32]::SetCursorPos(400, 10)
                    [void][DialogAuditWin32]::SetForegroundWindow($hwnd)
                    $homeNav = Find-ByName $win 'Home'
                    if ($homeNav) { try { $homeNav.SetFocus() } catch { } } else { try { $win.SetFocus() } catch { } }
                    Start-Sleep -Milliseconds 350
                    [System.Windows.Forms.SendKeys]::SendWait('^k')
                    $query = $null
                    for ($try = 0; $try -lt 8 -and -not $query; $try++) {
                        Start-Sleep -Milliseconds 250
                        $query = Find-ById $win 'PaletteQuery'
                        if (-not $query -and $try -eq 3) {
                            [void][DialogAuditWin32]::SetForegroundWindow($hwnd)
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
                    foreach ($width in $widths) {
                        [void][DialogAuditWin32]::SetCursorPos(400, 10)
                        [void][DialogAuditWin32]::SetWindowPos($phwnd, [IntPtr]::Zero, 60, 40, $width, $heights[$width], 0x0040)
                        Start-Sleep -Milliseconds 380
                        $m = Measure-Window $pop $proc.Id
                        Add-Row "PopOut/$($entry.Title -replace '^FPM - ','')" $theme "$width" $m (-not $proc.HasExited)
                    }
                } catch {
                    Write-Output "ERROR popout $($entry.Title) $theme $($_.Exception.Message)"
                    $rows.Add("PopOut/$($entry.Title -replace '^FPM - ',''),$theme,ERROR,$($_.Exception.Message)")
                } finally {
                    if ($pop) {
                        $wp = $null
                        if ($pop.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                        Start-Sleep -Milliseconds 500
                    }
                }
            }
        } catch {
            Write-Output "ERROR popouts $theme $($_.Exception.Message)"
            $rows.Add("PopOuts,$theme,ERROR,$($_.Exception.Message)")
        } finally {
            if ($proc) { Exit-App $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved dialog/pop-out audit to $outPath"
