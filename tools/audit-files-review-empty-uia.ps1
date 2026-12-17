# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Files page initial empty/unselected state, review sheet
    for moving selected Downloads to the Recycle Bin, and Cancel in that sheet,
    in Light and Dark. Nothing is moved or deleted.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-files-review-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FilesReviewWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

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

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 7000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name $ControlType
        if ($c) { return $c }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-ByName($Window, [string]$Name, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $el = Find-ByName $Window $Name
        if ($el) { return $el }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        }
    } catch { }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Get-ChildCount($Element) {
    if (-not $Element) { return -1 }
    return $Element.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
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
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][FilesReviewWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][FilesReviewWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500
        if (-not (Select-Nav $win 'Files')) { throw "Files nav not found ($theme)" }

        $scanBtn = Wait-Control $win 'Files: Scan' ([System.Windows.Automation.ControlType]::Button)
        if (-not $scanBtn) { throw "Files: Scan button not found ($theme)" }
        $reviewBtn = Find-Control $win 'Move selected to Recycle Bin' ([System.Windows.Automation.ControlType]::Button)
        if (-not $reviewBtn) { throw "Move selected to Recycle Bin button not found ($theme)" }

        # Initial state before any scan: no data, nothing selected, review disabled.
        $notScanned = Wait-TextMatch $win '^Not scanned yet\.$' 4000
        $nothing = Wait-TextMatch $win '^Nothing selected$' 4000
        $reviewDisabled = -not $reviewBtn.Current.IsEnabled
        Add-Row 'Files initial empty state' $theme ([bool]$notScanned -and [bool]$nothing -and $reviewDisabled) $proc "summary='$notScanned';selection='$nothing';reviewEnabled=$($reviewBtn.Current.IsEnabled)"

        # Scan Downloads (read-only).
        $enDeadline = (Get-Date).AddSeconds(10)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $enDeadline) { Start-Sleep -Milliseconds 200 }
        $scanBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400
        $scanDeadline = (Get-Date).AddSeconds(25)
        while (-not $scanBtn.Current.IsEnabled -and (Get-Date) -lt $scanDeadline) { Start-Sleep -Milliseconds 200 }
        Start-Sleep -Milliseconds 300

        $dlList = Find-ByName $win 'Downloads list'
        $dlCount = Get-ChildCount $dlList
        $check = $null
        if ($dlList) {
            $cbCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::CheckBox)
            foreach ($cb in $dlList.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cbCond)) {
                if (-not [string]::IsNullOrWhiteSpace($cb.Current.Name)) { $check = $cb; break }
            }
        }
        if (-not $check) { throw "No Downloads checkbox found after scan ($theme; rows=$dlCount)" }
        $tp = $null
        if (-not $check.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) {
            throw "Checkbox has no TogglePattern ($theme)"
        }
        if ($tp.Current.ToggleState -ne [System.Windows.Automation.ToggleState]::On) { $tp.Toggle() }
        Start-Sleep -Milliseconds 350
        $selection = Wait-TextMatch $win '^(1 item|1 file|\d+ item|\d+ file|\d+ items|\d+ files|\d+ selected)' 3000
        $reviewEnabled = $reviewBtn.Current.IsEnabled
        Add-Row 'Files selection enables review' $theme ($reviewEnabled -and $selection -and $selection -ne 'Nothing selected') $proc "downloadsRows=$dlCount;selection='$selection';reviewEnabled=$reviewEnabled;selected='$($check.Current.Name)'"

        # Open the review sheet, then cancel it.
        $reviewBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $preview = Wait-ByName $win 'Review preview list' 4000
        $cancelBtn = Wait-Control $win 'Cancel recycle review' ([System.Windows.Automation.ControlType]::Button) 4000
        $headline = Wait-TextMatch $win '^Move \d+ item\(s\) \(.+\) to the Recycle Bin$' 3000
        if (-not $preview -or -not $cancelBtn -or -not $headline) {
            throw "Review sheet incomplete ($theme): preview=$([bool]$preview);cancel=$([bool]$cancelBtn);headline='$headline'"
        }
        $previewLines = Get-ChildCount $preview
        $confirmBtn = Find-Control $win 'Confirm move to Recycle Bin' ([System.Windows.Automation.ControlType]::Button)
        $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 400
        $previewAfter = Find-ByName $win 'Review preview list'
        $stillPresent = $false
        for ($i = 0; $i -lt 15 -and -not $stillPresent; $i++) {
            if (Find-ByName $win 'Review preview list') { $stillPresent = $true; Start-Sleep -Milliseconds 150 }
        }
        $dlAfter = Get-ChildCount (Find-ByName $win 'Downloads list')
        $reviewStillEnabled = $reviewBtn.Current.IsEnabled
        $ok = (-not $stillPresent) -and $reviewStillEnabled -and ($dlAfter -ge $dlCount) -and (-not $proc.HasExited)
        Add-Row 'Files cancel recycle review' $theme $ok $proc "headline='$headline';previewLines=$previewLines;confirmButton=$([bool]$confirmBtn);cancelButton=True;previewAfterCancel=$stillPresent;downloadsBefore=$dlCount;downloadsAfter=$dlAfter;selectionKept=$reviewStillEnabled"

        # Leave no selection behind.
        $clearBtn = Find-Control $win 'Clear file selection' ([System.Windows.Automation.ControlType]::Button)
        if ($clearBtn -and $clearBtn.Current.IsEnabled) {
            $clearBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 250
        }
    } catch {
        Add-Row 'Files review or empty state' $theme $false $proc $_.Exception.Message
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Files review and empty state audit to $outPath"
