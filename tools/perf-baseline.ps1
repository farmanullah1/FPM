param(
    [ValidateSet("startup", "idle", "toolbar", "scan", "frame", "soak", "all")]
    [string]$Mode = "all",
    [int]$StartupRuns = 8,
    [int]$IdleRuns = 3,
    [int]$ScanRuns = 5,
    [int]$FrameRuns = 5,
    [int]$SoakMinutes = 60,
    [string]$OutDir = "artifacts/v10-r0-04",
    [string]$Configuration = "Release"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot "app/src/PCManager/bin/$Configuration/net10.0-windows/FPM.exe")).Path
$out = Join-Path $repoRoot $OutDir
$settingsDir = Join-Path $env:LOCALAPPDATA "FPM-dev"
$settingsPath = Join-Path $settingsDir "settings.json"
$backupPath = Join-Path $settingsDir "settings.json.v821a-backup"
New-Item -ItemType Directory -Force $out | Out-Null

$results = New-Object System.Collections.Generic.List[object]
$soakSamples = New-Object System.Collections.Generic.List[object]

function Get-DevLog {
    $log = Get-ChildItem (Join-Path $settingsDir "logs") -Filter "app-*.log" -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($log) { return $log.FullName }
    return $null
}

function Get-LogCount([string]$Path) {
    if (-not $Path -or -not (Test-Path $Path)) { return 0 }
    return @(Get-Content $Path -ErrorAction SilentlyContinue).Count
}

function Get-NewLogLines([string]$Path, [int]$Baseline) {
    if (-not $Path -or -not (Test-Path $Path)) { return @() }
    $lines = @(Get-Content $Path -ErrorAction SilentlyContinue)
    if ($Baseline -ge $lines.Count) { return @() }
    return @($lines[$Baseline..($lines.Count - 1)])
}

function Stop-DevFpm {
    # Only stop dev instances (command line contains --dev). Never close an owner-started
    # toolbar-only or installed FPM process that this benchmark did not launch.
    Get-CimInstance Win32_Process -Filter "Name='FPM.exe'" -ErrorAction SilentlyContinue |
        Where-Object { $_.CommandLine -match '--dev' } |
        ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    for ($wait = 0; $wait -lt 30; $wait++) {
        $left = @(Get-CimInstance Win32_Process -Filter "Name='FPM.exe'" -ErrorAction SilentlyContinue |
            Where-Object { $_.CommandLine -match '--dev' }).Count
        if ($left -eq 0) { break }
        Start-Sleep -Milliseconds 100
    }
    Start-Sleep -Milliseconds 700
}

function Close-DevInstance($Process, [int]$TimeoutSeconds = 15) {
    $exited = $false
    try { & $exe --dev --exit 2>$null | Out-Null } catch { }
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        try {
            if ($Process.HasExited) { $exited = $true; break }
        } catch { $exited = $true; break }
        Start-Sleep -Milliseconds 100
    }
    if (-not $exited) {
        try { Stop-Process -Id $Process.Id -Force -ErrorAction SilentlyContinue } catch { }
    }
    # The hand-off process is also FPM.exe; wait it out so the next run cannot be shut down by it.
    Stop-DevFpm
    return $exited
}

function Wait-MainWindow($Process, [int]$TimeoutSeconds = 45) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        try {
            if ($Process.HasExited) { return $null }
            $window = Get-MainWindowElement $Process.Id "FPM DEV"
            if ($window -and -not $window.Current.IsOffscreen) {
                $watch.Stop()
                $Process.Refresh()
                return [pscustomobject]@{ Milliseconds = [math]::Round($watch.Elapsed.TotalMilliseconds, 1); Handle = $Process.MainWindowHandle }
            }
        } catch { return $null }
        Start-Sleep -Milliseconds 50
    }
    $watch.Stop()
    return $null
}

function Wait-LogPattern([string]$Log, [int]$Baseline, [string]$Pattern, [int]$TimeoutSeconds = 45) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $line = Get-NewLogLines $Log $Baseline | Where-Object { $_ -match $Pattern } | Select-Object -Last 1
        if ($line) { return $line }
        Start-Sleep -Milliseconds 100
    }
    return $null
}

function Start-Fpm([string[]]$Arguments) {
    return Start-Process -FilePath $exe -WorkingDirectory (Split-Path -Parent $exe) -ArgumentList $Arguments -PassThru
}

function Get-ProcessMetrics($Process) {
    $Process.Refresh()
    return [pscustomobject]@{
        working_set_mb = [math]::Round($Process.WorkingSet64 / 1MB, 1)
        private_mb = [math]::Round($Process.PrivateMemorySize64 / 1MB, 1)
        handles = $Process.HandleCount
        threads = $Process.Threads.Count
        cpu_seconds = [math]::Round($Process.TotalProcessorTime.TotalSeconds, 2)
    }
}

