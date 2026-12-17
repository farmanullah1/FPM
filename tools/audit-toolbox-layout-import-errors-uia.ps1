# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: Toolbox layout import validation errors and export in
    Light and Dark. Malformed JSON shows "Layout import failed: ...", an
    unsupported version or missing export file shows "Layout import unavailable:
    choose a valid exported layout.", the saved layout stays unchanged, and
    Export layout writes a Version 1 JSON file. Backs up and restores the dev
    settings, toolbox layout and layout export files.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-layout-import-errors-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ToolboxLayoutAuditWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr state);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public static IntPtr[] WindowsOf(uint wanted) {
        var handles = new List<IntPtr>();
        EnumWindows((handle, state) => {
            uint owner;
            GetWindowThreadProcessId(handle, out owner);
            if (owner == wanted && IsWindowVisible(handle)) handles.Add(handle);
            return true;
        }, IntPtr.Zero);
        return handles.ToArray();
    }
}
"@

$repoRoot = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path (Join-Path $repoRoot $ExePath)).Path
$outPath = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $outPath) | Out-Null
$dataDir = Join-Path $env:LOCALAPPDATA 'FPM-dev'
$settingsPath = Join-Path $dataDir 'settings.json'
$layoutPath = Join-Path $dataDir 'toolbox.layout.json'
$exportPath = Join-Path $dataDir 'toolbox.layout.export.json'
$backupSettings = Join-Path $repoRoot 'artifacts/settings-dev-backup-toolbox-layout.json'
$backupLayout = Join-Path $repoRoot 'artifacts/toolbox-layout-backup.json'
$backupExport = Join-Path $repoRoot 'artifacts/toolbox-layout-export-backup.json'

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 45) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [ToolboxLayoutAuditWin32]::WindowsOf([uint32]$ProcessId)) {
            try {
                $element = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
                if ($element.Current.Name -match $Pattern) { return $element }
            } catch { }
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

function Find-Button($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Find-ButtonLike($Window, [string]$Pattern) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    foreach ($b in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { if ([string]$b.Current.Name -match $Pattern) { return $b } } catch { }
    }
    return $null
}

function Wait-Button($Window, [string]$Name, [int]$TimeoutMs = 6000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $b = Find-Button $Window $Name
        if ($b) { return $b }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Select-Nav($Window, [string]$Name) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $pat = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pat)) { $pat.Select(); return $true }
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) { $pat.Invoke(); return $true }
    }
    return $false
}

function Invoke-Button($Button) {
    if (-not $Button) { throw 'Toolbox layout button not found' }
    $ip = $null
    if (-not $Button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
        throw "Button '$($Button.Current.Name)' has no InvokePattern"
    }
    $ip.Invoke()
}

function Get-Texts($Window) {
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Text)
    $list = New-Object System.Collections.Generic.List[string]
    foreach ($t in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        try { $list.Add([string]$t.Current.Name) } catch { }
    }
    return $list
}

function Wait-Text($Window, [scriptblock]$match, [int]$TimeoutMs = 5000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        foreach ($name in (Get-Texts $Window)) {
            if (& $match $name) { return $name }
        }
        Start-Sleep -Milliseconds 200
    }
    return $null
}

