# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Agents cache-budget selection, saved budget setting and
    over-budget recommendation alert in Light and Dark. Changes only the dev
    settings AgentCacheBudgetBytes (1/2/10 GB) and restores the backup at the
    end; no cache is deleted and no sandbox is created.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-agents-cache-budget-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class AgentsBudgetWin32 {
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
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-agents-budget.json'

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

function Get-Texts($Window) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    $names = New-Object System.Collections.Generic.List[string]
    foreach ($t in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { $names.Add([string]$t.Current.Name) } catch { }
    }
    return $names
}

function Wait-BudgetText($Window, [string]$Suffix, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        foreach ($name in (Get-Texts $Window)) {
            if ($name.StartsWith('Cache budget: ') -and $name.EndsWith($Suffix)) { return $name }
        }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Select-Budget($Window, [int]$Gb) {
    $combo = Find-Control $Window 'Agent cache budget in gigabytes' ([System.Windows.Automation.ControlType]::ComboBox)
    if (-not $combo) { throw 'Agent cache budget in gigabytes combo not found' }
    $ec = $null
    if (-not $combo.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$ec)) {
        throw 'Cache budget combo has no ExpandCollapsePattern'
    }
    $ec.Expand()
    Start-Sleep -Milliseconds 250
    $listCond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::ListItem)
    $chosen = $false
    foreach ($li in $combo.FindAll([System.Windows.Automation.TreeScope]::Descendants, $listCond)) {
        if ([string]$li.Current.Name -eq "$Gb") {
            $sp = $null
            if ($li.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$sp)) {
                $sp.Select(); $chosen = $true; break
            }
        }
    }
    if (-not $chosen) {
        # Some WPF combo popups host the items outside the ComboBox subtree in UIA.
        foreach ($li in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $listCond)) {
            if ([string]$li.Current.Name -eq "$Gb") {
                $sp = $null
                if ($li.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$sp)) {
                    $sp.Select(); $chosen = $true; break
                }
            }
        }
    }
    try { $ec.Collapse() } catch { }
    if (-not $chosen) { throw "Cache budget option $Gb not found" }
}

function Get-SavedBudget {
    if (-not (Test-Path $settingsPath)) { return -1 }
    try {
        return [long](Get-Content $settingsPath -Raw | ConvertFrom-Json).AgentCacheBudgetBytes
    } catch {
        return -1
    }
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

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM DEV' -TimeoutSeconds 45
            if (-not $win) { throw "Main window not found ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][AgentsBudgetWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 20, 1280, 900, 0x0040)
            [void][AgentsBudgetWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 500

            if (-not (Select-Nav $win 'Agents')) { throw "Agents nav not found ($theme)" }
            $refresh = Wait-Control $win 'Agent management: Refresh' ([System.Windows.Automation.ControlType]::Button) 10000
            if (-not $refresh) { throw "Agent management: Refresh button not found ($theme)" }
            $deadline = (Get-Date).AddSeconds(35)
            while (-not $refresh.Current.IsEnabled -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
            if (-not $refresh.Current.IsEnabled) { throw "Refresh did not complete ($theme)" }
            Start-Sleep -Milliseconds 400

            Select-Budget $win 2
            $text2 = Wait-BudgetText $win 'of 2 GB'
            $saved2 = Get-SavedBudget
            $alert2 = @(Get-Texts $win | Where-Object { $_.StartsWith('Recommendation only:') }).Count
            $ok2 = ($null -ne $text2) -and ($saved2 -eq 2147483648L) -and ($alert2 -eq 0) -and (-not $proc.HasExited)
            Add-Row 'SelectBudget2G' $theme $ok2 $proc "text='$text2';saved=$saved2;alertShown=$($alert2 -gt 0)"

            Select-Budget $win 1
            $text1 = Wait-BudgetText $win 'of 1 GB'
            $saved1 = Get-SavedBudget
            $alertText = (Get-Texts $win | Where-Object { $_.StartsWith('Recommendation only:') } | Select-Object -First 1)
            $alertOk = ($null -ne $alertText) -and ($alertText -match 'above the budget') -and
                       ($alertText -match 'nothing is removed from here')
            $ok1 = ($null -ne $text1) -and ($saved1 -eq 1073741824L) -and $alertOk -and (-not $proc.HasExited)
            Add-Row 'SelectBudget1GOverBudgetAlert' $theme $ok1 $proc "text='$text1';saved=$saved1;alertShown=$($null -ne $alertText);alertOk=$alertOk"

            Select-Budget $win 10
            $text10 = Wait-BudgetText $win 'of 10 GB'
            $saved10 = Get-SavedBudget
            $alert10 = @(Get-Texts $win | Where-Object { $_.StartsWith('Recommendation only:') }).Count
            $ok10 = ($null -ne $text10) -and ($saved10 -eq 10737418240L) -and ($alert10 -eq 0) -and (-not $proc.HasExited)
            Add-Row 'SelectBudget10GAlertCleared' $theme $ok10 $proc "text='$text10';saved=$saved10;alertShown=$($alert10 -gt 0)"
        } catch {
            Add-Row 'AgentsCacheBudget' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Agents cache budget audit to $outPath"
