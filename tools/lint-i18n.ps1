<#
.SYNOPSIS
    Fails when XAML has a hard-coded user-facing string or a localized key is missing.
.DESCRIPTION
    V8-21b gate. The neutral Strings.resx is the English baseline; every XAML
    Text/Content/Header/ToolTip/Title/AutomationProperties literal must use
    {loc:T Key}, {loc:Name Key} or a LocalizedText indexer binding. Pure glyphs
    and other markup/bindings are allowed.
#>
[CmdletBinding()]
param(
    [string]$Root
)

$ErrorActionPreference = 'Stop'
if (-not $Root) { $Root = Split-Path -Parent (Split-Path -Parent $PSCommandPath) }

$scanRoot = Join-Path $Root 'app/src/PCManager'
$resxPath = Join-Path $scanRoot 'Properties/Strings.resx'
$attributes = @(
    'Text', 'Content', 'Header', 'ToolTip', 'Title',
    'AutomationProperties.Name', 'AutomationProperties.HelpText'
)
$xamlFiles = Get-ChildItem -Path $scanRoot -Recurse -Filter *.xaml -File |
    Where-Object { $_.FullName -notmatch '[\\/](bin|obj)[\\/]' }
$literals = @()
$missing = @()
$used = [System.Collections.Generic.HashSet[string]]::new()

[xml]$resx = Get-Content -LiteralPath $resxPath -Raw
$keys = @{}
foreach ($data in $resx.root.data) { $keys[$data.name] = $data.value }

foreach ($file in $xamlFiles) {
    $relative = $file.FullName.Substring($Root.Length + 1).Replace('\', '/')
    $text = Get-Content -LiteralPath $file.FullName -Raw

    foreach ($attribute in $attributes) {
        $pattern = '\b' + [regex]::Escape($attribute) + '="([^"]*)"'
        foreach ($match in [regex]::Matches($text, $pattern)) {
            $value = $match.Groups[1].Value.Trim()
            if ($value.Length -eq 0 -or $value.StartsWith('{') -or
                $value.StartsWith('&#x') -or ($value -notmatch '[A-Za-z]')) {
                continue
            }
            $literals += "$relative : $attribute=`"$value`""
        }
    }

    foreach ($match in [regex]::Matches($text, '\{loc:(?:T|Bind|Name)\s+([A-Za-z0-9_.]+)\}')) {
        [void]$used.Add($match.Groups[1].Value)
    }

    foreach ($match in [regex]::Matches($text, 'Path=\[([A-Za-z0-9_.]+)\]')) {
        [void]$used.Add($match.Groups[1].Value)
    }
}

foreach ($key in $used) {
    if (-not $keys.ContainsKey($key) -or [string]::IsNullOrWhiteSpace($keys[$key])) {
        $missing += $key
    }
}

if ($literals.Count -gt 0) {
    Write-Host 'Hard-coded user-facing XAML strings:' -ForegroundColor Red
    $literals | ForEach-Object { Write-Host "  $_" -ForegroundColor DarkGray }
    Write-Host "FAILED: $($literals.Count) literal(s). Use {loc:T Key} and Strings.resx." -ForegroundColor Red
    exit 1
}

if ($missing.Count -gt 0) {
    Write-Host 'Missing neutral resource keys:' -ForegroundColor Red
    $missing | Sort-Object -Unique | ForEach-Object { Write-Host "  $_" -ForegroundColor DarkGray }
    exit 1
}

Write-Host "OK: $($xamlFiles.Count) XAML files; $($used.Count) resource keys resolve; 0 hard-coded literals." -ForegroundColor Green
exit 0
