# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-04 UIA probe for the FPM Rust shell Storage (Disk analysis) and Files pages with an
    isolated FPM_DATA_DIR. Read-only checks: Storage map scan, treemap, growth watch report and
    export in the temp data dir, drive health rows, and Files scans against a temp folder. The
    deferred Recycle Bin move must change nothing.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-04-storage-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellStorageWin32 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
}
"@
[void][ShellStorageWin32]::SetProcessDPIAware()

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
            [System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-TextContaining($Window, [string]$Text) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $name = $el.Current.Name
        if ($name -and $name.IndexOf($Text, [System.StringComparison]::Ordinal) -ge 0) {
            return $el
        }
    }
    return $null
}

function Wait-For([scriptblock]$Probe, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $value = & $Probe
        if ($value) { return $value }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Click-Mouse($Element) {
    if (-not $Element) { return $false }
    $scroll = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ScrollItemPattern]::Pattern, [ref]$scroll)) {
        try { $scroll.ScrollIntoView() } catch { }
        Start-Sleep -Milliseconds 120
    }
    $rect = $Element.Current.BoundingRectangle
    if ($rect.IsEmpty) { return $false }
    $x = [int]($rect.Left + $rect.Width / 2)
    $y = [int]($rect.Top + $rect.Height / 2)
    [void][ShellStorageWin32]::SetCursorPos($x, $y)
    Start-Sleep -Milliseconds 80
    [ShellStorageWin32]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    [ShellStorageWin32]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 120
    return $true
}

function Activate($Element) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
        $pat.Invoke()
        return $true
    }
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pat)) {
        try { $Element.SetFocus() } catch { }
        Start-Sleep -Milliseconds 120
        [ShellStorageWin32]::keybd_event(0x20, 0, 0, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 50
        [ShellStorageWin32]::keybd_event(0x20, 0, 2, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 150
        return $true
    }
    return $false
}

function Set-Value($Element, [string]$Text) {
    if (-not $Element) { return $false }
    $pat = $null
    if ($Element.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pat)) {
        $pat.SetValue($Text)
        return $true
    }
    return $false
}

function List-Items($Window, [string]$ListName) {
    $list = Find-ByName $Window $ListName
    if ($null -eq $list) { return $null }
    if ($list.Current.ControlType -ne [System.Windows.Automation.ControlType]::List) { return $null }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::ListItem)
    return ,$list.FindAll([System.Windows.Automation.TreeScope]::Children, $cond)
}

