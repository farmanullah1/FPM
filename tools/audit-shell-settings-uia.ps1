# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V10-R3-11 UIA probe for the FPM Rust shell Settings page, Home tips, Privacy report and
    Feedback page with an isolated FPM_DATA_DIR. Writes only inside the temp data folder; never
    clicks Open GitHub issue (no browser launch) and never opens a real data folder link.
#>
param(
    [string]$ExePath = 'rust/target/debug/fpm-app-shell.exe',
    [string]$OutCsv = 'artifacts/v10-r3-11-settings-uia.csv'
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

function Find-RegexName($Window, [string]$Pattern) {
    $any = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        $name = $el.Current.Name
        if ($name -and ($name -match $Pattern)) { return $el }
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
    return $false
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

function Open-Page($Window, [string]$RailName) {
    [void](Activate (Find-Control $Window $RailName 'Button'))
}

function Check-Toggle($Win, [string]$rowName, [string]$controlName, [string]$expectedStatus) {
    $box = Wait-For { Find-Control $Win $controlName 'CheckBox' } 8000
    if (-not $box) {
        Add-Row $rowName $false "checkbox missing: $controlName"
        return
    }
    $first = $box.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
    [void](Toggle $box)
    $status = Wait-For { Find-TextContaining $Win $expectedStatus } 6000
    Add-Row $rowName ($null -ne $status) ("status=" + $(if ($status) { $status.Current.Name } else { '' }))
    [void](Toggle $box)
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('fpm-r3-11-' + [Guid]::NewGuid().ToString('N'))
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

    $tipTitle = Wait-For { Find-ByName $win 'Switch between open windows' } 8000
    Add-Row 'home-tip-first' ($null -ne $tipTitle) ("title=" + $(if ($tipTitle) { $tipTitle.Current.Name } else { '' }))
    $tipBody = Find-TextContaining $win 'Win + Tab shows every open window'
    Add-Row 'home-tip-body' ($null -ne $tipBody) 'First tip body and link shown'
    [void](Activate (Find-Control $win 'Next tip' 'Button'))
    $secondTip = Wait-For { Find-ByName $win 'Scan once, clean once' } 6000
    Add-Row 'home-tip-next' ($null -ne $secondTip) 'Next tip shows the second tip'
    [void](Activate (Find-Control $win 'Hide tips on Home' 'Button'))
    $tipsGone = Wait-For { $null -eq (Find-ByName $win 'Scan once, clean once') } 6000
    Add-Row 'home-tip-hide' ($null -ne $tipsGone) 'Hide tips removed the tips card'

    Open-Page $win 'Settings'
    $search = Wait-For { Find-Control $win 'Search settings' 'Edit' } 10000
    Add-Row 'settings-search-box' ($null -ne $search) 'Settings search box shown'
    $general = Wait-For { Find-ByName $win 'General' } 8000
    Add-Row 'settings-general-section' ($null -ne $general) 'General section shown'
    $privacyHeading = Find-ByName $win 'Privacy & data'
    Add-Row 'settings-privacy-section' ($null -ne $privacyHeading) 'Privacy and data section shown'
    $aboutHeading = Find-ByName $win 'About & data'
    Add-Row 'settings-about-section' ($null -ne $aboutHeading) 'About and data section shown'

    if ($search) {
        [void](Set-Value $search 'quarantine')
        $searchStatus = Wait-For { Find-RegexName $win '^[0-9]+ section\(s\) match:' } 6000
        Add-Row 'settings-search-filter' ($null -ne $searchStatus) ("status=" + $(if ($searchStatus) { $searchStatus.Current.Name } else { '' }))
        [void](Set-Value $search 'zzzz-no-setting')
        $noneStatus = Wait-For { Find-TextContaining $win 'No section matches' } 6000
        Add-Row 'settings-search-none' ($null -ne $noneStatus) ("status=" + $(if ($noneStatus) { $noneStatus.Current.Name } else { '' }))
        [void](Set-Value $search '')
        Start-Sleep -Milliseconds 300
    } else {
        Add-Row 'settings-search-filter' $false 'search box missing'
        Add-Row 'settings-search-none' $false 'search box missing'
    }

    $threshold = Wait-For { Find-TextContaining $win 'Trim memory automatically above 75%' } 6000
    Add-Row 'settings-threshold-text' ($null -ne $threshold) ("text=" + $(if ($threshold) { $threshold.Current.Name } else { '' }))
    $consent = Wait-For { Find-Control $win 'Temporary files during Boost' 'ComboBox' } 6000
    Add-Row 'settings-temp-consent' ($null -ne $consent) 'Temp consent combo box shown'
    $quarantineText = Wait-For { Find-TextContaining $win 'Keeps quarantined files for 7 day(s), at most 2 GB.' } 6000
    Add-Row 'settings-quarantine-text' ($null -ne $quarantineText) 'Quarantine policy text shown'
    $notifications = Wait-For { Find-TextContaining $win 'Quiet mode and notification switches are not in the Rust settings file yet' } 6000
    Add-Row 'settings-notifications-honest' ($null -ne $notifications) 'Notifications section says why it is empty'
    Check-Toggle $win 'settings-smart-boost-toggle' 'Smart Boost' 'Smart Boost disabled.'

    $roots = 0
    $resets = 0
    $any = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($el in $any) {
        if ($el.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button -and
            $el.Current.Name -eq 'Reset section') { $resets++ }
        if ($el.Current.Name -eq 'Remember last page' -and
            $el.Current.ControlType -eq [System.Windows.Automation.ControlType]::CheckBox) { $roots++ }
    }
    Add-Row 'settings-reset-buttons' ($resets -ge 5) ("resetButtons=" + $resets)
    Add-Row 'settings-general-checkbox' ($roots -ge 1) ("rememberLastPage=" + $roots)

    $privacyRoot = Wait-For { Find-TextContaining $win 'Data folder:' } 15000
    Add-Row 'privacy-data-root' ($null -ne $privacyRoot) ("text=" + $(if ($privacyRoot) { $privacyRoot.Current.Name } else { '' }))
    $privacyCount = Wait-For { Find-RegexName $win '^[0-9]+ location\(s\) listed\.$' } 15000
    Add-Row 'privacy-location-count' ($null -ne $privacyCount) ("text=" + $(if ($privacyCount) { $privacyCount.Current.Name } else { '' }))
    $privacySettings = Wait-For { Find-TextContaining $win 'Appearance, Smart Boost, quarantine retention, quiet hours' } 8000
    Add-Row 'privacy-locations-list' ($null -ne $privacySettings) 'Location rows with retention and detail shown'
    $privacyNetwork = Wait-For { Find-TextContaining $win 'No request is made at launch or in the background' } 8000
    Add-Row 'privacy-network-text' ($null -ne $privacyNetwork) 'Network statement shown'
    $privacyStored = Wait-For { Find-TextContaining $win 'FPM stores no telemetry, no file contents' } 8000
    Add-Row 'privacy-not-stored-text' ($null -ne $privacyStored) 'Never stored statement shown'

    $aboutVersion = Wait-For { Find-RegexName $win '^Version [0-9]' } 8000
    Add-Row 'about-version' ($null -ne $aboutVersion) ("text=" + $(if ($aboutVersion) { $aboutVersion.Current.Name } else { '' }))
    $aboutLicence = Wait-For { Find-TextContaining $win 'Licence GPL-3.0-or-later' } 6000
    Add-Row 'about-licence' ($null -ne $aboutLicence) 'Licence line shown'
    $aboutDate = Wait-For { Find-TextContaining $win 'Build date' } 6000
    Add-Row 'about-build-date' ($null -ne $aboutDate) ("text=" + $(if ($aboutDate) { $aboutDate.Current.Name } else { '' }))

    [void](Activate (Find-Control $win 'Open help for this page' 'Button'))
    $helpSheet = Wait-For { Find-TextContaining $win 'Searchable preference groups, reset actions' } 6000
    Add-Row 'help-settings-topic' ($null -ne $helpSheet) 'Help sheet opened with the Settings topic'
    [void](Activate (Find-Control $win 'Close help' 'Button'))

    $language = Wait-For { Find-ByName $win 'Language' } 6000
    Add-Row 'settings-language-kept' ($null -ne $language) 'Language card still present on Settings'

    Open-Page $win 'Feedback'
    $preview = Wait-For { Find-TextContaining $win 'FPM version:' } 10000
    Add-Row 'feedback-diagnostic-preview' ($null -ne $preview) 'Redacted diagnostic preview shown'
    $privacyLine = Wait-For { Find-TextContaining $win 'Privacy: no user name, local path, settings value' } 8000
    Add-Row 'feedback-privacy-line' ($null -ne $privacyLine) 'Privacy line shown in the preview'
    $problem = Wait-For { Find-Control $win 'Problem type' 'ComboBox' } 8000
    Add-Row 'feedback-problem-type' ($null -ne $problem) 'Problem type combo box shown'
    $save = Find-Control $win 'Save local bundle' 'Button'
    $issue = Find-Control $win 'Open GitHub issue' 'Button'
    $disabled = ($save -and (-not $save.Current.IsEnabled)) -and ($issue -and (-not $issue.Current.IsEnabled))
    Add-Row 'feedback-actions-disabled' $disabled 'Save and Open issue disabled while the form is empty'
    $summary = Find-Control $win 'Summary' 'Edit'
    $description = Find-Control $win 'What happened' 'Edit'
    if ($summary -and $description -and $save) {
        [void](Set-Value $summary 'Scan list is empty')
        [void](Set-Value $description 'The list stays empty after Scan in this build.')
        $enabled = Wait-For {
            $s = Find-Control $win 'Save local bundle' 'Button'
            if ($s -and $s.Current.IsEnabled) { return $s }
            return $null
        } 5000
        Add-Row 'feedback-actions-enabled' ($null -ne $enabled) 'Save enabled after filling summary and description'
        [void](Activate $save)
        $saved = Wait-For { Find-TextContaining $win 'Saved the feedback bundle. Nothing was uploaded.' } 10000
        Add-Row 'feedback-save-bundle' ($null -ne $saved) ("status=" + $(if ($saved) { $saved.Current.Name } else { '' }))
        $feedbackDir = Join-Path $dataDir 'feedback'
        $bundle = $null
        if (Test-Path $feedbackDir) {
            $bundle = Get-ChildItem -Path $feedbackDir -Filter 'feedback-*.md' | Select-Object -First 1
        }
        $bundleOk = $false
        if ($bundle) {
            $text = Get-Content -Raw -Path $bundle.FullName
            $bundleOk = ($text -match '# FPM feedback') -and ($text -match 'Problem type: Bug or crash') -and
                ($text -match 'Redacted diagnostic summary') -and ($text -match 'Nothing in this folder was uploaded')
        }
        Add-Row 'feedback-bundle-file' $bundleOk ("file=" + $(if ($bundle) { $bundle.Name } else { 'missing' }))
        $screenshotNote = Wait-For { Find-TextContaining $win 'Optional PNG, JPEG or WebP up to 20 MB' } 5000
        Add-Row 'feedback-screenshot-hint' ($null -ne $screenshotNote) 'Screenshot hint shown'
    } else {
        Add-Row 'feedback-actions-enabled' $false 'Feedback fields missing'
        Add-Row 'feedback-save-bundle' $false 'Feedback fields missing'
        Add-Row 'feedback-bundle-file' $false 'Feedback fields missing'
        Add-Row 'feedback-screenshot-hint' $false 'Feedback fields missing'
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