function Add-Result([string]$Kind, $Values) {
    $row = [ordered]@{ kind = $Kind; run = $null; metric = $null; value = $null; unit = $null; condition = $null }
    foreach ($key in $Values.Keys) { $row[$key] = $Values[$key] }
    $results.Add([pscustomobject]$row)
}

function Invoke-StartupRuns([int]$Count) {
    for ($run = 1; $run -le $Count; $run++) {
        Stop-DevFpm
        $log = Get-DevLog
        $baseline = Get-LogCount $log
        $p = Start-Fpm @("--dev", "--no-splash", "--theme", "light")
        $window = Wait-MainWindow $p 45
        if (-not $window) {
            Add-Result "startup" @{ run = $run; metric = "startup_failed"; value = 0; unit = "ms"; condition = "no main window" }
            Close-DevInstance $p | Out-Null
            continue
        }

        Start-Sleep -Milliseconds 500
        $logLine = Wait-LogPattern $log $baseline "Shell shown after" 5
        $internal = $null
        if ($logLine -and $logLine -match "Shell shown after (\d+) ms") { $internal = [int]$matches[1] }
        Add-Result "startup" @{
            run = $run
            metric = if ($run -le [math]::Ceiling($Count / 2)) { "process_cold_to_shell" } else { "warm_relaunch_to_shell" }
            value = $window.Milliseconds
            unit = "ms"
            condition = "no running FPM; --dev --no-splash; Light; OS file cache warm; refresh logged by frame probe"
        }
        if ($internal -ne $null) {
            Add-Result "startup" @{
                run = $run
                metric = "process_start_to_shell_log"
                value = $internal
                unit = "ms"
                condition = "same run; app log clock from process start"
            }
        }
        Close-DevInstance $p | Out-Null
    }
}

function Invoke-IdleRuns([int]$Count) {
    for ($run = 1; $run -le $Count; $run++) {
        Stop-DevFpm
        $p = Start-Fpm @("--dev", "--no-splash", "--theme", "light")
        $window = Wait-MainWindow $p 45
        if (-not $window) { Close-DevInstance $p | Out-Null; continue }
        Start-Sleep -Seconds 15
        $metrics = Get-ProcessMetrics $p
        Add-Result "idle" @{ run = $run; metric = "working_set"; value = $metrics.working_set_mb; unit = "MB"; condition = "full shell, 15 s after window shown" }
        Add-Result "idle" @{ run = $run; metric = "private_bytes"; value = $metrics.private_mb; unit = "MB"; condition = "full shell, 15 s after window shown" }
        Add-Result "idle" @{ run = $run; metric = "handles"; value = $metrics.handles; unit = "count"; condition = "full shell, 15 s after window shown" }
        Add-Result "idle" @{ run = $run; metric = "threads"; value = $metrics.threads; unit = "count"; condition = "full shell, 15 s after window shown" }
        Close-DevInstance $p | Out-Null
    }
}

function Invoke-ToolbarRuns([int]$Count) {
    for ($run = 1; $run -le $Count; $run++) {
        Stop-DevFpm
        $p = Start-Fpm @("--dev", "--toolbar-only", "--theme", "light")
        Start-Sleep -Seconds 10
        if ($p.HasExited) {
            Add-Result "toolbar_only" @{ run = $run; metric = "failed"; value = 0; unit = "MB"; condition = "process exited" }
            continue
        }
        $metrics = Get-ProcessMetrics $p
        Add-Result "toolbar_only" @{ run = $run; metric = "working_set"; value = $metrics.working_set_mb; unit = "MB"; condition = "tray + floating toolbar, no shell, 10 s idle" }
        Add-Result "toolbar_only" @{ run = $run; metric = "private_bytes"; value = $metrics.private_mb; unit = "MB"; condition = "tray + floating toolbar, no shell, 10 s idle" }
        Add-Result "toolbar_only" @{ run = $run; metric = "handles"; value = $metrics.handles; unit = "count"; condition = "tray + floating toolbar, no shell, 10 s idle" }
        Add-Result "toolbar_only" @{ run = $run; metric = "threads"; value = $metrics.threads; unit = "count"; condition = "tray + floating toolbar, no shell, 10 s idle" }
        Stop-DevFpm
        Start-Sleep -Milliseconds 800
    }
}

