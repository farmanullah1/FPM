# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    V9-97 UIA probe: open each local Toolbox panel from the Toolbox page, measure its
    focusable and unnamed elements, then close it without running any tool action.
#>
param(
    [string]$ExePath = 'app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe',
    [string]$OutCsv = 'artifacts/v9-97-toolbox-panels-uia.csv'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ToolboxPanelWin32 {
    public delegate bool EnumProc(IntPtr handle, IntPtr state);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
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

$tools = @(
    @{ Title = 'OCR text & table'; Window = 'OCR text & table' },
    @{ Title = 'Text cleaner'; Window = 'Text cleaner' },
    @{ Title = 'Color picker'; Window = 'Color picker' },
    @{ Title = 'File hash checker'; Window = 'File hash checker' },
    @{ Title = 'Image resize & convert'; Window = 'Image resize & convert' },
    @{ Title = 'Unit converter'; Window = 'Unit converter' },
    @{ Title = 'Focus timer'; Window = 'Focus timer' }
)

function Find-Window([int]$ProcessId, [string]$Pattern, [int]$TimeoutSeconds = 35) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($handle in [ToolboxPanelWin32]::WindowsOf([uint32]$ProcessId)) {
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

function Find-Control($Window, [string]$Name, $ControlType) {
    $conds = New-Object System.Windows.Automation.AndCondition(
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $Name)),
        (New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ControlType)))
    return $Window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $conds)
}

function Find-TextMatch($Window, [string]$Pattern) {
    try {
        $cond = New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Text)
        foreach ($el in $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
            if ($el.Current.Name -match $Pattern) { return $el.Current.Name }
        }
    } catch { }
    return $null
}

function Wait-TextMatch($Window, [string]$Pattern, [int]$TimeoutMs = 4000) {
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $t = Find-TextMatch $Window $Pattern
        if ($t) { return $t }
        Start-Sleep -Milliseconds 150
    }
    return $null
}

function Click-Tool($Window, [string]$Title) {
    $list = Find-ByName $Window 'Toolbox tools list'
    if (-not $list) { return $false }
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Title)
    foreach ($el in $list.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)) {
        $ip = $null
        if ($el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$ip)) {
            $ip.Invoke()
            return $true
        }
    }
    return $false
}

