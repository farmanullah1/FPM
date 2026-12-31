# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    Stages the Rust port binaries (fpm-app-shell, fpm-helper, fpm-nmhost) and builds
    either a portable zip (-Portable) or the side-by-side FPM Alpha Inno Setup installer
    (installer-alpha.iss). Never modifies the stable C# v1.x AppId or data folder.
#>
param(
    [string]$Version = '2.0.0-alpha.1',
    [switch]$Portable,
    [switch]$SkipBuild,
    [switch]$StageOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$rustDir = Join-Path $repoRoot 'rust'
$outDir = Join-Path $repoRoot 'installer-output'
$stageDir = Join-Path $outDir 'rust-stage'

if (-not $SkipBuild) {
    Push-Location $rustDir
    try {
        cargo build -p fpm-app-shell -p fpm-helper -p fpm-dl-nmhost --release --locked
        if ($LASTEXITCODE -ne 0) { throw "cargo release build failed with exit code $LASTEXITCODE" }
    }
    finally {
        Pop-Location
    }
}

$targetDir = if (Test-Path (Join-Path $rustDir 'target\release\fpm-app-shell.exe')) {
    Join-Path $rustDir 'target\release'
} else {
    Join-Path $rustDir 'target\debug'
}

if (Test-Path $stageDir) {
    Remove-Item -Recurse -Force $stageDir
}
New-Item -ItemType Directory -Force $stageDir | Out-Null

$binaries = @('fpm-app-shell.exe', 'fpm-helper.exe', 'fpm-nmhost.exe')
foreach ($bin in $binaries) {
    $src = Join-Path $targetDir $bin
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $stageDir $bin) -Force
    } else {
        Write-Warning "Binary not found in ${targetDir}: $bin"
    }
}

foreach ($doc in @('LICENSE', 'THIRD_PARTY_NOTICES.md')) {
    $src = Join-Path $repoRoot $doc
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $stageDir $doc) -Force
    }
}

if ($StageOnly) {
    Write-Output "Staged Rust alpha bundle at $stageDir"
    exit 0
}

if ($Portable) {
    $zipPath = Join-Path $outDir "FPM-Alpha-$Version-portable-win-x64.zip"
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
    Compress-Archive -Path (Join-Path $stageDir '*') -DestinationPath $zipPath -Force
    $hash = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path -Leaf $zipPath)" | Set-Content -Path "$zipPath.sha256" -Encoding ASCII
    Write-Output "Portable zip: $zipPath (sha256=$hash)"
    exit 0
}

$candidates = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
)
$iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) {
    Write-Warning 'Inno Setup 6 (ISCC.exe) is not installed on this machine.'
    Write-Output "Staging directory prepared at $stageDir. Install Inno Setup 6 and re-run to compile installer-alpha.iss."
    exit 2
}

$iss = Join-Path $repoRoot 'installer-alpha.iss'
& $iscc "/DAppVersion=$Version" "/DStageDir=$stageDir" $iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }
Write-Output "Installer built in $outDir"
