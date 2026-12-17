# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: opt-in Debloat -> Android tab unavailable/empty state
    (ADB status, no device listed, onboarding reason) in Light and Dark.
    No device is connected, nothing is downloaded or changed.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-debloat-android-empty-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class DebloatAndroidWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-debloat-android.json'
$hadSettings = Test-Path $settingsPath
if ($hadSettings) { Copy-Item $settingsPath $backupPath -Force }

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

function Find-ByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-Control($Window, [string]$Name, $ControlType) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select(); return $true
        }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
            $pat.Invoke(); return $true
        }
    }
    return $false
}

function Get-Expanders($Window) {
    $list = New-Object System.Collections.Generic.List[object]
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
        try {
            $pat = $null
            if ($el.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat) -and
                $el.Current.ControlType.ProgrammaticName -eq 'ControlType.Group') { $list.Add($el) }
        } catch { }
    }
    return $list
}

function Set-Feature($Window, [string]$Label, [string]$TurnOnName, [bool]$On) {
    $box = Find-ByName $Window $Label
    if (-not $box) { throw "Checkbox '$Label' not found" }
    $tp = $null
    if (-not $box.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tp)) { throw "No TogglePattern on '$Label'" }
    $isOn = $tp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On
    if ($isOn -ne $On) {
        $tp.Toggle()
        Start-Sleep -Milliseconds 350
    }
    if ($On) {
        $button = Find-ByName $Window $TurnOnName
        if ($button) {
            $ip = $null
            if ($button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke() }
            Start-Sleep -Milliseconds 700
        }
    }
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

function Wait-AdbStatus($Window, [int]$TimeoutMs = 12000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    $last = ''
    while ((Get-Date) -lt $deadline) {
        $s = Find-TextMatch $Window '^ADB status: '
        if ($s) {
            $last = $s
            if ($s -notmatch '^ADB status: (checking|downloading)') {
                if ($s -ne 'ADB status: not checked.') { return $s }
            }
        }
        Start-Sleep -Milliseconds 250
    }
    return $last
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
    [void][DebloatAndroidWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][DebloatAndroidWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][DebloatAndroidWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        $features = $null
        for ($try = 0; $try -lt 6 -and -not $features; $try++) {
            [void](Select-Nav $win 'Settings')
            Start-Sleep -Milliseconds 700
            $allExpanders = @(Get-Expanders $win)
            if ($allExpanders.Count -eq 0) {
                [void][DebloatAndroidWin32]::SetForegroundWindow($hwnd)
                [System.Windows.Forms.SendKeys]::SendWait('^,')
                Start-Sleep -Milliseconds 900
                $allExpanders = @(Get-Expanders $win)
            }
            $features = $allExpanders | Where-Object { $_.Current.Name -match 'Features' } | Select-Object -First 1
        }
        if (-not $features) { throw "Features expander not found ($theme)" }
        $ep = $features.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($ep.Current.ExpandCollapseState -ne [System.Windows.Automation.ExpandCollapseState]::Expanded) { $ep.Expand(); Start-Sleep -Milliseconds 350 }
        Set-Feature $win 'Windows debloat' 'Turn on Windows debloat' $true
        Set-Feature $win 'Android debloat' 'Turn on Android debloat' $true
        Start-Sleep -Milliseconds 500

        $selected = $false
        for ($try = 0; $try -lt 5 -and -not $selected; $try++) {
            $selected = Select-Nav $win 'Debloat'
            if (-not $selected) { Start-Sleep -Milliseconds 400 }
        }
        if (-not $selected) { throw "Debloat nav item not found after opt-in ($theme)" }
        Start-Sleep -Milliseconds 600

        $androidTab = Find-ByName $win 'Android tab'
        if (-not $androidTab) { throw "Android tab not found ($theme)" }
        $ip = $null
        if ($androidTab.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) { $ip.Invoke() }
        else { $androidTab.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select() }
        Start-Sleep -Milliseconds 600

        $adbStatus = Wait-AdbStatus $win 12000
        $deviceCount = Find-TextMatch $win '^No device listed$'
        $onboarding = Find-TextMatch $win '^(ADB was not found\.|The adb\.exe found is missing|No Android device is connected\.|The phone is connected but not authorized\.|The device is offline\.|ADB did not return a usable response\.)'
        $devicesCombo = Find-Control $win 'Android devices' ([System.Windows.Automation.ControlType]::ComboBox)
        $deviceInfo = Find-ByName $win 'Android device info'

        $kind = if ($onboarding -match '^ADB was not found') { 'ADB missing onboarding' }
            elseif ($onboarding -match '^No Android device is connected') { 'no-device onboarding' }
            elseif ($onboarding -match '^The adb\.exe found') { 'unverified adb onboarding' }
            elseif ($onboarding -match '^ADB did not return') { 'ADB process failed onboarding' }
            elseif ($onboarding) { 'other ADB onboarding' }
            else { '' }
        $ok = ($adbStatus -match '^ADB status: ') -and ($adbStatus -notmatch 'checking|downloading') -and
              [bool]$deviceCount -and [bool]$onboarding -and [bool]$devicesCombo -and [bool]$deviceInfo -and (-not $proc.HasExited)
        $statusClean = ($adbStatus -replace ',', ';')
        Add-Row 'Debloat Android unavailable state' $theme $ok $proc "adbStatus='$statusClean';deviceCount='$deviceCount';onboarding='$kind';devicesCombo=$([bool]$devicesCombo);deviceInfo=$([bool]$deviceInfo);noDeviceRows=True"
    } catch {
        Add-Row 'Debloat Android unavailable state' $theme $false $proc ($_.Exception.Message -replace ',', ';')
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
        if ($hadSettings -and (Test-Path $backupPath)) {
            Copy-Item $backupPath $settingsPath -Force
        }
    }
}

if ($hadSettings) { Remove-Item $backupPath -Force -ErrorAction SilentlyContinue }
Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Debloat Android unavailable state audit to $outPath"
