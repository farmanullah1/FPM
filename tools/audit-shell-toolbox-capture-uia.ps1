# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-12 UIA probe for the FPM Rust shell Toolbox, Capture & Act, Home Capture & Act card
    and notification centre with an isolated FPM_DATA_DIR. Read-only: never deletes files, never
    runs cleanup; region capture only starts and cancels a temp screenshot.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-12-toolbox-capture-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Check,Result,Detail')
$failed = 0

function Add-Row([string]$check, [bool]$ok, [string]$detail) {
    $res = if ($ok) { 'PASS' } else { 'FAIL' }
    if (-not $ok) { $script:failed++ }
    $line = "$check,$res,$detail"
    $script:rows.Add($line)
    Write-Output $line
}

function Find-Window([int]$ProcessId, [string]$Title, [int]$TimeoutSeconds = 30) {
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

function Find-Control($Window, [string]$Name, [string]$TypeName) {
    $type = [System.Windows.Automation.ControlType]::$TypeName
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextContaining($Window, [string]$Text) {
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Text, [System.StringComparison]::Ordinal) -ge 0) {
            return $el
        }
    }
    return $null
}

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 8000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Activate($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pat)) {
        $pat.Expand()
        return $true
    }
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) {
        $pat.Select()
        return $true
    }
    return $false
}

function Find-AnyByName($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Toggle($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        $pat.Toggle()
        return $true
    }
    return $false
}

function Set-Value($Element, [string]$Value) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Value)
        return $true
    }
    return $false
}

