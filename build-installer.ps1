#requires -Version 5.1
<#
.SYNOPSIS
    Builds FPM, publishes it, and compiles the Inno Setup installer (v8.2 §17.3).

.DESCRIPTION
    One run: clean -> read the version from app\Directory.Build.props -> test -> publish the app and
    the elevated helper self-contained -> drop *.pdb -> compile installer.iss -> optional portable
    zip -> CycloneDX SBOM -> SHA256SUMS.txt (setup, zip and SBOM) into installer-output\.

    The FPM process is never ended by this script: close FPM first.

.PARAMETER Sign
    Optional Authenticode signing (v8.2 §17.6). Requires -CertificateThumbprint and signtool.exe
    from the Windows SDK. No certificate ships with this repository, so CI and contributors build
    unsigned setups; the release pipeline may pass these switches.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Sign `
        -CertificateThumbprint 0123456789ABCDEF0123456789ABCDEF01234567
#>
[CmdletBinding()]
param(
    [string]$Configuration = 'Release',
    [string]$Runtime = 'win-x64',
    [switch]$SkipTests,
    [switch]$Portable,
    [switch]$Sign,
    [string]$CertificateThumbprint,
    [string]$TimestampUrl = 'http://timestamp.digicert.com'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root       = $PSScriptRoot
$publishDir = Join-Path $root 'publish\app'
$outputDir  = Join-Path $root 'installer-output'
$iss        = Join-Path $root 'installer.iss'
$appProj    = Join-Path $root 'app\src\PCManager\PCManager.csproj'
$testProj   = Join-Path $root 'app\tests\PCManager.Tests\PCManager.Tests.csproj'
$helperProj = Get-ChildItem (Join-Path $root 'app\src') -Recurse -Filter '*Helper*.csproj' | Select-Object -First 1
if (-not $helperProj) { throw 'Helper project not found under app\src.' }

# Never kill the owner's FPM; ask them to close it.
$running = @(Get-Process -Name 'FPM', 'FPM.Helper' -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    throw "Close FPM first (PID $($running.Id -join ', ')). This script never ends it."
}

function Find-Iscc {
    $cmd = Get-Command 'ISCC.exe' -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = [System.Collections.Generic.List[string]]::new()
    $candidates.Add((Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'))
    $candidates.Add((Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))
    $candidates.Add((Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'))
    $keys = @(
        'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1',
        'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1',
        'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1')
    foreach ($k in $keys) {
        $item = Get-ItemProperty -Path $k -ErrorAction SilentlyContinue
        if ($item -and $item.PSObject.Properties['InstallLocation']) {
            $candidates.Add((Join-Path $item.InstallLocation 'ISCC.exe'))
        }
    }
    foreach ($c in $candidates) { if ($c -and (Test-Path $c)) { return $c } }
    throw 'ISCC.exe not found. Install Inno Setup 6 (winget install --id JRSoftware.InnoSetup -e) and rerun.'
}

function Find-SignTool {
    $cmd = Get-Command 'signtool.exe' -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    if (Test-Path $kits) {
        $found = Get-ChildItem $kits -Recurse -Filter 'signtool.exe' -ErrorAction SilentlyContinue |
            Where-Object FullName -match '\\x64\\' |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    throw 'signtool.exe not found. Install the Windows SDK signing tools or build without -Sign.'
}

function Invoke-Sign([string]$path) {
    & (Find-SignTool) sign /sha1 $CertificateThumbprint /fd SHA256 /tr $TimestampUrl /td SHA256 $path
    if ($LASTEXITCODE -ne 0) { throw "Signing failed for $path ($LASTEXITCODE)." }
    $sig = Get-AuthenticodeSignature $path
    if ($sig.Status -ne 'Valid') { throw "Signature for $path is $($sig.Status)." }
    Write-Host "Signed $path ($($sig.SignerCertificate.Subject))"
}

Write-Host '== 1/6 Clean'
foreach ($d in @($publishDir, $outputDir)) { if (Test-Path $d) { Remove-Item $d -Recurse -Force } }
New-Item -ItemType Directory -Force -Path $publishDir, $outputDir | Out-Null

Write-Host '== 2/6 Version'
$version = (& dotnet msbuild $appProj -getProperty:Version "-p:Configuration=$Configuration" | Out-String).Trim()
if (-not $version) { throw 'Could not read <Version> (set it in app\Directory.Build.props).' }
if ($version -notmatch '^\d+\.\d+\.\d+(\.\d+)?$') { throw "Version '$version' must be numeric x.y.z for VersionInfoVersion." }
Write-Host "Version $version"

if (-not $SkipTests) {
    Write-Host '== 3/6 Tests'
    & dotnet test $testProj -c $Configuration -nodeReuse:false
    if ($LASTEXITCODE -ne 0) { throw "Tests failed ($LASTEXITCODE)." }
}

$rustManifest = Join-Path $root 'rust\Cargo.toml'
$rustBuilt = $false
if (Test-Path $rustManifest) {
    Write-Host '== 3b/6 Rust'
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) {
        throw 'The download engine needs Rust: install the toolchain pinned in rust\rust-toolchain.toml (https://rustup.rs) and re-run. -SkipTests does not skip this stage.'
    }
    Push-Location (Split-Path $rustManifest)
    try {
        # --locked keeps the committed Cargo.lock; the vendored engine brings ~270 crates, so the
        # first run on a fresh machine restores them from crates.io (the same class of step as
        # `dotnet restore`). No runtime network: nothing here talks to the Internet once built.
        & cargo test --locked --workspace
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed ($LASTEXITCODE)." }
        & cargo build --locked --workspace --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)." }
        $rustBuilt = $true
    } finally { Pop-Location }
}

Write-Host '== 4/6 Publish (self-contained, no single file)'
foreach ($p in @($appProj, $helperProj.FullName)) {
    & dotnet publish $p -c $Configuration -r $Runtime --self-contained true `
        -p:PublishSingleFile=false -p:PublishReadyToRun=true -o $publishDir -nodeReuse:false
    if ($LASTEXITCODE -ne 0) { throw "Publish failed for $p ($LASTEXITCODE)." }
}
foreach ($exe in 'FPM.exe', 'FPM.Helper.exe') {
    if (-not (Test-Path (Join-Path $publishDir $exe))) { throw "$exe missing from $publishDir." }
}

