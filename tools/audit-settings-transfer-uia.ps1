# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Settings transfer (Export settings file / Import settings file)
    native dialog launch and clean Cancel in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-settings-transfer-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SettingsTransferWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-transfer.json'
$exportTemp = Join-Path $env:TEMP 'v9-97-settings-export.json'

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
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Title)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Window)))
    while ((Get-Date) -lt $deadline) {
        $d = $OwnerWin.FindFirst([System.Windows.Automation.TreeScope]::Children, $cond)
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

function Get-Expanders($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $list = New-Object System.Collections.Generic.List[object]
    foreach ($el in $all) {
        try {
            $pat = $null
            if ($el.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat) -and
                $el.Current.ControlType.ProgrammaticName -eq 'ControlType.Group') { $list.Add($el) }
        } catch { }
    }
    return $list
}

function Set-Expanded($Expander, [bool]$Expand) {
    try {
        $pat = $Expander.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        if ($Expand) { $pat.Expand() } else { $pat.Collapse() }
    } catch { }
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
    $proc = $null
    Remove-Item $exportTemp -Force -ErrorAction SilentlyContinue
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][SettingsTransferWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][SettingsTransferWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Settings')) { throw "Settings nav not found ($theme)" }
        Start-Sleep -Milliseconds 700

        $expanders = Get-Expanders $win
        $privExp = $expanders | Where-Object { $_.Current.Name -match '^Privacy' } | Select-Object -First 1
        if (-not $privExp) { throw "Privacy expander not found ($theme)" }
        Set-Expanded $privExp $true
        Start-Sleep -Milliseconds 400

        foreach ($item in @(
            @{ Action = 'ExportDialogCancel'; Button = 'Export settings file'; Dialog = 'Export FPM settings' },
            @{ Action = 'ImportDialogCancel'; Button = 'Import settings file'; Dialog = 'Import FPM settings' }
        )) {
            $btn = Find-Control $win $item.Button ([System.Windows.Automation.ControlType]::Button)
            if (-not $btn) { throw "$($item.Button) button not found ($theme)" }
            $btn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()

            $dlg = Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title $item.Dialog -TimeoutMs 8000
            if (-not $dlg) { throw "$($item.Dialog) dialog did not open ($theme)" }

            $cancelBtn = Find-Control $dlg 'Cancel' ([System.Windows.Automation.ControlType]::Button)
            if ($cancelBtn) {
                $cancelBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            } else {
                $dlg.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close()
            }
            Start-Sleep -Milliseconds 400

            $responsive = (-not $proc.HasExited)
            Add-Row $item.Action $theme $(if ($responsive) { 'PASS' } else { 'FAIL' }) "dialog='$($item.Dialog)'; cancelled; responsive=$responsive"
        }

        # Live Export -> Import round-trip via native file dialogs.
        $expBtn = Find-Control $win 'Export settings file' ([System.Windows.Automation.ControlType]::Button)
        $expBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $expDlg = Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Export FPM settings' -TimeoutMs 8000
        if (-not $expDlg) { throw "Export FPM settings dialog did not open for round-trip ($theme)" }
        [void][SettingsTransferWin32]::SetForegroundWindow([IntPtr]$expDlg.Current.NativeWindowHandle)
        Start-Sleep -Milliseconds 350
        [System.Windows.Forms.SendKeys]::SendWait('%n')
        Start-Sleep -Milliseconds 250
        [System.Windows.Forms.SendKeys]::SendWait($exportTemp)
        Start-Sleep -Milliseconds 250
        [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
        $deadline = (Get-Date).AddSeconds(6)
        while ((Get-Date) -lt $deadline -and (Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Export FPM settings' -TimeoutMs 400)) {
            Start-Sleep -Milliseconds 150
        }
        Start-Sleep -Milliseconds 400
        $exported = Test-Path $exportTemp
        $validJson = $false
        if ($exported) {
            try { $null = Get-Content $exportTemp -Raw | ConvertFrom-Json; $validJson = $true } catch { }
        }
        $respExp = (-not $proc.HasExited)
        Add-Row 'ExportRoundTrip' $theme $(if ($exported -and $validJson -and $respExp) { 'PASS' } else { 'FAIL' }) "exported=$exported;validJson=$validJson;responsive=$respExp"

        $impBtn = Find-Control $win 'Import settings file' ([System.Windows.Automation.ControlType]::Button)
        $impBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        $impDlg = Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Import FPM settings' -TimeoutMs 8000
        if (-not $impDlg) { throw "Import FPM settings dialog did not open for round-trip ($theme)" }
        [void][SettingsTransferWin32]::SetForegroundWindow([IntPtr]$impDlg.Current.NativeWindowHandle)
        Start-Sleep -Milliseconds 350
        [System.Windows.Forms.SendKeys]::SendWait('%n')
        Start-Sleep -Milliseconds 250
        [System.Windows.Forms.SendKeys]::SendWait($exportTemp)
        Start-Sleep -Milliseconds 250
        [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
        $deadline2 = (Get-Date).AddSeconds(6)
        while ((Get-Date) -lt $deadline2 -and (Find-Dialog -ProcessId $proc.Id -OwnerWin $win -Title 'Import FPM settings' -TimeoutMs 400)) {
            Start-Sleep -Milliseconds 150
        }
        Start-Sleep -Milliseconds 500
        $importedMsg = $null
        $tCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($t in $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tCond)) {
            try { if ($t.Current.Name -match 'Imported|settings') { if ($t.Current.Name -match 'Imported') { $importedMsg = $t.Current.Name; break } } } catch { }
        }
        $respImp = (-not $proc.HasExited)
        Add-Row 'ImportRoundTrip' $theme $(if ($importedMsg -and $respImp) { 'PASS' } else { 'FAIL' }) "status='$importedMsg';responsive=$respImp"
    } finally {
        Remove-Item $exportTemp -Force -ErrorAction SilentlyContinue
        if ($proc) { Stop-Instance $proc.Id }
    }
}
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Settings transfer audit to $outPath"
