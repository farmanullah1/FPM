# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    Manage per-user (HKCU) Native Messaging registration for FPM Downloads.
.DESCRIPTION
    Supports List, Install, and Remove actions for Chrome, Edge, Brave, Opera,
    Vivaldi, and Firefox under HKCU only, writing manifests to
    %LOCALAPPDATA%\FPM\nmhost\.
#>
[CmdletBinding()]
param(
    [ValidateSet('List', 'Install', 'Remove')]
    [string]$Action = 'List',

    [ValidateSet('Chrome', 'Edge', 'Brave', 'Opera', 'Vivaldi', 'Firefox')]
    [string[]]$Browsers = @('Chrome', 'Edge', 'Brave', 'Opera', 'Vivaldi', 'Firefox'),

    [string]$ChromiumExtensionId = '',

    [string]$HostPath = '',

    [string]$ManifestDir = $(Join-Path $env:LOCALAPPDATA 'FPM\nmhost'),

    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$HostName = 'com.farmanullah.fpm.downloads'
$FirefoxExtensionId = 'fpm-downloads@farmanullah.local'
$RepoRoot = Split-Path -Parent $PSScriptRoot

$BrowserRegistryMap = [ordered]@{
    Chrome  = @{ Family = 'Chromium'; Key = "HKCU:\Software\Google\Chrome\NativeMessagingHosts\$HostName" }
    Edge    = @{ Family = 'Chromium'; Key = "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\$HostName" }
    Brave   = @{ Family = 'Chromium'; Key = "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\$HostName" }
    Opera   = @{ Family = 'Chromium'; Key = "HKCU:\Software\Opera Software\NativeMessagingHosts\$HostName" }
    Vivaldi = @{ Family = 'Chromium'; Key = "HKCU:\Software\Vivaldi\NativeMessagingHosts\$HostName" }
    Firefox = @{ Family = 'Firefox';  Key = "HKCU:\Software\Mozilla\NativeMessagingHosts\$HostName" }
}

$ChromiumManifestPath = Join-Path $ManifestDir "$HostName.chromium.json"
$FirefoxManifestPath  = Join-Path $ManifestDir "$HostName.firefox.json"

function Resolve-NmHostBinary {
    param([string]$ExplicitPath)
    if (-not [string]::IsNullOrWhiteSpace($ExplicitPath)) {
        if (-not (Test-Path -LiteralPath $ExplicitPath)) {
            throw "Native host binary not found at '$ExplicitPath'."
        }
        return (Resolve-Path -LiteralPath $ExplicitPath).Path
    }

    $candidates = @(
        (Join-Path $RepoRoot 'rust\target\release\fpm-nmhost.exe'),
        (Join-Path $RepoRoot 'rust\target\debug\fpm-nmhost.exe')
    )
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
    throw 'Could not locate fpm-nmhost.exe. Build it with cargo build --release -p fpm-dl-nmhost or pass -HostPath.'
}

function Write-Utf8NoBomJson {
    param([string]$Path, [hashtable]$Data)
    $json = $Data | ConvertTo-Json -Depth 4
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($Path, "$json`n", $utf8NoBom)
}

switch ($Action) {
    'List' {
        Write-Output "Host name    : $HostName"
        Write-Output "Manifest dir : $ManifestDir"
        Write-Output "  Chromium   : $ChromiumManifestPath (exists: $(Test-Path -LiteralPath $ChromiumManifestPath))"
        Write-Output "  Firefox    : $FirefoxManifestPath (exists: $(Test-Path -LiteralPath $FirefoxManifestPath))"
        Write-Output ''
        foreach ($browser in $Browsers) {
            $entry = $BrowserRegistryMap[$browser]
            $keyPath = $entry.Key
            $exists = Test-Path -LiteralPath $keyPath
            $value = if ($exists) { (Get-ItemProperty -LiteralPath $keyPath).'(default)' } else { '<not registered>' }
            Write-Output ("{0,-8} [{1,-8}] {2} => {3}" -f $browser, $entry.Family, $keyPath, $value)
        }
    }

    'Install' {
        $needsChromium = $false
        $needsFirefox = $false
        foreach ($browser in $Browsers) {
            if ($BrowserRegistryMap[$browser].Family -eq 'Chromium') { $needsChromium = $true }
            if ($BrowserRegistryMap[$browser].Family -eq 'Firefox') { $needsFirefox = $true }
        }

        if ($needsChromium -and ($ChromiumExtensionId -notmatch '^[a-p]{32}$')) {
            throw 'Install for Chromium browsers requires -ChromiumExtensionId matching ^[a-p]{32}$.'
        }

        $resolvedHost = Resolve-NmHostBinary -ExplicitPath $HostPath

        if ($DryRun) {
            Write-Output "[DryRun] Would ensure directory: $ManifestDir"
            Write-Output "[DryRun] Host binary: $resolvedHost"
        } else {
            New-Item -ItemType Directory -Path $ManifestDir -Force | Out-Null
        }

        if ($needsChromium) {
            if ($DryRun) {
                Write-Output "[DryRun] Would write Chromium manifest: $ChromiumManifestPath (origin: chrome-extension://$ChromiumExtensionId/)"
            } else {
                Write-Utf8NoBomJson -Path $ChromiumManifestPath -Data ([ordered]@{
                    name            = $HostName
                    description     = 'Farmanullah PC Manager Downloads native messaging host'
                    path            = $resolvedHost
                    type            = 'stdio'
                    allowed_origins = @("chrome-extension://$ChromiumExtensionId/")
                })
            }
        }

        if ($needsFirefox) {
            if ($DryRun) {
                Write-Output "[DryRun] Would write Firefox manifest: $FirefoxManifestPath (extension: $FirefoxExtensionId)"
            } else {
                Write-Utf8NoBomJson -Path $FirefoxManifestPath -Data ([ordered]@{
                    name               = $HostName
                    description        = 'Farmanullah PC Manager Downloads native messaging host'
                    path               = $resolvedHost
                    type               = 'stdio'
                    allowed_extensions = @($FirefoxExtensionId)
                })
            }
        }

        foreach ($browser in $Browsers) {
            $entry = $BrowserRegistryMap[$browser]
            $keyPath = $entry.Key
            $manifestTarget = if ($entry.Family -eq 'Firefox') { $FirefoxManifestPath } else { $ChromiumManifestPath }
            if ($DryRun) {
                Write-Output "[DryRun] Would set HKCU key $keyPath -> $manifestTarget"
            } else {
                New-Item -Path $keyPath -Force | Out-Null
                Set-ItemProperty -LiteralPath $keyPath -Name '(Default)' -Value $manifestTarget
                Write-Output "Registered $browser -> $keyPath"
            }
        }
    }

    'Remove' {
        foreach ($browser in $Browsers) {
            $keyPath = $BrowserRegistryMap[$browser].Key
            if (Test-Path -LiteralPath $keyPath) {
                if ($DryRun) {
                    Write-Output "[DryRun] Would remove HKCU key $keyPath"
                } else {
                    Remove-Item -LiteralPath $keyPath -Recurse -Force
                    Write-Output "Removed $browser key: $keyPath"
                }
            } else {
                Write-Output "Not present ($browser): $keyPath"
            }
        }

        $chromiumStillRegistered = $false
        $firefoxStillRegistered = $false
        foreach ($pair in $BrowserRegistryMap.GetEnumerator()) {
            if (Test-Path -LiteralPath $pair.Value.Key) {
                if ($pair.Value.Family -eq 'Chromium') { $chromiumStillRegistered = $true }
                if ($pair.Value.Family -eq 'Firefox') { $firefoxStillRegistered = $true }
            }
        }

        if (-not $chromiumStillRegistered -and (Test-Path -LiteralPath $ChromiumManifestPath)) {
            if ($DryRun) {
                Write-Output "[DryRun] Would remove $ChromiumManifestPath"
            } else {
                Remove-Item -LiteralPath $ChromiumManifestPath -Force
                Write-Output "Removed manifest: $ChromiumManifestPath"
            }
        }
        if (-not $firefoxStillRegistered -and (Test-Path -LiteralPath $FirefoxManifestPath)) {
            if ($DryRun) {
                Write-Output "[DryRun] Would remove $FirefoxManifestPath"
            } else {
                Remove-Item -LiteralPath $FirefoxManifestPath -Force
                Write-Output "Removed manifest: $FirefoxManifestPath"
            }
        }
        if (-not $DryRun -and (Test-Path -LiteralPath $ManifestDir)) {
            $remaining = @(Get-ChildItem -LiteralPath $ManifestDir -Force)
            if ($remaining.Count -eq 0) {
                Remove-Item -LiteralPath $ManifestDir -Force
                Write-Output "Removed empty manifest dir: $ManifestDir"
            }
        }
    }
}
