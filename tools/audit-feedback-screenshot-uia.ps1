# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Feedback screenshot attach error/happy paths in Light and
    Dark. Choosing a .txt through the image picker must not attach (Clear stays
    disabled and the feedback folder is untouched); choosing a temp PNG enables
    Clear, Create local feedback bundle copies the PNG into a new local bundle,
    and Clear removes the attachment. The temp PNG and new bundle files are
    removed afterwards; nothing is uploaded. Dev settings are backed up/restored.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-feedback-screenshot-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FeedbackScreenshotWin32 {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-feedback-screenshot.json'
$feedbackDir = Join-Path $env:LOCALAPPDATA 'FPM-dev\feedback'
$invalidFile = Join-Path $env:TEMP 'v9-97-feedback-invalid.txt'
$validFile = Join-Path $env:TEMP 'v9-97-feedback-valid.png'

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

function Find-Dialog([int]$ProcessId, $OwnerWin, [string]$Title, [int]$TimeoutMs = 8000) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $titleCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
    $typeCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Window)
    $both = New-Object System.Windows.Automation.AndCondition($titleCond, $typeCond)
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $d = $OwnerWin.FindFirst([System.Windows.Automation.TreeScope]::Children, $both)
        if ($d) { return $d }
        $d2 = Find-Window -ProcessId $ProcessId -Title $Title -TimeoutSeconds 1
        if ($d2) { return $d2 }
        Start-Sleep -Milliseconds 200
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

function Wait-ControlEnabled($Window, [string]$Name, [bool]$Enabled, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $c = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Button)
        if ($c -and ($c.Current.IsEnabled -eq $Enabled)) { return $c }
        Start-Sleep -Milliseconds 150
    }
    return (Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Button))
}

function Invoke-Button($Button) {
    if (-not $Button) { return $false }
    $pattern = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) {
        $pattern.Invoke(); return $true
    }
    return $false
}

function Get-FeedbackFiles {
    if (-not (Test-Path $feedbackDir)) { return @() }
    return @(Get-ChildItem $feedbackDir -File -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName)
}

function Pick-File([int]$ProcessId, $OwnerWin, [string]$Path) {
    $choose = Wait-ControlEnabled $OwnerWin 'Choose a feedback screenshot' $true 5000
    if (-not $choose) { throw 'Choose a feedback screenshot button not found' }
    [void](Invoke-Button $choose)
    $dlg = Find-Dialog -ProcessId $ProcessId -OwnerWin $OwnerWin -Title 'Choose a screenshot for the feedback bundle' -TimeoutMs 8000
    if (-not $dlg) { throw 'Screenshot file dialog did not open' }
    $dh = [IntPtr]$dlg.Current.NativeWindowHandle
    [void][FeedbackScreenshotWin32]::SetForegroundWindow($dh)
    Start-Sleep -Milliseconds 350
    [System.Windows.Forms.SendKeys]::SendWait('%n')
    Start-Sleep -Milliseconds 250
    [System.Windows.Forms.SendKeys]::SendWait($Path)
    Start-Sleep -Milliseconds 250
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    $deadline = (Get-Date).AddSeconds(6)
    while ((Get-Date) -lt $deadline) {
        if (-not (Find-Window -ProcessId $ProcessId -Title 'Choose a screenshot for the feedback bundle' -TimeoutSeconds 1)) {
            Start-Sleep -Milliseconds 350
            return
        }
        Start-Sleep -Milliseconds 150
    }
    throw 'Screenshot file dialog did not close after choosing a file'
}

function Set-EditValue($Window, [string]$Name, [string]$Value) {
    $edit = Find-Control $Window $Name ([System.Windows.Automation.ControlType]::Edit)
    if (-not $edit) { throw "$Name edit not found" }
    $pattern = $null
    if (-not $edit.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) {
        throw "$Name has no ValuePattern"
    }
    $pattern.SetValue($Value)
    Start-Sleep -Milliseconds 200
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
    $line = "$check,$theme,$(if ($ok) { 'PASS' } else { 'FAIL' }),$resp,$($note -replace ',', ';')"
    $rows.Add($line); Write-Output $line
}