function Get-FileHashOrMissing([string]$Path) {
    if (-not (Test-Path $Path)) { return 'missing' }
    return (Get-FileHash -Path $Path -Algorithm SHA256).Hash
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

if (Test-Path $settingsPath) { Copy-Item $settingsPath $backupSettings -Force }
if (Test-Path $layoutPath) { Copy-Item $layoutPath $backupLayout -Force }
if (Test-Path $exportPath) { Copy-Item $exportPath $backupExport -Force }

try {
    foreach ($theme in @('Light', 'Dark')) {
        [void][ToolboxLayoutAuditWin32]::SetCursorPos(400, 10)
        $proc = $null
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList '--dev', '--no-splash', '--theme', $theme.ToLowerInvariant() -PassThru
            $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
            if (-not $win) { throw "FPM DEV did not appear ($theme)" }
            $hwnd = [IntPtr]$win.Current.NativeWindowHandle
            [void][ToolboxLayoutAuditWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
            [void][ToolboxLayoutAuditWin32]::SetForegroundWindow($hwnd)
            Start-Sleep -Milliseconds 1200

            $nav = $false
            for ($i = 0; $i -lt 12 -and -not $nav; $i++) {
                $nav = Select-Nav $win 'Toolbox'
                if (-not $nav) {
                    if ($i -eq 3) {
                        [void](Select-Nav $win 'Agents')
                        Start-Sleep -Milliseconds 200
                        [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                    }
                    Start-Sleep -Milliseconds 400
                }
            }
            if (-not $nav) { throw "Toolbox nav not found ($theme)" }
            Start-Sleep -Milliseconds 500

            $settingsExpander = Find-ByName $win 'Tools settings'
            if (-not $settingsExpander) { throw "Tools settings expander not found ($theme)" }
            $ep = $null
            if (-not $settingsExpander.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$ep)) {
                throw "Tools settings expander has no ExpandCollapsePattern ($theme)"
            }
            $ep.Expand()
            Start-Sleep -Milliseconds 400
            $editBtn = Find-ButtonLike $win '^Edit toolbar'
            if (-not $editBtn) { throw "Edit toolbar button not found ($theme)" }
            Invoke-Button $editBtn
            Start-Sleep -Milliseconds 700

            $importBtn = Wait-Button $win 'Import layout'
            $exportBtn = Wait-Button $win 'Export layout'
            if (-not $importBtn -or -not $exportBtn) { throw "Layout Import/Export buttons not found ($theme)" }

            $layoutHashBefore = Get-FileHashOrMissing $layoutPath
            $settingsHashBefore = Get-FileHashOrMissing $settingsPath

            [IO.File]::WriteAllText($exportPath, '{not valid json', [Text.Encoding]::UTF8)
            Invoke-Button $importBtn
            $failedText = Wait-Text $win { param($n) $n.StartsWith('Layout import failed:') }
            $layoutAfterMalformed = Get-FileHashOrMissing $layoutPath
            $settingsAfterMalformed = Get-FileHashOrMissing $settingsPath
            $malformedOk = ($null -ne $failedText) -and ($layoutAfterMalformed -eq $layoutHashBefore) -and
                           ($settingsAfterMalformed -eq $settingsHashBefore) -and (-not $proc.HasExited)
            Add-Row 'MalformedJsonImportRejected' $theme $malformedOk $proc "status='$failedText';layoutUnchanged=$($layoutAfterMalformed -eq $layoutHashBefore);settingsUnchanged=$($settingsAfterMalformed -eq $settingsHashBefore)"

            [IO.File]::WriteAllText($exportPath, '{"Version":2,"Entries":[]}', [Text.Encoding]::UTF8)
            Invoke-Button $importBtn
            $unavailableText = Wait-Text $win { param($n) $n -eq 'Layout import unavailable: choose a valid exported layout.' }
            Start-Sleep -Milliseconds 200
            $layoutAfterVersion = Get-FileHashOrMissing $layoutPath
            $versionOk = ($null -ne $unavailableText) -and ($layoutAfterVersion -eq $layoutHashBefore) -and (-not $proc.HasExited)
            Add-Row 'UnsupportedVersionRejected' $theme $versionOk $proc "status='$unavailableText';layoutUnchanged=$($layoutAfterVersion -eq $layoutHashBefore)"

            Remove-Item -Path $exportPath -Force -ErrorAction SilentlyContinue
            Invoke-Button $importBtn
            Start-Sleep -Milliseconds 300
            $missingText = Wait-Text $win { param($n) $n -eq 'Layout import unavailable: choose a valid exported layout.' }
            $layoutAfterMissing = Get-FileHashOrMissing $layoutPath
            $missingOk = ($null -ne $missingText) -and ($layoutAfterMissing -eq $layoutHashBefore) -and
                         (-not (Test-Path $exportPath)) -and (-not $proc.HasExited)
            Add-Row 'MissingExportFileRejected' $theme $missingOk $proc "status='$missingText';layoutUnchanged=$($layoutAfterMissing -eq $layoutHashBefore);exportStillMissing=$(-not (Test-Path $exportPath))"

            Invoke-Button $exportBtn
            $exportText = Wait-Text $win { param($n) $n.StartsWith('Toolbox layout exported to ') }
            $deadline = (Get-Date).AddSeconds(5)
            while (-not (Test-Path $exportPath) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 200 }
            $exportValid = $false
            $entryCount = 0
            if (Test-Path $exportPath) {
                try {
                    $json = Get-Content $exportPath -Raw | ConvertFrom-Json
                    $entryCount = @($json.Entries).Count
                    $exportValid = ($json.Version -eq 1) -and ($entryCount -gt 0)
                } catch {
                    $exportValid = $false
                }
            }
            $layoutAfterExport = Get-FileHashOrMissing $layoutPath
            $settingsAfterExport = Get-FileHashOrMissing $settingsPath
            $exportOk = ($null -ne $exportText) -and $exportValid -and
                        ($layoutAfterExport -eq $layoutHashBefore) -and
                        ($settingsAfterExport -eq $settingsHashBefore) -and (-not $proc.HasExited)
            Add-Row 'ExportWritesValidLayoutJson' $theme $exportOk $proc "status='$exportText';version1=$exportValid;entries=$entryCount;layoutUnchanged=$($layoutAfterExport -eq $layoutHashBefore);settingsUnchanged=$($settingsAfterExport -eq $settingsHashBefore)"
        } catch {
            Add-Row 'ToolboxLayoutImport' $theme $false $proc ($_.Exception.Message -replace ',', ';')
        } finally {
            if ($proc) { Stop-Instance $proc.Id }
        }
    }
} finally {
    if (Test-Path $backupSettings) {
        Copy-Item $backupSettings $settingsPath -Force
        Remove-Item $backupSettings -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path $backupLayout) {
        Copy-Item $backupLayout $layoutPath -Force
        Remove-Item $backupLayout -Force -ErrorAction SilentlyContinue
    } else {
        Remove-Item $layoutPath -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path $backupExport) {
        Copy-Item $backupExport $exportPath -Force
        Remove-Item $backupExport -Force -ErrorAction SilentlyContinue
    } else {
        Remove-Item $exportPath -Force -ErrorAction SilentlyContinue
    }
}

Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox layout import/export audit to $outPath"
