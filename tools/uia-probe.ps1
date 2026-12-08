param(
    [string]$View = "Home",
    [string]$OutFile = "",
    [switch]$NoLaunch,
    [string]$ExePath = "",
    [string]$WindowTitle = "FPM DEV",
    [string[]]$ExtraArgs = @(),
    [int]$TimeoutSeconds = 60
)

# v8.2 V8-00b: UI Automation probe for the dev instance only. It finds the window by the
# deterministic "FPM DEV" title (set by FPM.exe --dev), never by process name alone, so a
# production FPM window can never be inspected or clicked by accident.

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot

if (-not $OutFile) {
    $OutFile = Join-Path $repoRoot "artifacts\uia\probe-$($View.ToLowerInvariant()).txt"
}

function Resolve-DevExe {
    param([string]$Preferred)
    if ($Preferred -and (Test-Path $Preferred)) { return (Resolve-Path $Preferred).Path }
    $candidate = Get-ChildItem -Path (Join-Path $repoRoot "app\artifacts\dev") -Recurse -Filter "FPM.exe" -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -notmatch '\\obj\\' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $candidate) {
        throw "No dev build found under app\artifacts\dev. Run tools\capture-matrix.ps1 once (it builds the dev instance) or build with -p:BaseOutputPath=app/artifacts/dev/."
    }
    return $candidate.FullName
}

function Find-DevWindow {
    param([int]$ProcessId, [int]$TimeoutSeconds, [string]$Title)
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        $condition = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $ProcessId)
        $windows = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $condition)
        foreach ($window in $windows) {
            if ($window.Current.Name -eq $Title) { return $window }
        }
        Start-Sleep -Milliseconds 400
    }
    return $null
}

function Invoke-NamedElement {
    param($Root, [string]$Name)
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $matches = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)
    foreach ($element in $matches) {
        try {
            $element.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
            return $true
        } catch {
            try {
                $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                return $true
            } catch { }
        }
    }
    return $false
}

$startedHere = $false
$proc = $null

try {
    $existing = @(Get-Process FPM -ErrorAction SilentlyContinue |
        Where-Object { $_.MainWindowTitle -eq "FPM DEV" })

    if ($existing.Count -gt 0) {
        $proc = $existing[0]
        Write-Host "Using the running dev instance (pid $($proc.Id))."
    } elseif ($NoLaunch) {
        throw "No FPM DEV window is running and -NoLaunch was given."
    } else {
        $exe = Resolve-DevExe $ExePath
        $proc = Start-Process -FilePath $exe -ArgumentList (@("--dev", "--no-splash") + $ExtraArgs) -PassThru
        $startedHere = $true
        Write-Host "Started dev instance (pid $($proc.Id)) from $exe."
    }

    $window = Find-DevWindow -ProcessId $proc.Id -TimeoutSeconds $TimeoutSeconds -Title $WindowTitle
    if (-not $window) {
        throw "The dev window titled '$WindowTitle' did not appear within $TimeoutSeconds s."
    }

    if ($View) {
        if (-not (Invoke-NamedElement -Root $window -Name $View)) {
            throw "The view '$View' was not found in the dev window."
        }
        Start-Sleep -Milliseconds 1200
    }

    $elements = $window.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)

    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add("FPM dev UIA probe")
    $lines.Add("view: $View")
    $lines.Add("window: $($window.Current.Name)")
    $lines.Add("pid: $($proc.Id)")
    $lines.Add("elements: $($elements.Count)")
    $lines.Add("")
    $lines.Add("ControlType | Name | AutomationId | Enabled | Focusable | Bounds")

    $named = 0
    foreach ($element in $elements) {
        try {
            $current = $element.Current
            $bounds = $current.BoundingRectangle
            $name = ($current.Name -replace "[\r\n]+", " ").Trim()
            if ($name) { $named++ }
            $lines.Add(("{0} | {1} | {2} | {3} | {4} | {5},{6} {7}x{8}" -f `
                $current.ControlType.ProgrammaticName, $name, $current.AutomationId,
                $current.IsEnabled, $current.IsKeyboardFocusable,
                [int]$bounds.X, [int]$bounds.Y, [int]$bounds.Width, [int]$bounds.Height))
        } catch {
            # An element can disappear between enumeration and reading; skip it.
        }
    }

    New-Item -ItemType Directory -Force (Split-Path -Parent $OutFile) | Out-Null
    Set-Content -Path $OutFile -Value $lines -Encoding UTF8

    Write-Host "Probe wrote $($lines.Count - 7) element rows ($named named) to $OutFile"
    if ($named -lt 10) {
        throw "Only $named named elements were found; the window may not have rendered."
    }
    exit 0
} catch {
    Write-Error $_
    exit 1
} finally {
    if ($startedHere -and $proc -and -not $proc.HasExited) {
        try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
    }
}
