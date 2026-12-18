# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Process page tabs (Apps, Background, Memory), Refresh,
    and Search filter / empty-results state in Light and Dark.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-process-actions-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ProcessAuditWin32 {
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

function Wait-Control($Window, [string]$Name, $ControlType, [int]$TimeoutMs = 6000) {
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

function Get-ElementText($Element) {
    if (-not $Element) { return $null }
    try {
        $help = $Element.Current.HelpText
        if (-not [string]::IsNullOrWhiteSpace($help)) { return $help }
        return $Element.Current.Name
    } catch { }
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

foreach ($theme in @('Light', 'Dark')) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
        if (-not $win) { throw "Main window not found ($theme)" }

        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][ProcessAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
        [void][ProcessAuditWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 500

        if (-not (Select-Nav $win 'Process')) { throw "Process nav not found ($theme)" }

        # 1. Refresh button (SubPageHeader sets AutomationProperties.Name = "<Title>: <PrimaryText>")
        $refreshBtn = Wait-Control $win 'Process: Refresh' ([System.Windows.Automation.ControlType]::Button)
        if (-not $refreshBtn) { throw "Process: Refresh button not found ($theme)" }
        $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 700
        $allApps = Find-ByName $win 'All running apps'
        $initialCount = if ($allApps) { $allApps.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count } else { -1 }
        Add-Row 'RefreshApps' $theme $(if ($initialCount -gt 0) { 'PASS' } else { 'FAIL' }) "count=$initialCount"

        # 2. Search no-results + Clear
        $searchBox = Find-Control $win 'Search running apps' ([System.Windows.Automation.ControlType]::Edit)
        if (-not $searchBox) { throw "Search running apps Edit not found ($theme)" }
        $valPat = $searchBox.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        $valPat.SetValue('zzzz-no-such-process')
        Start-Sleep -Milliseconds 350
        $filteredCount = $allApps.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
        Add-Row 'SearchEmpty' $theme $(if ($filteredCount -eq 0) { 'PASS' } else { 'FAIL' }) "filteredCount=$filteredCount"

        $valPat.SetValue('')
        Start-Sleep -Milliseconds 350
        $restoredCount = $allApps.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition).Count
        Add-Row 'SearchClear' $theme $(if ($restoredCount -gt 0) { 'PASS' } else { 'FAIL' }) "restoredCount=$restoredCount"

        # 3. End-task Cancel flow using a harmless hidden background PowerShell process
        $bgTab = Find-Control $win 'Background tab' ([System.Windows.Automation.ControlType]::Button)
        $memTab = Find-Control $win 'Memory tab' ([System.Windows.Automation.ControlType]::Button)
        $appsTab = Find-Control $win 'Apps tab' ([System.Windows.Automation.ControlType]::Button)
        if (-not $bgTab -or -not $memTab -or -not $appsTab) { throw "Process tabs missing ($theme)" }

        $dummy = $null
        try {
            $dummy = Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoProfile', '-Command', 'Start-Sleep -Seconds 45') -WindowStyle Hidden -PassThru
            Start-Sleep -Milliseconds 400
            $refreshBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 700
            $valPat.SetValue('powershell')
            Start-Sleep -Milliseconds 350
            $bgTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 500
            $dummyBtn = Find-Control $win 'powershell' ([System.Windows.Automation.ControlType]::Button)
            $keepBtn = $null
            $keepGone = $false
            $refusal = $null
            if ($dummyBtn) {
                $dummyBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                $statusEl = Find-Control $win 'Process status' ([System.Windows.Automation.ControlType]::Text)
                $deadline = (Get-Date).AddSeconds(5)
                while ((Get-Date) -lt $deadline -and -not $refusal) {
                    $text = Get-ElementText $statusEl
                    if ($text -and $text -match 'has no window to close') { $refusal = $text.Trim() }
                    if (-not $refusal) { Start-Sleep -Milliseconds 100 }
                }
                $keepBtn = Wait-Control $win 'Keep the app running' ([System.Windows.Automation.ControlType]::Button) 10
                if ($keepBtn) {
                    $keepBtn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                    $deadline = (Get-Date).AddSeconds(5)
                    while ((Get-Date) -lt $deadline -and -not $keepGone) {
                        if (-not (Find-Control $win 'Keep the app running' ([System.Windows.Automation.ControlType]::Button))) {
                            $keepGone = $true
                        } else {
                            Start-Sleep -Milliseconds 150
                        }
                    }
                }
            }
            $stillAlive = ($dummy -and -not $dummy.HasExited)
            $stillListed = [bool](Find-Control $win 'powershell' ([System.Windows.Automation.ControlType]::Button))
            $cancelOk = ([bool]$dummyBtn -and [bool]$keepBtn -and $keepGone -and $stillAlive -and $stillListed)
            Add-Row 'EndTaskCancel' $theme $(if ($cancelOk) { 'PASS' } else { 'FAIL' }) "btn=$([bool]$dummyBtn);keep=$([bool]$keepBtn);keepGone=$keepGone;alive=$stillAlive;listed=$stillListed"
            Add-Row 'EndTaskRefusalMessage' $theme $(if ($refusal) { 'PASS' } else { 'FAIL' }) "status='$($refusal -replace ',', ';')"
        } finally {
            if ($dummy -and -not $dummy.HasExited) {
                Stop-Process -Id $dummy.Id -Force -ErrorAction SilentlyContinue
            }
        }
        $valPat.SetValue('')
        Start-Sleep -Milliseconds 350

        # 4. Switch tabs: Background -> Memory -> Apps
        $memTab = Find-Control $win 'Memory tab' ([System.Windows.Automation.ControlType]::Button)
        $appsTab = Find-Control $win 'Apps tab' ([System.Windows.Automation.ControlType]::Button)
        if (-not $memTab -or -not $appsTab) { throw "Process tabs missing ($theme)" }

        $memTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 500
        $appsTab.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 500
        $responsive = (-not $proc.HasExited)
        Add-Row 'TabSwitch' $theme $(if ($responsive) { 'PASS' } else { 'FAIL' }) "Background->Memory->Apps; responsive=$responsive"
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Process actions audit to $outPath"