[IO.File]::WriteAllText($invalidFile, 'not an image', [Text.Encoding]::ASCII)
$pngBytes = [Convert]::FromBase64String('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2nLkAAAAASUVORK5CYII=')
[IO.File]::WriteAllBytes($validFile, $pngBytes)
$validHash = (Get-FileHash $validFile -Algorithm SHA256).Hash
if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][FeedbackScreenshotWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][FeedbackScreenshotWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500
            if (-not (Select-Nav $win 'Feedback')) { throw "Feedback nav not found ($theme)" }
            Start-Sleep -Milliseconds 600

            $clear = Wait-ControlEnabled $win 'Remove the feedback screenshot' $false 4000
            if (-not $clear) { throw "Remove the feedback screenshot button not found ($theme)" }
            Add-Row 'InitialNoScreenshot' $theme (-not $clear.Current.IsEnabled) $proc "clearEnabled=$($clear.Current.IsEnabled)"

            $beforeInvalid = @(Get-FeedbackFiles)
            Pick-File -ProcessId $proc.Id -OwnerWin $win -Path $invalidFile
            $clearAfterInvalid = Wait-ControlEnabled $win 'Remove the feedback screenshot' $false 2000
            $afterInvalid = @(Get-FeedbackFiles)
            $invalidOk = (-not $clearAfterInvalid.Current.IsEnabled) -and
                         (($afterInvalid -join '|') -eq ($beforeInvalid -join '|')) -and (-not $proc.HasExited)
            Add-Row 'InvalidFileRejected' $theme $invalidOk $proc "clearEnabled=$($clearAfterInvalid.Current.IsEnabled);feedbackFilesUnchanged=$((($afterInvalid -join '|') -eq ($beforeInvalid -join '|')))"

            $beforeBundle = @(Get-FeedbackFiles)
            Pick-File -ProcessId $proc.Id -OwnerWin $win -Path $validFile
            $clearAfterValid = Wait-ControlEnabled $win 'Remove the feedback screenshot' $true 4000
            $attachOk = $clearAfterValid.Current.IsEnabled -and (-not $proc.HasExited)
            Add-Row 'ValidScreenshotAttached' $theme $attachOk $proc "clearEnabled=$($clearAfterValid.Current.IsEnabled)"

            Set-EditValue $win 'Feedback summary' 'V9-97 screenshot audit summary'
            Set-EditValue $win 'Feedback description' 'V9-97 screenshot audit description. Nothing uploaded.'
            $bundleBtn = Find-Control $win 'Create local feedback bundle' ([System.Windows.Automation.ControlType]::Button)
            if (-not $bundleBtn -or -not $bundleBtn.Current.IsEnabled) { throw "Create local feedback bundle button not enabled ($theme)" }
            [void](Invoke-Button $bundleBtn)

            $newFiles = @()
            $deadline = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline) {
                $current = @(Get-FeedbackFiles)
                $newFiles = @($current | Where-Object { $beforeBundle -notcontains $_ })
                if ($newFiles.Count -ge 2) { break }
                Start-Sleep -Milliseconds 200
            }
            $newMd = $newFiles | Where-Object { $_ -match '\.md$' } | Select-Object -First 1
            $newPng = $newFiles | Where-Object { $_ -match '\.png$' } | Select-Object -First 1
            $bundleOk = $false
            $bundleNote = "newFiles=$($newFiles.Count)"
            if ($newMd -and $newPng) {
                $mdText = Get-Content $newMd -Raw
                $pngHash = (Get-FileHash $newPng -Algorithm SHA256).Hash
                $bundleOk = ($mdText -match 'V9-97 screenshot audit summary') -and
                            ($mdText -match 'V9-97 screenshot audit description') -and
                            ($pngHash -eq $validHash) -and (-not $proc.HasExited)
                $bundleNote = "md='$(Split-Path $newMd -Leaf)';png='$(Split-Path $newPng -Leaf)';pngHashMatches=$($pngHash -eq $validHash)"
            }
            foreach ($file in $newFiles) { Remove-Item -Path $file -Force -ErrorAction SilentlyContinue }
            Add-Row 'BundleCopiesScreenshot' $theme $bundleOk $proc "$bundleNote;newFilesRemoved=$($newFiles.Count)"

            $clearNow = Find-Control $win 'Remove the feedback screenshot' ([System.Windows.Automation.ControlType]::Button)
            [void](Invoke-Button $clearNow)
            $clearAfterClear = Wait-ControlEnabled $win 'Remove the feedback screenshot' $false 4000
            $clearOk = (-not $clearAfterClear.Current.IsEnabled) -and (-not $proc.HasExited)
            Add-Row 'ClearScreenshot' $theme $clearOk $proc "clearEnabled=$($clearAfterClear.Current.IsEnabled)"
        } catch {
            Add-Row 'FeedbackScreenshot' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    Remove-Item $invalidFile -Force -ErrorAction SilentlyContinue
    Remove-Item $validFile -Force -ErrorAction SilentlyContinue
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Feedback screenshot audit to $outPath"
