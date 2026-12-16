# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Onboarding "Show me around" applies draft choices, opens the main
    window and starts the coach-mark tour. Checks arrow keys, Tab focus containment,
    Next/Back/Finish and the Skip guided tour button. Backs up the dev settings file
    and restores it at the end.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-onboarding-tour-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class TourAuditWin32 {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public static List<IntPtr> Handles(uint pid) {
        var list = new List<IntPtr>();
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h)) { list.Add(h); }
            return true;
        }, IntPtr.Zero);
        return list;
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-tour.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($h in [TourAuditWin32]::Handles([uint32]$ProcessId)) {
            try {
                $w = [System.Windows.Automation.AutomationElement]::FromHandle($h)
                if ($w -and ($w.Current.Name -eq $Title -or $w.Current.Name -eq 'First-run onboarding')) { return $w }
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

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el }
        }
    } catch { }
    return $null
}

function Invoke-ByName($Window, [string]$Name) {
    $el = Find-ByName $Window $Name
    if (-not $el) { return $false }
    $p = $null
    if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$p)) {
        $p.Invoke()
        return $true
    }
    return $false
}

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t.Current.Name }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Action,Theme,Result,Note')

function Add-Row([string]$action, [string]$theme, [string]$result, [string]$note = '') {
    $line = "$action,$theme,$result,$note"
    $rows.Add($line)
    Write-Output $line
}