function Invoke-ScanRuns([int]$Count) {
    for ($run = 1; $run -le $Count; $run++) {
        Stop-DevFpm
        $log = Get-DevLog
        $baseline = Get-LogCount $log
        $p = Start-Fpm @("--dev", "--no-splash", "--cleanup-smoke", "--theme", "light")
        $window = Wait-MainWindow $p 45
        if (-not $window) { Close-DevInstance $p | Out-Null; continue }
        $line = Wait-LogPattern $log $baseline "Cleanup scan finished: .*files/s" 90
        if ($line -and $line -match "Cleanup scan finished: (\d+) row\(s\), (\d+) file\(s\), (\d+) byte\(s\) in (\d+) ms \((\d+) files/s\)") {
            Add-Result "scan" @{ run = $run; metric = "elapsed"; value = [int]$matches[4]; unit = "ms";             condition = "Deep cleanup real scan; read-only; Light; --dev --no-splash" }
            Add-Result "scan" @{ run = $run; metric = "rows"; value = [int]$matches[1]; unit = "count"; condition = "Deep cleanup real scan" }
            Add-Result "scan" @{ run = $run; metric = "files"; value = [int]$matches[2]; unit = "count"; condition = "Deep cleanup real scan" }
            Add-Result "scan" @{ run = $run; metric = "bytes"; value = [int64]$matches[3]; unit = "bytes"; condition = "Deep cleanup real scan" }
            Add-Result "scan" @{ run = $run; metric = "files_per_second"; value = [int]$matches[5]; unit = "files/s"; condition = "Deep cleanup real scan" }
        } else {
            Add-Result "scan" @{ run = $run; metric = "no_result"; value = 0; unit = "count"; condition = "no files/s log line" }
        }
        Close-DevInstance $p | Out-Null
    }
}

function Invoke-FrameRuns([int]$Count) {
    if ($null -eq $env:PCMANAGER_FRAME_TRACE) {
        $env:PCMANAGER_FRAME_TRACE = "1"
    }
    for ($run = 1; $run -le $Count; $run++) {
        Stop-DevFpm
        $log = Get-DevLog
        $baseline = Get-LogCount $log
        $p = Start-Fpm @("--dev", "--no-splash", "--cleanup-smoke", "--theme", "light")
        $window = Wait-MainWindow $p 45
        if (-not $window) { Close-DevInstance $p | Out-Null; continue }
        $line = Wait-LogPattern $log $baseline "Deep cleanup scan frame trace:" 45
        if ($line -and $line -match "at ([\d.]+) Hz; p50 ([\d.]+) ms, p95 ([\d.]+) ms, worst ([\d.]+) ms; (\d+) slow frame") {
            Add-Result "frame" @{ run = $run; metric = "refresh_hz"; value = [double]$matches[1]; unit = "Hz"; condition = "GDI VREFRESH; Deep cleanup scan" }
            Add-Result "frame" @{ run = $run; metric = "p50"; value = [double]$matches[2]; unit = "ms"; condition = "Deep cleanup scan" }
            Add-Result "frame" @{ run = $run; metric = "p95"; value = [double]$matches[3]; unit = "ms"; condition = "Deep cleanup scan" }
            Add-Result "frame" @{ run = $run; metric = "worst"; value = [double]$matches[4]; unit = "ms"; condition = "Deep cleanup scan" }
            Add-Result "frame" @{ run = $run; metric = "slow_frames"; value = [int]$matches[5]; unit = "count"; condition = "interval > 1.5 x refresh" }
        } else {
            Add-Result "frame" @{ run = $run; metric = "no_trace"; value = 0; unit = "count"; condition = "no frame trace line" }
        }
        Close-DevInstance $p | Out-Null
        Start-Sleep -Milliseconds 800
    }
    Remove-Item Env:\PCMANAGER_FRAME_TRACE -ErrorAction SilentlyContinue
}

function Get-MainWindowElement([int]$ProcessId, [string]$Title = "FPM DEV") {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
    foreach ($window in $root.FindAll([System.Windows.Automation.TreeScope]::Children, $condition)) {
        if ($window.Current.Name -eq $Title) { return $window }
    }
    return $null
}

function Select-NamedElement($Root, [string]$Name) {
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($element in $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)) {
        $pattern = $null
        if ($element.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pattern)) {
            $pattern.Select()
            return $true
        }
        if ($element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) {
            $pattern.Invoke()
            return $true
        }
    }
    return $false
}