# The download sidecar is a Rust binary, so publish cannot see it: copy it beside FPM.exe, which is
# the only place the supervisor looks for it (DownloadsSidecarSupervisor.ExecutableName).
if ($rustBuilt) {
    $sidecar = Join-Path $root 'rust\target\release\fpm-downloads.exe'
    if (-not (Test-Path $sidecar)) { throw "fpm-downloads.exe missing from $sidecar after a successful Rust build." }
    Copy-Item $sidecar (Join-Path $publishDir 'fpm-downloads.exe') -Force
    Write-Host "Download engine: $([math]::Round((Get-Item $sidecar).Length / 1MB, 1)) MB"

    # The browser integration is unusable without its host: the Downloads page says so plainly
    # instead of offering a button that cannot work (V9-83).
    $nmhost = Join-Path $root 'rust\target\release\fpm-nmhost.exe'
    if (-not (Test-Path $nmhost)) { throw "fpm-nmhost.exe missing from $nmhost after a successful Rust build." }
    Copy-Item $nmhost (Join-Path $publishDir 'fpm-nmhost.exe') -Force
    Write-Host "Browser host: $([math]::Round((Get-Item $nmhost).Length / 1KB, 0)) KB"
}
Get-ChildItem $publishDir -Recurse -Filter '*.pdb' | Remove-Item -Force
$payloadBytes = (Get-ChildItem $publishDir -Recurse -File | Measure-Object Length -Sum).Sum
$payloadMb = [math]::Round(($payloadBytes / 1MB), 1)
Write-Host "Payload $payloadMb MB ($payloadBytes bytes)"
Write-Host 'Largest payload files:'
Get-ChildItem $publishDir -Recurse -File | Sort-Object Length -Descending |
    Select-Object -First 30 @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } }, Name | Format-Table -AutoSize

if ($Sign) {
    if (-not $CertificateThumbprint) {
        throw 'Signing is optional and needs -CertificateThumbprint (no certificate ships with the repo).'
    }
    Write-Host '== 4b/6 Sign binaries'
    Invoke-Sign (Join-Path $publishDir 'FPM.exe')
    Invoke-Sign (Join-Path $publishDir 'FPM.Helper.exe')
}

Write-Host '== 5/6 Compile installer'
$iscc = Find-Iscc
& $iscc "/DAppVersion=$version" "/DPublishDir=$publishDir" "/O$outputDir" $iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)." }
$setup = Join-Path $outputDir "FPM-Setup-$version.exe"
if (-not (Test-Path $setup)) { throw "Expected $setup was not produced." }
if ($Sign) { Invoke-Sign $setup }

if ($Portable) {
    $flag = Join-Path $publishDir 'portable.flag'
    Set-Content -Path $flag -Value 'FPM portable' -Encoding ascii
    $zip = Join-Path $outputDir "FPM-portable-$version.zip"
    Compress-Archive -Path (Join-Path $publishDir '*') -DestinationPath $zip
    Remove-Item $flag
}

Write-Host '== 6/6 SBOM and checksums'
& (Join-Path $root 'tools\generate-sbom.ps1') -OutputPath (Join-Path $outputDir 'sbom.cdx.json')
if ($LASTEXITCODE -ne 0) { throw "SBOM generation failed ($LASTEXITCODE)." }
$sums = Get-ChildItem $outputDir -File | Where-Object Extension -in '.exe', '.zip', '.json' | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name }
# LF endings on purpose: `sha256sum -c` on WSL/Linux rejects a CRLF checksum file, and
# Set-Content writes CRLF on Windows PowerShell.
$sumsPath = Join-Path $outputDir 'SHA256SUMS.txt'
[System.IO.File]::WriteAllText($sumsPath, (($sums -join "`n") + "`n"), (New-Object System.Text.ASCIIEncoding))
Get-ChildItem $outputDir -File | Format-Table Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } } |
    Out-String | Write-Host
Write-Host "OK: $setup"