if (Test-Path $settingsPath) {
    Copy-Item $settingsPath $backupPath -Force
} elseif (Test-Path $backupPath) {
    Remove-Item $backupPath -Force
}

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][TourAuditWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            # Fresh profile: onboarding not completed.
            if (Test-Path $backupPath) {
                $raw = Get-Content $backupPath -Raw
                $patched = [regex]::Replace($raw, '"OnboardingCompleted"\s*:\s*(true|false)', '"OnboardingCompleted": false')
                if ($patched -notmatch '"OnboardingCompleted"\s*:\s*false') { throw 'could not patch OnboardingCompleted' }
                Set-Content $settingsPath -Value $patched -Encoding UTF8 -NoNewline
            } elseif (Test-Path $settingsPath) {
                Remove-Item $settingsPath -Force
            }
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $welcome = Find-Window -ProcessId $proc.Id -Title 'FPM - Welcome' -TimeoutSeconds 35
            if (-not $welcome) { throw "Onboarding window did not appear ($theme)" }
            Start-Sleep -Milliseconds 400
            [void][TourAuditWin32]::SetForegroundWindow([IntPtr]$welcome.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 200
            if (-not (Invoke-ByName $welcome 'Show me around')) { throw "Show me around button not found ($theme)" }

            $main = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 20
            if (-not $main) {
                Add-Row 'Start' $theme 'FAIL' 'main window did not appear'
            } else {
                $hwnd = [IntPtr]$main.Current.NativeWindowHandle
                [void][TourAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
                [void][TourAuditWin32]::SetForegroundWindow($hwnd)
                $progress = Wait-Text $main '^Step 1 of 9$' 6000
                $title = Wait-Text $main '^Boost frees memory$' 2000
                if ($progress -and $title) {
                    Add-Row 'Start' $theme 'PASS' "$progress; '$title'"
                } else {
                    Add-Row 'Start' $theme 'FAIL' "progress=$progress;title=$title"
                }

                # Right/Left keys move between steps.
                [void][TourAuditWin32]::SetForegroundWindow($hwnd)
                Start-Sleep -Milliseconds 250
                [System.Windows.Forms.SendKeys]::SendWait('{RIGHT}')
                $step2k = Wait-Text $main '^Step 2 of 9$' 3500
                [System.Windows.Forms.SendKeys]::SendWait('{LEFT}')
                $step1k = Wait-Text $main '^Step 1 of 9$' 3500
                if ($step2k -and $step1k) {
                    Add-Row 'Keyboard' $theme 'PASS' "Right -> $step2k; Left -> $step1k"
                } else {
                    Add-Row 'Keyboard' $theme 'FAIL' "right=$step2k;left=$step1k"
                }

                # Tab focus stays inside the tour card and its buttons.
                $allowed = @('Boost frees memory', 'Previous tour step', 'Skip guided tour', 'Next tour step', 'Back', 'Next')
                $seenFocus = New-Object System.Collections.Generic.List[string]
                $focusOk = $true
                for ($i = 0; $i -lt 5; $i++) {
                    [System.Windows.Forms.SendKeys]::SendWait('{TAB}')
                    Start-Sleep -Milliseconds 200
                    $f = [System.Windows.Automation.AutomationElement]::FocusedElement
                    $fname = if ($f) { $f.Current.Name } else { '' }
                    $fpid = if ($f) { $f.Current.ProcessId } else { -1 }
                    $seenFocus.Add($fname)
                    if ($fpid -ne $proc.Id -or $allowed -notcontains $fname) { $focusOk = $false }
                }
                if ($focusOk) {
                    Add-Row 'Focus' $theme 'PASS' "5 Tabs stayed in tour: $($seenFocus -join ' | ')"
                } else {
                    Add-Row 'Focus' $theme 'FAIL' "focus: $($seenFocus -join ' | ')"
                }

                # Next once, then Back once.
                $nextOk = Invoke-ByName $main 'Next tour step'
                $step2 = if ($nextOk) { Wait-Text $main '^Step 2 of 9$' 4000 } else { $null }
                $backOk = if ($step2) { Invoke-ByName $main 'Previous tour step' } else { $false }
                $step1 = if ($backOk) { Wait-Text $main '^Step 1 of 9$' 4000 } else { $null }
                if ($step2 -and $step1) {
                    Add-Row 'NextBack' $theme 'PASS' "$step2 -> $step1"
                } else {
                    Add-Row 'NextBack' $theme 'FAIL' "next=$nextOk;step2=$step2;back=$backOk;step1=$step1"
                }

                # Walk to the end; anchors that are unavailable may shorten the tour.
                $seen = New-Object System.Collections.Generic.List[string]
                $clicks = 0
                while ($clicks -lt 12) {
                    $overlay = Find-ByName $main 'Guided tour'
                    if (-not $overlay -or $overlay.Current.IsOffscreen) { break }
                    $prog = Find-TextMatch $main '^Step \d+ of 9$'
                    if ($prog) { $seen.Add($prog.Current.Name) }
                    if (-not (Invoke-ByName $main 'Next tour step')) { break }
                    $clicks++
                    Start-Sleep -Milliseconds 450
                }
                $overlay = Find-ByName $main 'Guided tour'
                $closed = (-not $overlay) -or $overlay.Current.IsOffscreen
                if ($clicks -ge 1 -and $closed -and -not $proc.HasExited) {
                    Add-Row 'Finish' $theme 'PASS' "$clicks Next clicks; steps seen: $($seen -join ', '); tour closed; main alive"
                } else {
                    Add-Row 'Finish' $theme 'FAIL' "clicks=$clicks;closed=$closed;alive=$(-not $proc.HasExited)"
                }
            }

            # Second pass for the same theme: Skip guided tour button stops the tour.
            if ($proc) { Stop-Instance $proc.Id }
            $proc = $null
            [void][TourAuditWin32]::SetCursorPos(400, 10)
            if (Test-Path $backupPath) {
                $raw = Get-Content $backupPath -Raw
                $patched = [regex]::Replace($raw, '"OnboardingCompleted"\s*:\s*(true|false)', '"OnboardingCompleted": false')
                if ($patched -notmatch '"OnboardingCompleted"\s*:\s*false') { throw 'could not patch OnboardingCompleted (skip)' }
                Set-Content $settingsPath -Value $patched -Encoding UTF8 -NoNewline
            } elseif (Test-Path $settingsPath) {
                Remove-Item $settingsPath -Force
            }
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $welcome = Find-Window -ProcessId $proc.Id -Title 'FPM - Welcome' -TimeoutSeconds 35
            if (-not $welcome) { throw "Onboarding window did not appear for Skip ($theme)" }
            Start-Sleep -Milliseconds 400
            [void][TourAuditWin32]::SetForegroundWindow([IntPtr]$welcome.Current.NativeWindowHandle)
            Start-Sleep -Milliseconds 200
            if (-not (Invoke-ByName $welcome 'Show me around')) { throw "Show me around button not found for Skip ($theme)" }
            $main = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 20
            if (-not $main -or -not (Wait-Text $main '^Step 1 of 9$' 6000)) {
                Add-Row 'SkipButton' $theme 'FAIL' 'tour did not open'
            } else {
                $hwnd = [IntPtr]$main.Current.NativeWindowHandle
                [void][TourAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
                [void][TourAuditWin32]::SetForegroundWindow($hwnd)
                Start-Sleep -Milliseconds 200
                $skipClicked = Invoke-ByName $main 'Skip guided tour'
                Start-Sleep -Milliseconds 500
                $overlay = Find-ByName $main 'Guided tour'
                $closed = (-not $overlay) -or $overlay.Current.IsOffscreen
                if ($skipClicked -and $closed -and -not $proc.HasExited) {
                    Add-Row 'SkipButton' $theme 'PASS' 'Skip guided tour closed the tour; main window alive'
                } else {
                    Add-Row 'SkipButton' $theme 'FAIL' "clicked=$skipClicked;closed=$closed;alive=$(-not $proc.HasExited)"
                }
            }
            Start-Sleep -Milliseconds 300
        } catch {
            Write-Output "ERROR OnboardingTour $theme $($_.Exception.Message)"
            $rows.Add("OnboardingTour,$theme,FAIL,$($_.Exception.Message)")
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
            if (Test-Path $backupPath) { Copy-Item $backupPath $settingsPath -Force }
            elseif (Test-Path $settingsPath) { Remove-Item $settingsPath -Force }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved onboarding tour audit to $outPath"