function Measure-Panel($Window) {
    $all = $Window.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $focusable = 0; $unnamed = 0
    $details = New-Object System.Collections.Generic.List[string]
    foreach ($el in $all) {
        try {
            $c = $el.Current
            if ($c.IsKeyboardFocusable) {
                $focusable++
                if ([string]::IsNullOrWhiteSpace($c.Name)) {
                    $unnamed++
                    $details.Add("$($c.ControlType.ProgrammaticName)/id=$($c.AutomationId)")
                }
            }
        } catch { }
    }
    return [pscustomobject]@{ Total = $all.Count; Focusable = $focusable; Unnamed = $unnamed; Details = ($details -join ' | ') }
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

function Stop-Instance([int]$ProcessId) {
    try { & $exe --dev --exit | Out-Null } catch { }
    Start-Sleep -Milliseconds 500
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($p -and -not $p.HasExited) { Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue }
}

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('Tool,Theme,Result,Focusable,UnnamedFocusable,TotalElements,Note')
$hashSample = Join-Path $repoRoot 'artifacts/hash-audit-sample.txt'
Set-Content -Path $hashSample -Value 'fpm-v9-97-hash-check' -Encoding ASCII -NoNewline
$expectedSha = '6d540ce072d6b073634bd4f977ede34c03aad67d3d365a4fdc4e5c071e2a4617'

function Add-Row([string]$tool, [string]$theme, [string]$result, $m, [string]$note = '') {
    $line = "$tool,$theme,$result,$($m.Focusable),$($m.Unnamed),$($m.Total),$note"
    $rows.Add($line)
    Write-Output $line
}

foreach ($theme in @('Light', 'Dark')) {
    [void][ToolboxPanelWin32]::SetCursorPos(400, 10)
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exe -ArgumentList '--dev','--no-splash','--theme',$theme.ToLowerInvariant() -PassThru
        $win = Find-Window -ProcessId $proc.Id -Pattern '^FPM DEV$' -TimeoutSeconds 45
        if (-not $win) { throw "FPM DEV did not appear ($theme)" }
        $hwnd = [IntPtr]$win.Current.NativeWindowHandle
        [void][ToolboxPanelWin32]::SetWindowPos($hwnd, [IntPtr]::Zero, 40, 40, 1280, 900, 0x0040)
        [void][ToolboxPanelWin32]::SetForegroundWindow($hwnd)
        Start-Sleep -Milliseconds 1500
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

        foreach ($tool in $tools) {
            $panel = $null
            try {
                if (-not (Click-Tool $win $tool.Title)) {
                    Add-Row $tool.Title $theme 'FAIL' ([pscustomobject]@{ Total=0;Focusable=0;Unnamed=0 }) 'tool button not found'
                    continue
                }
                $pattern = '^' + [regex]::Escape($tool.Window) + '$|^FPM - ' + [regex]::Escape($tool.Window) + '$'
                $panel = Find-Window -ProcessId $proc.Id -Pattern $pattern -TimeoutSeconds 12
                if (-not $panel) {
                    Add-Row $tool.Title $theme 'FAIL' ([pscustomobject]@{ Total=0;Focusable=0;Unnamed=0 }) 'panel window did not open'
                    continue
                }
                Start-Sleep -Milliseconds 300
                $m = Measure-Panel $panel
                $ok = ($m.Unnamed -eq 0)
                Add-Row $tool.Title $theme $(if ($ok) { 'PASS' } else { 'FAIL' }) $m $m.Details
                if ($tool.Title -eq 'Text cleaner') {
                    $note = ''
                    $actionOk = $false
                    $input = Find-ByName $panel 'Text to clean'
                    $output = Find-ByName $panel 'Cleaned text'
                    $clean = Find-ByName $panel 'Clean'
                    if ($input -and $output -and $clean) {
                        $ivp = $null; $ovp = $null; $cip = $null
                        if ($input.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ivp) -and
                            $output.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ovp) -and
                            $clean.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cip)) {
                            $ivp.SetValue('  hello   world  ')
                            $cip.Invoke()
                            Start-Sleep -Milliseconds 250
                            $result = $ovp.Current.Value
                            $actionOk = ($result -eq 'hello world')
                            $note = "input='  hello   world  ' -> output='$result' (expected 'hello world')"
                        } else {
                            $note = 'missing Value or Invoke pattern'
                        }
                    } else {
                        $note = "input=$([bool]$input);output=$([bool]$output);clean=$([bool]$clean)"
                    }
                    Add-Row 'Text cleaner action' $theme $(if ($actionOk) { 'PASS' } else { 'FAIL' }) $m $note

                    # Options: Remove line breaks + UPPER CASE, then reset to Keep case and breaks kept.
                    $optNote = ''
                    $optOk = $false
                    $rb = Find-ByName $panel 'Remove line breaks'
                    $case = Find-ByName $panel 'Text case'
                    if ($input -and $output -and $clean -and $rb -and $case) {
                        $itp = $null; $ovp2 = $null; $cip2 = $null; $tgp = $null
                        if ($input.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$itp) -and
                            $output.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ovp2) -and
                            $clean.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cip2) -and
                            $rb.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$tgp)) {
                            if ($tgp.Current.ToggleState -ne [System.Windows.Automation.ToggleState]::On) { $tgp.Toggle() }
                            # ComboBox popup items are outside the panel UIA tree; select with the closed list.
                            [void][ToolboxPanelWin32]::SetForegroundWindow([IntPtr]$panel.Current.NativeWindowHandle)
                            $case.SetFocus()
                            Start-Sleep -Milliseconds 150
                            [System.Windows.Forms.SendKeys]::SendWait('{HOME}')
                            Start-Sleep -Milliseconds 100
                            [System.Windows.Forms.SendKeys]::SendWait('{DOWN}{DOWN}')
                            Start-Sleep -Milliseconds 200
                            $itp.SetValue("  hello `n world  ")
                            $cip2.Invoke()
                            Start-Sleep -Milliseconds 250
                            $optResult = $ovp2.Current.Value
                            $optDisplay = ($optResult -replace "`r", '<CR>' -replace "`n", '<LF>')
                            $optOk = ($optResult -eq 'HELLO WORLD')
                            $optNote = "removeBreaks=on;case selected by 2 Down from Home;output='$optDisplay' (expected 'HELLO WORLD')"
                            # Reset the draft options so the panel is left as opened.
                            $case.SetFocus()
                            Start-Sleep -Milliseconds 100
                            [System.Windows.Forms.SendKeys]::SendWait('{HOME}')
                            Start-Sleep -Milliseconds 150
                            if ($tgp.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) { $tgp.Toggle() }
                        } else {
                            $optNote = 'missing pattern for options'
                        }
                    } else {
                        $optNote = "controls: input=$([bool]$input);rb=$([bool]$rb);case=$([bool]$case)"
                    }
                    Add-Row 'Text cleaner options' $theme $(if ($optOk) { 'PASS' } else { 'FAIL' }) $m $optNote
                }
                if ($tool.Title -eq 'Unit converter') {
                    $valueBox = Find-Control $panel 'Value' ([System.Windows.Automation.ControlType]::Edit)
                    $convert = Find-Control $panel 'Convert' ([System.Windows.Automation.ControlType]::Button)
                    $vpat = $null; $cpat = $null
                    if ($valueBox -and $convert -and
                        $valueBox.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$vpat) -and
                        $convert.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cpat)) {
                        $vpat.SetValue('1')
                        $cpat.Invoke()
                        Start-Sleep -Milliseconds 250
                        $okText = Find-TextMatch $panel '^1 Metres = 0\.001 Kilometres$'
                        Add-Row 'Unit converter action' $theme $(if ($okText) { 'PASS' } else { 'FAIL' }) $m "1 Metres -> Kilometres; status='$okText' (expected '1 Metres = 0.001 Kilometres')"
                        $vpat.SetValue('abc')
                        $cpat.Invoke()
                        Start-Sleep -Milliseconds 250
                        $errText = Find-TextMatch $panel '^Enter a number and choose both units\.$'
                        Add-Row 'Unit converter error' $theme $(if ($errText) { 'PASS' } else { 'FAIL' }) $m "value='abc'; status='$errText' (expected 'Enter a number and choose both units.')"
                    } else {
                        Add-Row 'Unit converter action' $theme 'FAIL' $m "controls: value=$([bool]$valueBox);convert=$([bool]$convert)"
                    }
                }
                if ($tool.Title -eq 'File hash checker') {
                    $pathBox = Find-Control $panel 'File path' ([System.Windows.Automation.ControlType]::Edit)
                    $expectedBox = Find-Control $panel 'Expected hash' ([System.Windows.Automation.ControlType]::Edit)
                    $shaBox = Find-Control $panel 'SHA-256' ([System.Windows.Automation.ControlType]::Edit)
                    $calc = Find-Control $panel 'Calculate hashes' ([System.Windows.Automation.ControlType]::Button)
                    $pp = $null; $ep = $null; $sp = $null; $cp = $null
                    if ($pathBox -and $expectedBox -and $shaBox -and $calc -and
                        $pathBox.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pp) -and
                        $expectedBox.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$ep) -and
                        $shaBox.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$sp) -and
                        $calc.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$cp)) {
                        $pp.SetValue($hashSample)
                        $ep.SetValue('')
                        $cp.Invoke()
                        $calcText = Wait-TextMatch $panel '^Hashes calculated\. Paste a value to compare\.$' 4000
                        $gotSha = $sp.Current.Value
                        $calcOk = ($calcText -and $gotSha -eq $expectedSha)
                        Add-Row 'File hash calculate' $theme $(if ($calcOk) { 'PASS' } else { 'FAIL' }) $m "sha256=$gotSha; status='$calcText' (expected $expectedSha)"
                        $ep.SetValue($expectedSha.ToUpperInvariant())
                        $cp.Invoke()
                        $matchText = Wait-TextMatch $panel '^The pasted hash matches this file\.$' 4000
                        Add-Row 'File hash match' $theme $(if ($matchText) { 'PASS' } else { 'FAIL' }) $m "pasted SHA-256 upper case; status='$matchText'"
                        $ep.SetValue('0000000000000000000000000000000000000000000000000000000000000000')
                        $cp.Invoke()
                        $missText = Wait-TextMatch $panel '^The pasted hash does not match this file\.$' 4000
                        Add-Row 'File hash mismatch' $theme $(if ($missText) { 'PASS' } else { 'FAIL' }) $m "pasted wrong SHA-256; status='$missText'"
                        $pp.SetValue((Join-Path $repoRoot 'artifacts/no-such-file-v9-97.txt'))
                        $ep.SetValue('')
                        $cp.Invoke()
                        $missingText = Wait-TextMatch $panel '^Choose an existing file first\.$' 3000
                        Add-Row 'File hash missing' $theme $(if ($missingText) { 'PASS' } else { 'FAIL' }) $m "missing path; status='$missingText' (expected 'Choose an existing file first.')"
                    } else {
                        Add-Row 'File hash calculate' $theme 'FAIL' $m "controls: path=$([bool]$pathBox);expected=$([bool]$expectedBox);sha=$([bool]$shaBox);calc=$([bool]$calc)"
                    }
                }
                if ($tool.Title -eq 'Image resize & convert') {
                    $resizeBtn = Find-Control $panel 'Resize and save' ([System.Windows.Automation.ControlType]::Button)
                    $rp2 = $null
                    if ($resizeBtn -and $resizeBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$rp2)) {
                        $rp2.Invoke()
                        $resizeErr = Wait-TextMatch $panel '^Choose an existing image first\.$' 3000
                        Add-Row 'Image resize missing' $theme $(if ($resizeErr) { 'PASS' } else { 'FAIL' }) $m "empty input; status='$resizeErr'"

                        $sampleIn = Join-Path $env:TEMP 'v9-97-resize-input.png'
                        $sampleOut = Join-Path $env:TEMP 'v9-97-resize-input-resized.png'
                        Remove-Item $sampleIn, $sampleOut -Force -ErrorAction SilentlyContinue
                        Add-Type -AssemblyName System.Drawing
                        $bmp = New-Object System.Drawing.Bitmap(40, 20)
                        try { $bmp.Save($sampleIn, [System.Drawing.Imaging.ImageFormat]::Png) } finally { $bmp.Dispose() }
                        try {
                            $browseBtn = Find-Control $panel 'Browse' ([System.Windows.Automation.ControlType]::Button)
                            $bp = $null
                            if ($browseBtn -and $browseBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$bp)) {
                                $bp.Invoke()
                                $dlg = Find-Window $proc.Id '^Choose an image$' 8
                                if ($dlg) {
                                    $dh = [IntPtr]$dlg.Current.NativeWindowHandle
                                    [void][ToolboxPanelWin32]::SetForegroundWindow($dh)
                                    Start-Sleep -Milliseconds 350
                                    [System.Windows.Forms.SendKeys]::SendWait('%n')
                                    Start-Sleep -Milliseconds 250
                                    [System.Windows.Forms.SendKeys]::SendWait($sampleIn)
                                    Start-Sleep -Milliseconds 250
                                    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
                                    $deadline = (Get-Date).AddSeconds(6)
                                    while ((Get-Date) -lt $deadline -and (Find-Window $proc.Id '^Choose an image$' 1)) {
                                        Start-Sleep -Milliseconds 150
                                    }
                                }
                            }
                            Start-Sleep -Milliseconds 300
                            $editCond = New-Object System.Windows.Automation.PropertyCondition(
                                [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
                                [System.Windows.Automation.ControlType]::Edit)
                            foreach ($ed in $panel.FindAll([System.Windows.Automation.TreeScope]::Descendants, $editCond)) {
                                $edPat = $null
                                if ($ed.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$edPat) -and
                                    $edPat.Current.Value -eq '1920') {
                                    $edPat.SetValue('20')
                                    break
                                }
                            }
                            $rp2.Invoke()
                            $resizeOkText = Wait-TextMatch $panel 'Saved|Resized|px' 5000
                            $outExists = Test-Path $sampleOut
                            $outDims = ''
                            if ($outExists) {
                                $outBmp = [System.Drawing.Image]::FromFile($sampleOut)
                                try { $outDims = "$($outBmp.Width)x$($outBmp.Height)" } finally { $outBmp.Dispose() }
                            }
                            $happyOk = $outExists -and ($outDims -eq '20x10') -and [bool]$resizeOkText
                            Add-Row 'Image resize happy' $theme $(if ($happyOk) { 'PASS' } else { 'FAIL' }) $m "outExists=$outExists; dims=$outDims; status='$resizeOkText'"
                        } finally {
                            Remove-Item $sampleIn, $sampleOut -Force -ErrorAction SilentlyContinue
                        }
                    } else {
                        Add-Row 'Image resize missing' $theme 'FAIL' $m "controls: resize=$([bool]$resizeBtn)"
                    }
                }
                if ($tool.Title -eq 'Focus timer') {
                    $minutesBox = Find-Control $panel 'Minutes' ([System.Windows.Automation.ControlType]::Edit)
                    $startBtn = Find-Control $panel 'Start' ([System.Windows.Automation.ControlType]::Button)
                    $pauseBtn = Find-Control $panel 'Pause / resume' ([System.Windows.Automation.ControlType]::Button)
                    $resetBtn = Find-Control $panel 'Reset' ([System.Windows.Automation.ControlType]::Button)
                    $mp = $null; $stp = $null; $pap = $null; $rp = $null
                    if ($minutesBox -and $startBtn -and $pauseBtn -and $resetBtn -and
                        $minutesBox.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$mp) -and
                        $startBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$stp) -and
                        $pauseBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pap) -and
                        $resetBtn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$rp)) {
                        $mp.SetValue('1')
                        $stp.Invoke()
                        $runText = Wait-TextMatch $panel '^Focus is running\.$' 3000
                        $runRemain = Find-TextMatch $panel '^(01:00|00:5[0-9])$'
                        Add-Row 'Focus timer start' $theme $(if ($runText -and $runRemain) { 'PASS' } else { 'FAIL' }) $m "minutes=1; status='$runText'; remaining='$runRemain'"
                        $pap.Invoke()
                        $pauseText = Wait-TextMatch $panel '^Focus timer is ready\.$' 3000
                        $pauseRemain = Find-TextMatch $panel '^(01:00|00:5[0-9])$'
                        Add-Row 'Focus timer pause' $theme $(if ($pauseText -and $pauseRemain) { 'PASS' } else { 'FAIL' }) $m "status='$pauseText'; remaining='$pauseRemain'"
                        $rp.Invoke()
                        $resetText = Wait-TextMatch $panel '^Focus timer is ready\.$' 3000
                        $resetRemain = Find-TextMatch $panel '^01:00$'
                        Add-Row 'Focus timer reset' $theme $(if ($resetText -and $resetRemain) { 'PASS' } else { 'FAIL' }) $m "status='$resetText'; remaining='$resetRemain'"
                    } else {
                        Add-Row 'Focus timer start' $theme 'FAIL' $m "controls: minutes=$([bool]$minutesBox);start=$([bool]$startBtn);pause=$([bool]$pauseBtn);reset=$([bool]$resetBtn)"
                    }
                }
            } catch {
                Add-Row $tool.Title $theme 'FAIL' ([pscustomobject]@{ Total=0;Focusable=0;Unnamed=0 }) $_.Exception.Message
            } finally {
                if ($panel) {
                    $wp = $null
                    if ($panel.TryGetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern, [ref]$wp)) { try { $wp.Close() } catch { } }
                    Start-Sleep -Milliseconds 350
                }
            }
        }
    } catch {
        Write-Output "ERROR ToolboxPanels $theme $($_.Exception.Message)"
        $rows.Add("ToolboxPanels,$theme,FAIL,0,0,0,$($_.Exception.Message)")
    } finally {
        if ($proc) { Stop-Instance $proc.Id }
    }
}

Remove-Item $hashSample -Force -ErrorAction SilentlyContinue
Set-Content -Path $outPath -Value $rows -Encoding UTF8
Write-Output "Saved Toolbox panels audit to $outPath"
