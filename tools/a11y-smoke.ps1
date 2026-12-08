param(
    [string]$ExePath = "app/src/PCManager/bin/Debug/net8.0-windows/FPM.exe",
    [string]$OutDir = "artifacts/v8-21b",
    [string[]]$ExtraArgs = @()
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$out = Join-Path $repoRoot $OutDir
New-Item -ItemType Directory -Force $out | Out-Null

function Get-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 45) {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $condition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $windows = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $condition)
        foreach ($window in $windows) {
            if ($window.Current.Name -eq $Title) { return $window }
        }
        Start-Sleep -Milliseconds 300
    }
    return $null
}

function Select-Named($Root, [string]$Name) {
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)
    foreach ($element in $matches) {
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

function Write-Snapshot($Root, [string]$Path) {
    $all = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add("ControlType | Name | AutomationId | ClassName | Focusable | Offscreen | Bounds")
    $focusable = 0
    $unnamed = 0
    foreach ($element in $all) {
        try {
            $current = $element.Current
            $name = ($current.Name -replace "[\r\n]+", " ").Trim()
            $bounds = $current.BoundingRectangle
            if ($current.IsKeyboardFocusable) {
                $focusable++
                if (-not $name) { $unnamed++ }
            }
            $lines.Add(("{0} | {1} | {2} | {3} | {4} | {5} | {6},{7} {8}x{9}" -f
                $current.ControlType.ProgrammaticName, $name, $current.AutomationId,
                $current.ClassName, $current.IsKeyboardFocusable, $current.IsOffscreen,
                [int]$bounds.X, [int]$bounds.Y, [int]$bounds.Width, [int]$bounds.Height))
        } catch { }
    }
    Set-Content -Path $Path -Value $lines -Encoding UTF8
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed }
}

function Record-TabOrder($Window, [string]$Path) {
    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add("step|control|name|inside")
    try { $Window.SetFocus() } catch { }
    Start-Sleep -Milliseconds 250
    for ($step = 1; $step -le 16; $step++) {
        [System.Windows.Forms.SendKeys]::SendWait("{TAB}")
        Start-Sleep -Milliseconds 120
        $focused = [System.Windows.Automation.AutomationElement]::FocusedElement
        if (-not $focused) {
            $lines.Add("$step|<none>|<none>|False")
            continue
        }
        $current = $focused.Current
        $cursor = $focused
        $inside = $false
        for ($depth = 0; $depth -lt 40 -and $cursor; $depth++) {
            if ($cursor.Equals($Window)) { $inside = $true; break }
            try {
                $cursor = [System.Windows.Automation.TreeWalker]::RawViewWalker.GetParent($cursor)
            } catch {
                break
            }
        }
        $lines.Add(("{0}|{1}|{2}|{3}" -f $step,
            $current.ControlType.ProgrammaticName,
            (($current.Name -replace "[\r\n]+", " ").Trim()), $inside))
    }
    Set-Content -Path $Path -Value $lines -Encoding UTF8
}

function Run-Surface([string]$Title, [string]$Snapshot, [string]$Keyboard, [string[]]$Arguments, [string]$View = "", [int]$WaitMs = 0) {
    $process = Start-Process -FilePath $exe -ArgumentList $Arguments -PassThru
    try {
        $window = Get-Window -ProcessId $process.Id -Title $Title
        if (-not $window) { throw "$Title did not appear." }
        if ($View) {
            if (-not (Select-Named $window $View)) { throw "The '$View' view was not found." }
            Start-Sleep -Milliseconds 1000
        }
        if ($WaitMs -gt 0) { Start-Sleep -Milliseconds $WaitMs }
        $snapshotPath = Join-Path $out $Snapshot
        $summary = Write-Snapshot $window $snapshotPath
        Record-TabOrder $window (Join-Path $out $Keyboard)
        Write-Host ("{0}: {1} elements, {2} focusable, {3} unnamed focusable" -f
            $Title, $summary.Total, $summary.Focusable, $summary.Unnamed)
        return $summary
    } finally {
        try { & $exe --dev --exit | Out-Null } catch { }
        Start-Sleep -Milliseconds 700
        if (-not $process.HasExited) {
            try { Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue } catch { }
        }
    }
}

$results = @()
$base = @("--dev", "--no-splash") + $ExtraArgs
$results += Run-Surface "FPM DEV" "a11y-home.txt" "keyboard-home.csv" $base
$results += Run-Surface "FPM DEV" "a11y-settings.txt" "keyboard-settings.csv" $base "Settings"
$cleanupArgs = @("--dev", "--no-splash", "--cleanup-smoke") + $ExtraArgs
$results += Run-Surface "FPM - Deep cleanup" "a11y-cleanup.txt" "keyboard-cleanup.csv" $cleanupArgs "" 9000

$summaryLines = $results | ForEach-Object {
    "{0}|{1}|{2}" -f $_.Total, $_.Focusable, $_.Unnamed
}
Set-Content -Path (Join-Path $out "a11y-summary.txt") -Value $summaryLines -Encoding UTF8

if ($results | Where-Object { $_.Unnamed -gt 0 }) {
    Write-Error "At least one core surface still has an unnamed focusable control."
    exit 1
}

Write-Host "Accessibility smoke passed."
exit 0
