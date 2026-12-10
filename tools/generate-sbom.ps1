<#
.SYNOPSIS
    Writes a CycloneDX 1.5 software bill of materials for every NuGet package the solution resolves.

.DESCRIPTION
    Reads the restored `obj/project.assets.json` of each project in `app/`, so the SBOM lists the
    packages MSBuild actually resolved (declared and transitive) instead of a hand-kept list. No
    network access and no third-party tool: the project forbids unpinned downloads, so this script
    is the pinned generator (AR-42).

    The output is reproducible: components are sorted, the serial number is derived from the
    component list and no timestamp is written, so two runs over the same restore are identical.

    Exits 1 when an assets file is missing (restore was not run) or a package resolves to nothing.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File tools/generate-sbom.ps1

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File tools/generate-sbom.ps1 -OutputPath artifacts/sbom.cdx.json
#>
[CmdletBinding()]
param(
    [string]$Root,
    [string]$OutputPath
)

$ErrorActionPreference = 'Stop'

if (-not $Root) { $Root = Split-Path -Parent (Split-Path -Parent $PSCommandPath) }
if (-not $OutputPath) { $OutputPath = Join-Path $Root 'installer-output/sbom.cdx.json' }

function ConvertFrom-Base64ToHex([string]$base64) {
    $bytes = [Convert]::FromBase64String($base64)
    $builder = New-Object System.Text.StringBuilder ($bytes.Length * 2)
    foreach ($byte in $bytes) { [void]$builder.Append($byte.ToString('x2')) }
    $builder.ToString()
}

function Get-ApplicationVersion([string]$root) {
    $props = Join-Path $root 'app/Directory.Build.props'
    if (-not (Test-Path $props)) { return '0.0.0' }
    [xml]$document = Get-Content -Path $props -Raw
    $node = $document.SelectSingleNode('//Version')
    if ($node -and $node.InnerText) { return $node.InnerText.Trim() }
    '0.0.0'
}

$assetsFiles = @(Get-ChildItem -Path (Join-Path $Root 'app') -Filter 'project.assets.json' -Recurse -File |
    Where-Object { $_.FullName -match '[\\/]obj[\\/]' })

if ($assetsFiles.Count -eq 0) {
    Write-Error 'No obj/project.assets.json found under app/. Restore the solution before generating the SBOM.'
    exit 1
}

$packages = @{}

foreach ($assetsFile in $assetsFiles) {
    $assets = Get-Content -Path $assetsFile.FullName -Raw | ConvertFrom-Json
    if (-not $assets.libraries) { continue }

    foreach ($property in $assets.libraries.PSObject.Properties) {
        $library = $property.Value
        if ($library.type -ne 'package') { continue }

        $parts = $property.Name.Split('/')
        if ($parts.Count -ne 2) { throw "Unsupported package key '$($property.Name)' in $($assetsFile.FullName)" }

        $name = $parts[0]
        $version = $parts[1]
        $hashes = @()
        if ($library.sha512) {
            $hashes = @(@{ alg = 'SHA-512'; content = (ConvertFrom-Base64ToHex $library.sha512) })
        }

        if ($packages.ContainsKey($property.Name)) {
            if ($packages[$property.Name].hashes.Count -eq 0 -and $hashes.Count -gt 0) {
                $packages[$property.Name].hashes = $hashes
            }
            continue
        }

        $packages[$property.Name] = [pscustomobject]@{
            name    = $name
            version = $version
            purl    = "pkg:nuget/$name@$version"
            hashes  = $hashes
        }
    }
}

if ($packages.Count -eq 0) {
    Write-Error 'The restored assets files contain no NuGet packages, so the SBOM would be empty.'
    exit 1
}

$components = @($packages.Values | Sort-Object name, version)

$fingerprint = ($components | ForEach-Object { "$($_.purl)|$((($_.hashes) | ForEach-Object { $_.content }) -join ',')" }) -join "`n"
$sha = [System.Security.Cryptography.SHA256]::Create()
$digest = $sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($fingerprint))
$serialText = ([BitConverter]::ToString($digest) -replace '-', '').Substring(0, 32)
$serial = 'urn:uuid:' + $serialText.Substring(0, 8) + '-' + $serialText.Substring(8, 4) + '-' +
    $serialText.Substring(12, 4) + '-' + $serialText.Substring(16, 4) + '-' + $serialText.Substring(20, 12)

$version = Get-ApplicationVersion $Root

$bom = [ordered]@{
    bomFormat   = 'CycloneDX'
    specVersion = '1.5'
    serialNumber = $serial
    version     = 1
    metadata    = [ordered]@{
        tools = @(@{
            vendor  = 'FPM'
            name    = 'tools/generate-sbom.ps1'
            version = '1'
        })
        component = [ordered]@{
            type    = 'application'
            name    = 'FPM'
            version = $version
            licenses = @(@{ license = @{ id = 'GPL-3.0-or-later' } })
        }
        properties = @(@{
            name  = 'fpm:source'
            value = 'app/**/obj/project.assets.json (restored NuGet graph)'
        })
    }
    components  = $components
}

$directory = Split-Path -Parent $OutputPath
if ($directory -and -not (Test-Path $directory)) { New-Item -ItemType Directory -Path $directory -Force | Out-Null }

$json = $bom | ConvertTo-Json -Depth 12
# UTF-8 without a BOM: scanners and `jq` reject a BOM in JSON.
[System.IO.File]::WriteAllText($OutputPath, $json, (New-Object System.Text.UTF8Encoding $false))

Write-Host ("SBOM written: {0}" -f $OutputPath)
Write-Host ("Components: {0} (from {1} restored projects)" -f $components.Count, $assetsFiles.Count)