function Start-Shell([string]$DataDir) {
    $env:FPM_DATA_DIR = $DataDir
    $proc = Start-Process -FilePath $exe -PassThru
    $script:launched = $proc
    $win = Find-Window $proc.Id 'FPM' 30
    if (-not $win) { throw "window FPM did not appear for $DataDir" }
    [void][ShellStorageWin32]::SetForegroundWindow($win.Current.NativeWindowHandle)
    $ready = Wait-For { Find-Control $win 'Home' 'Button' } 8000
    if (-not $ready) { throw "shell did not load for $DataDir" }
    return $win
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-04-' + [Guid]::NewGuid().ToString('N'))
$dataDir = Join-Path $tempRoot 'data'
$scanDir = Join-Path $tempRoot 'scan'
New-Item -ItemType Directory -Force $dataDir | Out-Null
New-Item -ItemType Directory -Force $scanDir | Out-Null
$largeFile = Join-Path $scanDir 'large.bin'
$dupOne = Join-Path $scanDir 'dup1.bin'
$dupTwo = Join-Path $scanDir 'dup2.bin'
foreach ($entry in @(
    @{ Path = $largeFile; Size = 110MB },
    @{ Path = $dupOne; Size = 2MB },
    @{ Path = $dupTwo; Size = 2MB })) {
    $stream = [System.IO.File]::Create($entry.Path)
    $stream.SetLength($entry.Size)
    $stream.Dispose()
}
$savedEnv = $env:FPM_DATA_DIR

try {
    $win = Start-Shell $dataDir
    $chooser = Wait-For { Find-ByName $win 'Choose your features' } 6000
    if ($chooser) {
        [void](Activate (Find-Control $win 'Save choices' 'Button'))
        [void](Wait-For { $null -eq (Find-ByName $win 'Choose your features') } 5000)
    }

    Add-Row 'disk-card-only-on-storage-page' ($null -eq (Find-Control $win 'Disk analysis' 'Text')) 'Home does not show the Disk analysis card'
    $storageNav = Wait-For { Find-Control $win 'Storage' 'Button' } 4000
    Add-Row 'storage-page-in-rail' ($null -ne $storageNav) 'Storage rail button present'
    [void](Activate $storageNav)
    Add-Row 'disk-card-shown' ($null -ne (Wait-For { Find-Control $win 'Disk analysis' 'Text' } 4000)) 'Disk analysis card appears on the Storage page'
    Add-Row 'map-tab-present' ($null -ne (Find-Control $win 'Disk analysis Map tab' 'Button')) 'Map tab button present'
    Add-Row 'treemap-tab-present' ($null -ne (Find-Control $win 'Disk analysis Treemap tab' 'Button')) 'Treemap tab button present'
    Add-Row 'growth-tab-present' ($null -ne (Find-Control $win 'Disk analysis Growth tab' 'Button')) 'Growth tab button present'
    Add-Row 'health-tab-present' ($null -ne (Find-Control $win 'Disk analysis Drive health tab' 'Button')) 'Drive health tab button present'
    Add-Row 'map-empty-before-scan' ($null -ne (Wait-For { Find-TextContaining $win 'Choose Scan folders to measure' } 4000)) 'Map shows the oracle empty text before the first scan'

    $up = Find-Control $win 'Go to the parent folder' 'Button'
    Add-Row 'map-up-disabled-at-root' (($null -ne $up) -and (-not $up.Current.IsEnabled)) 'Up button disabled at the drive root'
    Add-Row 'map-filter-present' ($null -ne (Find-Control $win 'Filter storage map folders' 'Edit')) 'Map filter input present'
    $scan = Find-Control $win 'Measure folder sizes' 'Button'
    Add-Row 'map-scan-button-present' (($null -ne $scan) -and $scan.Current.IsEnabled) 'Scan folders button present'
    [void](Activate $scan)
    $mapStatus = Wait-For {
        $el = Find-TextContaining $win 'Sizes come from file metadata. Nothing was changed.'
        if ($el) { $el } else { Find-TextContaining $win 'Nothing was measured; no sizes are shown.' }
    } 30000
    Add-Row 'map-scan-reports-status' ($null -ne $mapStatus) ("map status=" + $(if ($mapStatus) { $mapStatus.Current.Name } else { '' }))
    $mapSummary = Wait-For {
        $el = Find-TextContaining $win 'folder(s) measured under'
        if ($el) { $el } else { Find-TextContaining $win 'No folders with a measurable size under' }
    } 6000
    Add-Row 'map-summary-shown' ($null -ne $mapSummary) ("map summary=" + $(if ($mapSummary) { $mapSummary.Current.Name } else { '' }))
    $mapRows = List-Items $win 'Storage folders list'
    $mapRowCount = if ($null -ne $mapRows) { $mapRows.Count } else { -1 }
    Add-Row 'map-list-present' ($mapRowCount -ge 0) "map list count=$mapRowCount"

    [void](Activate (Find-Control $win 'Disk analysis Treemap tab' 'Button'))
    $treemapStatus = Wait-For {
        $el = Find-TextContaining $win 'measured folder(s).'
        if ($el) { $el } else { Find-TextContaining $win 'No measurable folders under the selected path.' }
    } 30000
    Add-Row 'treemap-measures' ($null -ne $treemapStatus) ("treemap status=" + $(if ($treemapStatus) { $treemapStatus.Current.Name } else { '' }))
    Add-Row 'treemap-breakdown-present' ($null -ne (Find-ByName $win 'Folder size breakdown')) 'Folder size breakdown list present'
    $treemapMeasure = Find-Control $win 'Measure treemap folders' 'Button'
    Add-Row 'treemap-measure-button-present' ($null -ne $treemapMeasure) 'Measure treemap folders button present'

    [void](Activate (Find-Control $win 'Disk analysis Growth tab' 'Button'))
    $growthStatus = Wait-For { Find-TextContaining $win 'Growth watch refreshed.' } 15000
    Add-Row 'growth-refresh-status' ($null -ne $growthStatus) 'Growth watch refreshed status shown'
    $snapshot = Wait-For { Find-TextContaining $win 'volume(s) watched.' } 8000
    Add-Row 'growth-snapshot-text' ($null -ne $snapshot) ("snapshot=" + $(if ($snapshot) { $snapshot.Current.Name } else { '' }))
    $growthRows = List-Items $win 'Growth watch volumes'
    $growthRowCount = if ($null -ne $growthRows) { $growthRows.Count } else { -1 }
    Add-Row 'growth-rows-present' ($growthRowCount -gt 0) "growth rows=$growthRowCount"
    $alerts = Find-TextContaining $win 'No alerts.'
    if (-not $alerts) { $alerts = Find-TextContaining $win 'FPM makes no change' }
    Add-Row 'growth-alerts-text' ($null -ne $alerts) 'Growth alerts line present'
    Add-Row 'growth-pause-control' ($null -ne (Find-Control $win 'Pause snapshot recording' 'CheckBox')) 'Pause snapshot recording checkbox present'
    Add-Row 'growth-retention-control' ($null -ne (Find-Control $win 'Keep snapshots for thirty days' 'ComboBox')) 'Retention combo box present'
    Add-Row 'growth-volume-control' ($null -ne (Find-Control $win 'Volume for limits' 'ComboBox')) 'Volume combo box present'
    Add-Row 'growth-minimum-field' ($null -ne (Find-Control $win 'Minimum free gigabytes' 'Edit')) 'Minimum free GB field present'
    Add-Row 'growth-apply-button' ($null -ne (Find-Control $win 'Apply volume limits' 'Button')) 'Apply limits button present'

    [void](Activate (Find-Control $win 'Export growth history' 'Button'))
    $exported = Wait-For { Find-TextContaining $win 'Exported to ' } 6000
    Add-Row 'growth-export-status' ($null -ne $exported) ("export status=" + $(if ($exported) { $exported.Current.Name } else { '' }))
    $exportFiles = @(Get-ChildItem -Path (Join-Path $dataDir 'storage\exports') -Filter 'growth-export-*.json' -ErrorAction SilentlyContinue)
    Add-Row 'growth-export-file-created' ($exportFiles.Count -ge 1) "export files=$($exportFiles.Count)"

    [void](Activate (Find-Control $win 'Clear growth history' 'Button'))
    $clearTitle = Wait-For { Find-Control $win 'Clear growth history?' 'Text' } 4000
    Add-Row 'growth-clear-confirm-shown' ($null -ne $clearTitle) 'Clear history asks for confirmation first'
    [void](Activate (Find-Control $win 'Clear history' 'Button'))
    $cleared = Wait-For { Find-TextContaining $win 'Growth history cleared.' } 6000
    Add-Row 'growth-clear-status' ($null -ne $cleared) 'Growth history cleared status shown'
    $zeroSnapshots = Wait-For { Find-TextContaining $win '0 snapshot(s) kept;' } 5000
    Add-Row 'growth-history-empty-after-clear' ($null -ne $zeroSnapshots) 'Snapshot counter is zero after clear'

    [void](Activate (Find-Control $win 'Disk analysis Drive health tab' 'Button'))
    $healthStatus = Wait-For {
        $el = Find-TextContaining $win 'physical drive(s) reported.'
        if ($el) { $el } else { Find-TextContaining $win 'No physical drive health data was reported.' }
    } 15000
    Add-Row 'health-refresh-status' ($null -ne $healthStatus) ("health status=" + $(if ($healthStatus) { $healthStatus.Current.Name } else { '' }))
    $healthRows = List-Items $win 'Drives list'
    $healthRowCount = if ($null -ne $healthRows) { $healthRows.Count } else { -1 }
    Add-Row 'health-rows-present' ($healthRowCount -gt 0) "drive rows=$healthRowCount"
    Add-Row 'health-fallback-fields' ($null -ne (Find-TextContaining $win 'Health: Healthy')) 'Drive health row uses the honest fixed-drive fallback fields'
    $trimText = Find-TextContaining $win 'TRIM: '
    Add-Row 'health-trim-line' ($null -ne $trimText) ("trim=" + $(if ($trimText) { $trimText.Current.Name } else { '' }))
    Add-Row 'health-refresh-button-present' ($null -ne (Find-Control $win 'Refresh physical drive health' 'Button')) 'Refresh physical drive health button present'

    [void](Activate (Find-Control $win 'Home' 'Button'))
    $diskGone = Wait-For { $null -eq (Find-Control $win 'Disk analysis' 'Text') } 3000
    Add-Row 'disk-card-hidden-off-page' ($null -ne $diskGone) 'Disk analysis card hidden after leaving Storage'

    [void](Activate (Find-Control $win 'Files' 'Button'))
    Add-Row 'files-card-shown' ($null -ne (Wait-For { Find-Control $win 'Files' 'Text' } 4000)) 'Files card appears on the Files page'
    Add-Row 'files-downloads-tab' ($null -ne (Find-Control $win 'Downloads tab' 'Button')) 'Downloads tab button present'
    Add-Row 'files-large-tab' ($null -ne (Find-Control $win 'Large files tab' 'Button')) 'Large files tab button present'
    Add-Row 'files-duplicates-tab' ($null -ne (Find-Control $win 'Duplicates tab' 'Button')) 'Duplicates tab button present'
    Add-Row 'files-downloads-filter' ($null -ne (Find-Control $win 'Downloads filter' 'ComboBox')) 'Downloads filter combo box present'
    Add-Row 'files-scan-button' ($null -ne (Find-Control $win 'Scan' 'Button')) 'Scan button present'

    [void](Activate (Find-Control $win 'Scan' 'Button'))
    $downloadsStatus = Wait-For {
        $el = Find-TextContaining $win 'Downloads scan complete (read-only).'
        if ($el) { $el } else { Find-TextContaining $win 'Downloads scan failed:' }
    } 20000
    Add-Row 'files-downloads-scan' ($null -ne $downloadsStatus) ("downloads status=" + $(if ($downloadsStatus) { $downloadsStatus.Current.Name } else { '' }))

    [void](Activate (Find-Control $win 'Large files tab' 'Button'))
    $chip = Wait-For { Find-Control $win 'Scan > 10 MB' 'Button' } 5000
    Add-Row 'files-threshold-chips' ($null -ne $chip) 'Large-file threshold chips present'
    [void](Set-Value (Find-Control $win 'Large files scan path' 'Edit') $scanDir)
    [void](Activate (Find-Control $win 'Scan' 'Button'))
    $largeStatus = Wait-For {
        $el = Find-TextContaining $win 'Large-file scan complete (read-only).'
        if ($el) { $el } else { Find-TextContaining $win 'Large-file scan failed:' }
    } 30000
    Add-Row 'files-large-scan' ($null -ne $largeStatus) ("large status=" + $(if ($largeStatus) { $largeStatus.Current.Name } else { '' }))
    $largeSummary = Wait-For { Find-TextContaining $win '1 files' } 5000
    Add-Row 'files-large-summary' ($null -ne $largeSummary) ("large summary=" + $(if ($largeSummary) { $largeSummary.Current.Name } else { '' }))
    $largeList = Find-ByName $win 'Large files list'
    $largeCheck = $null
    if ($largeList) {
        $checkCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::CheckBox)
        $largeCheck = $largeList.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $checkCond)
    }
    Add-Row 'files-large-row-present' ($null -ne $largeCheck) 'Large-file row with checkbox present'
    [void](Activate $largeCheck)
    $selection = Wait-For { Find-TextContaining $win '1 selected' } 5000
    Add-Row 'files-selection-summary' ($null -ne $selection) ("selection=" + $(if ($selection) { $selection.Current.Name } else { '' }))
    $reviewButton = Find-Control $win 'Move selected files to the Recycle Bin' 'Button'
    Add-Row 'files-review-button-enabled' (($null -ne $reviewButton) -and $reviewButton.Current.IsEnabled) 'Move selected to Recycle Bin button enabled with a tick'
    [void](Activate $reviewButton)
    $headline = Wait-For { Find-TextContaining $win 'Move 1 item(s) (' } 5000
    Add-Row 'files-review-headline' ($null -ne $headline) ("headline=" + $(if ($headline) { $headline.Current.Name } else { '' }))
    $preview = List-Items $win 'Review preview list'
    $previewCount = if ($null -ne $preview) { $preview.Count } else { -1 }
    Add-Row 'files-review-preview' ($previewCount -ge 1) "review lines=$previewCount"
    [void](Activate (Find-Control $win 'Confirm move to Recycle Bin' 'Button'))
    $deferred = Wait-For { Find-TextContaining $win 'Recycling files is unavailable in the Rust build; nothing was changed.' } 6000
    Add-Row 'files-recycle-deferred-honest' ($null -ne $deferred) 'Confirm reports that recycling is unavailable and nothing changed'
    Add-Row 'files-large-not-moved' (Test-Path $largeFile) 'Large file is still on disk after the deferred move'
    [void](Activate (Find-Control $win 'Clear file selection' 'Button'))
    $clearedSelection = Wait-For { Find-TextContaining $win 'Nothing selected' } 5000
    Add-Row 'files-clear-selection' ($null -ne $clearedSelection) 'Selection summary returns to Nothing selected'

    [void](Activate (Find-Control $win 'Duplicates tab' 'Button'))
    Add-Row 'files-keep-rule-present' ($null -ne (Wait-For { Find-Control $win 'Duplicate keep rule' 'ComboBox' } 5000)) 'Duplicate keep rule combo box present'
    [void](Set-Value (Find-Control $win 'Large files scan path' 'Edit') $scanDir)
    [void](Activate (Find-Control $win 'Scan' 'Button'))
    $duplicateStatus = Wait-For {
        $el = Find-TextContaining $win 'Duplicate scan complete (read-only).'
        if ($el) { $el } else { Find-TextContaining $win 'Duplicate scan failed:' }
    } 30000
    Add-Row 'files-duplicates-scan' ($null -ne $duplicateStatus) ("duplicates status=" + $(if ($duplicateStatus) { $duplicateStatus.Current.Name } else { '' }))
    $duplicateSummary = Wait-For { Find-TextContaining $win 'duplicate sets' } 5000
    Add-Row 'files-duplicates-summary' ($null -ne $duplicateSummary) ("duplicates summary=" + $(if ($duplicateSummary) { $duplicateSummary.Current.Name } else { '' }))
    $duplicateList = Find-ByName $win 'Duplicate groups list'
    $groupCheck = $null
    if ($duplicateList) {
        $checkCond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::CheckBox)
        $groupCheck = $duplicateList.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $checkCond)
    }
    Add-Row 'files-duplicate-group-present' ($null -ne $groupCheck) 'Duplicate group row with checkbox present'
    [void](Activate $groupCheck)
    $groupSelection = Wait-For { Find-TextContaining $win '1 selected' } 5000
    Add-Row 'files-duplicate-selection' ($null -ne $groupSelection) 'Duplicate group selection summary shown'

    [void](Activate (Find-Control $win 'Home' 'Button'))
    $filesGone = Wait-For { $null -eq (Find-Control $win 'Files' 'Text') } 3000
    Add-Row 'files-card-hidden-off-page' ($null -ne $filesGone) 'Files card hidden after leaving the Files page'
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
