# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Undocked FloatingToolbarWindow (CompactShell) and quick-tools
    drawer widgets in Light and Dark (--toolbar-only with ToolbarDock=0).
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbar-undocked-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$settingsPath = Join-Path $env:LOCALAPPDATA 'FPM-dev\settings.json'
$backupPath = Join-Path $repoRoot 'artifacts/settings-dev-backup-toolbar.json'

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)) {
            if ($w.Current.Name -eq $Title) { return $w }
        }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Find-Button($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Invoke-Button($Button) {
    $pat = $null
    if ($Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    return $false
}

function Stop-DevApp($proc) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Theme,Step,Width,Height,Buttons,UnnamedFocusables,Responsive,Result,Notes')

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupPath -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        if (Test-Path $backupPath) {
            $seed = Get-Content $backupPath -Raw
            $seed = [regex]::Replace($seed, '"ToolbarDock"\s*:\s*\d+', '"ToolbarDock": 0')
            Set-Content -Path $settingsPath -Value $seed -Encoding UTF8
        }

        $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--toolbar-only', '--theme', $theme.ToLowerInvariant() -PassThru
        try {
            $win = Find-Window -ProcessId $proc.Id -Title 'FPM - Toolbar' -TimeoutSeconds 30
            if (-not $win) { throw "FloatingToolbar window did not appear for $theme" }
            Start-Sleep -Milliseconds 700

            $collapsedRect = $win.Current.BoundingRectangle
            $quickBtn = Find-Button $win 'Quick tools'
            $boostBtn = Find-Button $win 'Boost from memory ring'
            if (-not $quickBtn -or -not $boostBtn) {
                throw "Undocked CompactShell controls missing ($theme): quick=$($null -ne $quickBtn) boost=$($null -ne $boostBtn)"
            }

            if (-not (Invoke-Button $quickBtn)) { throw "Failed to invoke Quick tools ($theme)" }
            Start-Sleep -Milliseconds 500

            $expandedRect = $win.Current.BoundingRectangle
            $btnCond = New-Object System.Windows.Automation.PropertyCondition(
                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                [System.Windows.Automation.ControlType]::Button)
            $buttons = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $btnCond)

            $all = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
            $unnamed = 0
            foreach ($el in $all) {
                try {
                    if ($el.Current.IsKeyboardFocusable -and [string]::IsNullOrWhiteSpace($el.Current.Name)) {
                        $unnamed++
                    }
                } catch { }
            }

            $grew = ($expandedRect.Height -gt $collapsedRect.Height)
            $responsive = (-not $proc.HasExited)
            $res1 = if ($grew -and $buttons.Count -ge 6 -and $responsive) { 'PASS' } else { 'FAIL' }
            $row1 = "$theme,UndockedDrawerOpen,$([math]::Round($expandedRect.Width)),$([math]::Round($expandedRect.Height)),$($buttons.Count),$unnamed,$responsive,$res1,collapsedH=$([math]::Round($collapsedRect.Height))"
            $rows.Add($row1)
            Write-Output $row1

            if (-not (Invoke-Button $boostBtn)) { throw "Failed to invoke Boost from memory ring ($theme)" }
            Start-Sleep -Milliseconds 500
            if (-not (Invoke-Button $quickBtn)) { throw "Failed to close Quick tools drawer ($theme)" }
            Start-Sleep -Milliseconds 400

            $closedRect = $win.Current.BoundingRectangle
            $shrank = ($closedRect.Height -lt $expandedRect.Height)
            $responsive2 = (-not $proc.HasExited)
            $res2 = if ($shrank -and $responsive2) { 'PASS' } else { 'FAIL' }
            $row2 = "$theme,UndockedBoostAndClose,$([math]::Round($closedRect.Width)),$([math]::Round($closedRect.Height)),$($buttons.Count),$unnamed,$responsive2,$res2,expandedH=$([math]::Round($expandedRect.Height))"
            $rows.Add($row2)
            Write-Output $row2
        } finally {
            Stop-DevApp $proc
        }
    }
} finally {
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved undocked toolbar audit to $outPath"
