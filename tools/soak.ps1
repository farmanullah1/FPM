# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-91 soak test: navigates pages in a loop and logs WorkingSet, PrivateMemory,
    and HandleCount, failing if post-warmup growth exceeds thresholds.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [int]$DurationMinutes = 30,
    [int]$SampleIntervalSeconds = 15,
    [int]$MaxMemoryGrowthMb = 150,
    [int]$MaxHandleGrowth = 400,
    [string]$OutCsv = 'artifacts/v9-91-soak.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$pages = @('Home', 'Process', 'Protection', 'Storage', 'Apps', 'Downloads', 'Toolbox', 'Settings')

function Find-DevWindow([int]$ProcessId, [int]$TimeoutSeconds = 30) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
        foreach ($w in $wins) {
            if ($w.Current.Name -eq 'FPM DEV') { return $w }
        }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Select-Page($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
    foreach ($el in $matches) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
            $pat.Select()
            return
        }
    }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('TimestampUtc,ElapsedSeconds,WorkingSetMb,PrivateMb,HandleCount')

$proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash' -PassThru
try {
    $win = Find-DevWindow -ProcessId $proc.Id
    if (-not $win) { throw 'FPM DEV did not appear.' }

    $start = Get-Date
    $end = $start.AddMinutes($DurationMinutes)
    $baselineWsMb = $null
    $baselineHandles = $null
    $pageIdx = 0

    while ((Get-Date) -lt $end) {
        if ($proc.HasExited) { throw "FPM exited prematurely during soak (exit $($proc.ExitCode))." }

        Select-Page $win $pages[$pageIdx % $pages.Count]
        $pageIdx++

        $proc.Refresh()
        $wsMb = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
        $privMb = [Math]::Round($proc.PrivateMemorySize64 / 1MB, 2)
        $handles = $proc.HandleCount
        $elapsed = [int]((Get-Date) - $start).TotalSeconds

        if ($null -eq $baselineWsMb -and $elapsed -ge $SampleIntervalSeconds) {
            $baselineWsMb = $wsMb
            $baselineHandles = $handles
        }

        $line = "{0},{1},{2},{3},{4}" -f (Get-Date).ToUniversalTime().ToString('o'), $elapsed, $wsMb, $privMb, $handles
        $rows.Add($line)
        Write-Output $line

        Start-Sleep -Seconds $SampleIntervalSeconds
    }

    Set-Content -Path $outPath -Value $rows -Encoding UTF8

    if ($null -ne $baselineWsMb) {
        $proc.Refresh()
        $finalWsMb = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
        $finalHandles = $proc.HandleCount
        $wsGrowth = $finalWsMb - $baselineWsMb
        $handleGrowth = $finalHandles - $baselineHandles
        Write-Output "Soak delta: WorkingSet +$wsGrowth MB (limit $MaxMemoryGrowthMb MB), Handles +$handleGrowth (limit $MaxHandleGrowth)"
        if ($wsGrowth -gt $MaxMemoryGrowthMb) { throw "WorkingSet grew by $wsGrowth MB (> $MaxMemoryGrowthMb MB)." }
        if ($handleGrowth -gt $MaxHandleGrowth) { throw "HandleCount grew by $handleGrowth (> $MaxHandleGrowth)." }
    }
    Write-Output 'Soak test PASSED.'
} finally {
    Set-Content -Path $outPath -Value $rows -Encoding UTF8
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 400
    if (-not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
}