function Skill([string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-12-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
New-Item -ItemType Directory -Force $dataDir | Out-Null
$savedEnv = $env:FPM_DATA_DIR
$script:launched = $null

try {
    $env:FPM_DATA_DIR = $dataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw 'window FPM did not appear' }
    $ready = Wait-For { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw 'shell did not load' }
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        [void](Activate (Find-Control $win 'Save choices' 'Button'))
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    # Home Capture & Act card
    $homeOpen = Wait-For { Find-Control $win 'Open Capture & Act' 'Button' } 8000
    Add-Row 'home-capture-card' ($null -ne $homeOpen) 'Open Capture & Act button shown on Home'
    $homeShortcut = Wait-For { Find-TextContaining $win 'Shortcut:' } 4000
    if (-not $homeShortcut) { $homeShortcut = Find-TextContaining $win 'No shortcut recorded' }
    Add-Row 'home-capture-shortcut' ($null -ne $homeShortcut) 'Home strip shows the shortcut preference'

    # Notifications
    $bell = Wait-For { Find-Control $win 'Notifications' 'Button' } 8000
    Add-Row 'notifications-bell' ($null -ne $bell) 'Header bell button shown'
    if ($bell) {
        [void](Activate $bell)
        $empty = Wait-For { Find-TextContaining $win 'No notifications yet' } 8000
        Add-Row 'notifications-empty' ($null -ne $empty) 'Empty notification history state shown'
        [void](Activate (Find-Control $win 'Mark all read' 'Button'))
        $marked = Wait-For { Find-TextContaining $win 'All notifications marked as read' } 8000
        Add-Row 'notifications-mark-read' ($null -ne $marked) 'Mark all read answered'
        [void](Activate (Find-Control $win 'Clear' 'Button'))
        $cleared = Wait-For { Find-TextContaining $win 'Notifications cleared' } 8000
        Add-Row 'notifications-clear' ($null -ne $cleared) 'Clear answered'
        [void](Activate (Find-Control $win 'Close notifications' 'Button'))
    } else {
        Add-Row 'notifications-empty' $false 'No bell button'
        Add-Row 'notifications-mark-read' $false 'No bell button'
        Add-Row 'notifications-clear' $false 'No bell button'
    }

    # Toolbox
    [void](Activate (Find-Control $win 'Toolbox' 'Button'))
    $toolsHeading = Wait-For { Find-TextContaining $win 'Everyday utilities and the desktop-toolbar controls' } 10000
    Add-Row 'toolbox-card' ($null -ne $toolsHeading) 'Toolbox card shown'
    $layoutHeading = Find-TextContaining $win 'One ring plus up to three metric lines'
    Add-Row 'toolbox-layout-card' ($null -ne $layoutHeading) 'Toolbar layout card shown'
    $preview = Wait-For { Find-TextContaining $win 'RAM ring' } 10000
    Add-Row 'toolbox-layout-preview' ($null -ne $preview) ("preview=" + $(if ($preview) { $preview.Current.Name } else { '' }))
    $openButtons = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::NameProperty, 'Open')))
    Add-Row 'toolbox-grid' ($openButtons.Count -ge 5) ("openButtons=" + $openButtons.Count)

    $floating = Wait-For { Find-Control $win 'Show floating toolbar' 'CheckBox' } 8000
    if ($floating) {
        [void](Toggle $floating)
        $note = Wait-For { Find-TextContaining $win 'Desktop toolbar shown in settings' } 8000
        Add-Row 'toolbox-floating-toolbar' ($null -ne $note) 'Floating toolbar preference saved with honest note'
    } else {
        Add-Row 'toolbox-floating-toolbar' $false 'Floating toolbar checkbox missing'
    }
    $selection = Wait-For { Find-Control $win 'Text selection toolbar' 'CheckBox' } 6000
    if ($selection) {
        [void](Toggle $selection)
        $selStatus = Wait-For { Find-TextContaining $win 'Text selection toolbar enabled' } 8000
        Add-Row 'toolbox-text-selection' ($null -ne $selStatus) 'Text selection preference saved with honest note'
    } else {
        Add-Row 'toolbox-text-selection' $false 'Text selection checkbox missing'
    }

    $shortcut = Find-Control $win 'Capture and Act shortcut' 'Edit'
    if ($shortcut) {
        [void](Set-Value $shortcut 'Bad')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Record shortcut' 'Button'))
        $bad = Wait-For { Find-TextContaining $win 'needs a modifier' } 8000
        Add-Row 'toolbox-shortcut-invalid' ($null -ne $bad) ("status=" + $(if ($bad) { $bad.Current.Name } else { '' }))
        [void](Set-Value $shortcut 'Ctrl+Alt+Shift+F11')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Record shortcut' 'Button'))
        $good = Wait-For { Find-TextContaining $win 'recorded. It is a preference' } 8000
        Add-Row 'toolbox-shortcut-valid' ($null -ne $good) ("status=" + $(if ($good) { $good.Current.Name } else { '' }))
        [void](Activate (Find-Control $win 'Clear shortcut' 'Button'))
        $clearedShortcut = Wait-For { Find-TextContaining $win 'Shortcut cleared' } 8000
        Add-Row 'toolbox-shortcut-clear' ($null -ne $clearedShortcut) 'Shortcut cleared'
    } else {
        Add-Row 'toolbox-shortcut-invalid' $false 'Shortcut edit missing'
        Add-Row 'toolbox-shortcut-valid' $false 'Shortcut edit missing'
        Add-Row 'toolbox-shortcut-clear' $false 'Shortcut edit missing'
    }

    $pin = Wait-For { Find-Control $win 'Pin' 'Button' } 6000
    if ($pin) {
        [void](Activate $pin)
        $pinned = Wait-For { Find-TextContaining $win 'pinned. It appears in the toolbar' } 8000
        Add-Row 'toolbox-pin' ($null -ne $pinned) ("status=" + $(if ($pinned) { $pinned.Current.Name } else { '' }))
    } else {
        Add-Row 'toolbox-pin' $false 'Pin button missing'
    }
    $hide = Wait-For { Find-Control $win 'Hide' 'Button' } 6000
    if ($hide) {
        [void](Activate $hide)
        $hidden = Wait-For { Find-TextContaining $win 'hidden. Use Restore hidden tools' } 8000
        Add-Row 'toolbox-hide' ($null -ne $hidden) ("status=" + $(if ($hidden) { $hidden.Current.Name } else { '' }))
        [void](Activate (Find-Control $win 'Restore hidden tools' 'Button'))
        $restored = Wait-For { Find-TextContaining $win 'Hidden tools restored' } 8000
        if (-not $restored) { $restored = Wait-For { Find-TextContaining $win 'restored' } 4000 }
        Add-Row 'toolbox-restore-hidden' ($null -ne $restored) ("status=" + $(if ($restored) { $restored.Current.Name } else { '' }))
    } else {
        Add-Row 'toolbox-hide' $false 'Hide button missing'
        Add-Row 'toolbox-restore-hidden' $false 'Hide button missing'
    }

    [void](Activate (Find-Control $win 'Text' 'Button'))
    $cleanerTool = Wait-For { Find-ByName $win 'Text cleaner' } 8000
    Add-Row 'toolbox-category-filter' ($null -ne $cleanerTool) 'Text category shows the Text cleaner tool'

    [void](Activate (Find-Control $win 'Reset layout' 'Button'))
    $resetLayout = Wait-For { Find-TextContaining $win 'Toolbox layout reset to defaults' } 8000
    Add-Row 'toolbox-layout-reset' ($null -ne $resetLayout) 'Layout reset'
    [void](Activate (Find-Control $win 'Export layout' 'Button'))
    $exportLayout = Wait-For { Find-TextContaining $win 'Toolbox layout exported to' } 8000
    Add-Row 'toolbox-layout-export' ($null -ne $exportLayout) ("status=" + $(if ($exportLayout) { $exportLayout.Current.Name } else { '' }))
    [void](Activate (Find-Control $win 'Import layout' 'Button'))
    $importLayout = Wait-For { Find-TextContaining $win 'Toolbox layout imported' } 8000
    Add-Row 'toolbox-layout-import' ($null -ne $importLayout) 'Layout imported from the export copy'

    # Capture & Act
    [void](Activate (Find-Control $win 'Capture & Act' 'Button'))
    $captureHeading = Wait-For { Find-TextContaining $win 'Capture a region, read text, pick colors' } 10000
    Add-Row 'capture-card' ($null -ne $captureHeading) 'Capture & Act card shown from the rail'
    [void](Activate (Find-AnyByName $win 'Text cleaner'))
    $cleanInput = Wait-For { Find-AnyByName $win 'Text to clean' } 8000
    if ($cleanInput) {
        [void](Set-Value $cleanInput '  hello   world  ')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Clean text' 'Button'))
        $cleanStatus = Wait-For { Find-TextContaining $win 'characters into' } 8000
        Add-Row 'capture-text-cleaner' ($null -ne $cleanStatus) ("status=" + $(if ($cleanStatus) { $cleanStatus.Current.Name } else { '' }))
    } else {
        Add-Row 'capture-text-cleaner' $false 'Text cleaner input missing'
    }

    [void](Activate (Find-AnyByName $win 'Unit converter'))
    $unitInput = Wait-For { Find-AnyByName $win 'Unit value' } 8000
    if ($unitInput) {
        [void](Set-Value $unitInput '1.5')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Convert' 'Button'))
        $unitStatus = Wait-For { Find-TextContaining $win ' = ' } 8000
        Add-Row 'capture-unit-converter' ($null -ne $unitStatus) ("status=" + $(if ($unitStatus) { $unitStatus.Current.Name } else { '' }))
        [void](Set-Value $unitInput 'abc')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Convert' 'Button'))
        $unitError = Wait-For { Find-TextContaining $win 'Enter a number and choose both units' } 8000
        Add-Row 'capture-unit-error' ($null -ne $unitError) 'Bad number shows the honest error'
    } else {
        Add-Row 'capture-unit-converter' $false 'Unit input missing'
        Add-Row 'capture-unit-error' $false 'Unit input missing'
    }

    [void](Activate (Find-AnyByName $win 'File hash checker'))
    $hashPath = Wait-For { Find-AnyByName $win 'File path' } 8000
    if ($hashPath) {
        [void](Set-Value $hashPath 'C:\FpmMissingFile9999.txt')
        Start-Sleep -Milliseconds 200
        [void](Activate (Find-Control $win 'Compute hashes' 'Button'))
        $hashStatus = Wait-For { Find-TextContaining $win 'Choose an existing file first' } 8000
        Add-Row 'capture-hash-missing-file' ($null -ne $hashStatus) 'Missing file shows the honest error'
    } else {
        Add-Row 'capture-hash-missing-file' $false 'Hash path input missing'
    }

    [void](Activate (Find-AnyByName $win 'OCR text & table'))
    $ocr = Wait-For { Find-TextContaining $win 'Windows OCR is not bound' } 8000
    Add-Row 'capture-ocr-unavailable' ($null -ne $ocr) 'OCR tab states the honest limit'

    [void](Activate (Find-AnyByName $win 'Focus timer'))
    $focusStatus = Wait-For { Find-TextContaining $win 'Focus timer is ready' } 8000
    Add-Row 'capture-focus-ready' ($null -ne $focusStatus) 'Focus timer ready'
    [void](Activate (Find-Control $win 'Start' 'Button'))
    $running = Wait-For { Find-TextContaining $win 'Focus is running' } 6000
    Add-Row 'capture-focus-start' ($null -ne $running) 'Focus timer running'
    [void](Activate (Find-Control $win 'Pause' 'Button'))
    $paused = Wait-For { Find-TextContaining $win 'is paused' } 6000
    Add-Row 'capture-focus-pause' ($null -ne $paused) 'Focus timer paused'
    [void](Activate (Find-Control $win 'Reset' 'Button'))
    $reset = Wait-For { Find-TextContaining $win 'Focus timer is ready' } 6000
    Add-Row 'capture-focus-reset' ($null -ne $reset) 'Focus timer reset'

    $regionTab = Find-Control $win 'Capture & Act' 'TabItem'
    if (-not $regionTab) { $regionTab = Find-AnyByName $win 'Capture & Act' }
    [void](Activate $regionTab)
    Start-Sleep -Milliseconds 500
    [void](Activate (Find-AnyByName $win 'Capture region'))
    $overlayCancel = Wait-For { Find-Control $win 'Cancel screen capture' 'Button' } 30000
    $captured = Find-TextContaining $win 'Screen captured'
    $hint = Wait-For { Find-TextContaining $win 'Drag a region' } 10000
    Add-Row 'capture-region-overlay' (($null -ne $overlayCancel) -and ($null -ne $hint)) ("hint=" + $(if ($hint) { $hint.Current.Name } else { '' }) + " captured=" + $(if ($captured) { 'yes' } else { 'no' }))
    if ($overlayCancel) {
        [void](Activate $overlayCancel)
        $closed = Wait-For { $null -eq (Find-Control $win 'Cancel screen capture' 'Button') } 6000
        Add-Row 'capture-region-cancel' ($null -ne $closed) 'Overlay closed and temp capture dropped'
    } else {
        Add-Row 'capture-region-cancel' $false 'Overlay never appeared'
    }
}
finally {
    try { if ($script:launched -and -not $script:launched.HasExited) { $script:launched.Kill() } } catch { }
    Start-Sleep -Milliseconds 400
    if ($null -eq $savedEnv) { Remove-Item Env:\FPM_DATA_DIR -ErrorAction SilentlyContinue } else { $env:FPM_DATA_DIR = $savedEnv }
    Remove-Item -Recurse -Force $tempRoot -ErrorAction SilentlyContinue
}

$rows | Set-Content -Encoding UTF8 $outPath
Write-Output ("RESULT failed=" + $failed + " csv=" + $outCsv)
if ($failed -gt 0) { exit 1 }
