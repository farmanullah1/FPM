# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Feedback page validation and local bundle creation.
    Empty summary/description leaves the bundle and issue buttons disabled; filling both
    enables them; Create local feedback bundle writes a local .md file (nothing uploaded)
    which this script removes afterwards. Dev settings are backed up and restored.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-feedback-form-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FeedbackAuditWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-feedback.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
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

function Find-Control($Window, [string]$Name, $ControlType) {
    $conds = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $conds)
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextMatch($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        } catch { }
    }
    return $null
}

function Wait-Text($Window, [string]$Pattern, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $text = Find-TextMatch $Window $Pattern
        if ($text) { return $text }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
    }
    return $false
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

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][FeedbackAuditWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "FPM DEV did not appear ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][FeedbackAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            [void][FeedbackAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 900
            if (-not (Select-Nav $win 'Feedback')) {
                # Use the command palette if the page is not directly visible in the nav.
                [System.Windows.Forms.SendKeys]::SendWait('^k')
                Start-Sleep -Milliseconds 500
                [System.Windows.Forms.SendKeys]::SendWait('Feedback')
                Start-Sleep -Milliseconds 500
                [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
            }
            Start-Sleep -Milliseconds 900

            $summary = Find-Control $win 'Feedback summary' ([System.Windows.Automation.ControlType]::Edit)
            $description = Find-Control $win 'Feedback description' ([System.Windows.Automation.ControlType]::Edit)
            $bundleBtn = Find-Control $win 'Create local feedback bundle' ([System.Windows.Automation.ControlType]::Button)
            $issueBtn = Find-Control $win 'Open a pre-filled GitHub issue' ([System.Windows.Automation.ControlType]::Button)
            if (-not $summary -or -not $description -or -not $bundleBtn -or -not $issueBtn) {
                throw "Feedback controls not found ($theme)"
            }

            # 1. Empty form: both actions are disabled.
            if (-not $bundleBtn.Current.IsEnabled -and -not $issueBtn.Current.IsEnabled) {
                Add-Row 'EmptyValidation' $theme 'PASS' 'Create local feedback bundle and Open a pre-filled GitHub issue are disabled while summary and description are empty'
            } else {
                Add-Row 'EmptyValidation' $theme 'FAIL' "bundleEnabled=$($bundleBtn.Current.IsEnabled);issueEnabled=$($issueBtn.Current.IsEnabled)"
            }

            # 2. Filling summary and description enables both actions.
            $sv = $null; $dv = $null
            if (-not $summary.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$sv) -or
                -not $description.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$dv)) {
                throw "Feedback text boxes have no ValuePattern ($theme)"
            }
            $sv.SetValue('V9-97 audit summary')
            $dv.SetValue('V9-97 audit description. No upload.')
            Start-Sleep -Milliseconds 350
            if ($bundleBtn.Current.IsEnabled -and $issueBtn.Current.IsEnabled) {
                Add-Row 'FilledEnabled' $theme 'PASS' 'both buttons enabled after summary and description filled'
            } else {
                Add-Row 'FilledEnabled' $theme 'FAIL' "bundleEnabled=$($bundleBtn.Current.IsEnabled);issueEnabled=$($issueBtn.Current.IsEnabled)"
            }

            # 3. Create the local bundle (no upload), verify the file exists, then remove it.
            $bi = $null
            if (-not $bundleBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$bi)) {
                Add-Row 'CreateBundle' $theme 'FAIL' 'bundle button has no InvokePattern'
            } else {
                $feedbackDir = Join-Path $env:LOCALAPPDATA 'FPM-dev\feedback'
                $before = @()
                if (Test-Path $feedbackDir) { $before = @(Get-ChildItem $feedbackDir -Filter '*.md' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName) }
                $bi.Invoke()
                $newFile = $null
                $deadline = (Get-Date).AddSeconds(5)
                while ((Get-Date) -lt $deadline -and -not $newFile) {
                    if (Test-Path $feedbackDir) {
                        foreach ($f in Get-ChildItem $feedbackDir -Filter '*.md' -ErrorAction SilentlyContinue) {
                            if ($before -notcontains $f.FullName) { $newFile = $f; break }
                        }
                    }
                    if (-not $newFile) { Start-Sleep -Milliseconds 150 }
                }
                if ($newFile) {
                    $content = Get-Content $newFile.FullName -Raw
                    $hasSummary = $content -match 'V9-97 audit summary'
                    $hasDescription = $content -match 'V9-97 audit description'
                    if ($hasSummary -and $hasDescription) {
                        Add-Row 'CreateBundle' $theme 'PASS' "local bundle written with summary and description, then removed after check: $($newFile.Name)"
                    } else {
                        Add-Row 'CreateBundle' $theme 'FAIL' "file written but content missing fields: summary=$hasSummary;description=$hasDescription"
                    }
                    Remove-Item $newFile.FullName -Force -ErrorAction SilentlyContinue
                } else {
                    Add-Row 'CreateBundle' $theme 'FAIL' 'no new .md bundle appeared in the feedback folder within 5 s'
                }
            }
        } catch {
            Write-Output "ERROR FeedbackForm $theme $($_.Exception.Message)"
            $rows.Add("FeedbackForm,$theme,FAIL,$($_.Exception.Message)")
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
            if (Test-Path $backupPath) { Copy-Item $backupPath $settingsPath -Force }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Feedback form audit to $outPath"