function Invoke-Soak([int]$Minutes) {
    Stop-DevFpm
    # The shell is built and then hidden by the dev cleanup route. Keeping the process alive without
    # a visible main window makes an accidental close unable to end the soak; the full shell and all
    # prewarmed page visuals are still resident, and the read-only scan has already run.
    $p = Start-Fpm @("--dev", "--no-splash", "--cleanup-smoke", "--theme", "light")
    Start-Sleep -Seconds 8
    if ($p.HasExited) {
        Add-Result "soak" @{ run = 1; metric = "failed"; value = 0; unit = "min"; condition = "process exited during startup" }
        return
    }

    Start-Sleep -Seconds 20
    $baselineMetrics = Get-ProcessMetrics $p
    $soakSamples.Add([pscustomobject]@{
        minute = 0; working_set_mb = $baselineMetrics.working_set_mb; private_mb = $baselineMetrics.private_mb;
        handles = $baselineMetrics.handles; threads = $baselineMetrics.threads; note = "baseline after 20 s idle"
    })
    $soakSamples | Export-Csv (Join-Path $out "soak.csv") -NoTypeInformation -Encoding UTF8

    $started = Get-Date
    $nextSample = $started.AddMinutes(1)
    $exited = $false

    while (((Get-Date) - $started).TotalMinutes -lt $Minutes) {
        Start-Sleep -Seconds 5
        if ($p.HasExited) {
            Add-Result "soak" @{ run = 1; metric = "exited_early"; value = [math]::Round(((Get-Date) - $started).TotalMinutes, 1); unit = "min"; condition = "process exited during soak" }
            $exited = $true
            break
        }

        if ((Get-Date) -ge $nextSample) {
            $metrics = Get-ProcessMetrics $p
            $soakSamples.Add([pscustomobject]@{
                minute = [math]::Round(((Get-Date) - $started).TotalMinutes, 1)
                working_set_mb = $metrics.working_set_mb; private_mb = $metrics.private_mb;
                handles = $metrics.handles; threads = $metrics.threads; note = "idle sample"
            })
            $soakSamples | Export-Csv (Join-Path $out "soak.csv") -NoTypeInformation -Encoding UTF8
            $nextSample = (Get-Date).AddMinutes(1)
        }
    }

    if ($exited) {
        Add-Result "soak" @{ run = 1; metric = "minutes_completed"; value = [math]::Round(((Get-Date) - $started).TotalMinutes, 1); unit = "min"; condition = "ended early" }
        return
    }

    $final = Get-ProcessMetrics $p
    Add-Result "soak" @{ run = 1; metric = "minutes"; value = $Minutes; unit = "min"; condition = "full shell hidden behind Deep cleanup; idle, no owner interaction" }
    Add-Result "soak" @{ run = 1; metric = "working_set_start"; value = $baselineMetrics.working_set_mb; unit = "MB"; condition = "20 s after start" }
    Add-Result "soak" @{ run = 1; metric = "working_set_end"; value = $final.working_set_mb; unit = "MB"; condition = "end of soak" }
    Add-Result "soak" @{ run = 1; metric = "private_start"; value = $baselineMetrics.private_mb; unit = "MB"; condition = "20 s after start" }
    Add-Result "soak" @{ run = 1; metric = "private_end"; value = $final.private_mb; unit = "MB"; condition = "end of soak" }
    Add-Result "soak" @{ run = 1; metric = "handles_start"; value = $baselineMetrics.handles; unit = "count"; condition = "20 s after start" }
    Add-Result "soak" @{ run = 1; metric = "handles_end"; value = $final.handles; unit = "count"; condition = "end of soak" }
    Add-Result "soak" @{ run = 1; metric = "threads_start"; value = $baselineMetrics.threads; unit = "count"; condition = "20 s after start" }
    Add-Result "soak" @{ run = 1; metric = "threads_end"; value = $final.threads; unit = "count"; condition = "end of soak" }

    Close-DevInstance $p | Out-Null
}

if (Test-Path $settingsPath) {
    Copy-Item $settingsPath $backupPath -Force
}

try {
    if ($Mode -in @("startup", "all")) { Invoke-StartupRuns $StartupRuns }
    if ($Mode -in @("idle", "all")) { Invoke-IdleRuns $IdleRuns }
    if ($Mode -in @("toolbar", "all")) { Invoke-ToolbarRuns $IdleRuns }
    if ($Mode -in @("scan", "all")) { Invoke-ScanRuns $ScanRuns }
    if ($Mode -in @("frame", "all")) { Invoke-FrameRuns $FrameRuns }
    if ($Mode -in @("soak", "all")) { Invoke-Soak $SoakMinutes }
} finally {
    Stop-DevFpm
    if (Test-Path $backupPath) {
        Copy-Item $backupPath $settingsPath -Force
        Remove-Item $backupPath -Force -ErrorAction SilentlyContinue
    }
    $results | Export-Csv (Join-Path $out "results.csv") -NoTypeInformation -Encoding UTF8
    if ($soakSamples.Count -gt 0) {
        $soakSamples | Export-Csv (Join-Path $out "soak.csv") -NoTypeInformation -Encoding UTF8
    }
}

$results | Format-Table -AutoSize
