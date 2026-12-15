# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    End-to-end verification for V9-89:
    1) nmhost-integration.ps1 Install -> List -> Remove leaves zero HKCU keys.
    2) mdm-labserver + fpm-downloads + fpm-nmhost 4-byte LE stdio framing -> file downloaded.
#>
[CmdletBinding()]
param(
    [switch]$SkipRegistryCheck
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
$RustDir = Join-Path $RepoRoot 'rust'
$IntegrationScript = Join-Path $PSScriptRoot 'nmhost-integration.ps1'

function Invoke-NativeHostFrame {
    param(
        [string]$ExePath,
        [string]$IpcPath,
        [string]$JsonPayload
    )
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $ExePath
    $psi.UseShellExecute = $false
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.Environment['FPM_IPC_PATH'] = $IpcPath
    $psi.Environment['NO_PROXY'] = '127.0.0.1,localhost'

    $proc = [System.Diagnostics.Process]::Start($psi)
    try {
        $bytes = [System.Text.Encoding]::UTF8.GetBytes($JsonPayload)
        $lenBytes = [BitConverter]::GetBytes([uint32]$bytes.Length)
        $stdin = $proc.StandardInput.BaseStream
        $stdin.Write($lenBytes, 0, 4)
        $stdin.Write($bytes, 0, $bytes.Length)
        $stdin.Flush()
        $stdin.Close()

        $stdout = $proc.StandardOutput.BaseStream
        $hdr = New-Object byte[] 4
        $read = 0
        while ($read -lt 4) {
            $n = $stdout.Read($hdr, $read, 4 - $read)
            if ($n -eq 0) {
                $errText = $proc.StandardError.ReadToEnd()
                throw "fpm-nmhost closed stdout early. stderr: $errText"
            }
            $read += $n
        }
        $respLen = [BitConverter]::ToUInt32($hdr, 0)
        $respBuf = New-Object byte[] $respLen
        $read = 0
        while ($read -lt $respLen) {
            $n = $stdout.Read($respBuf, $read, $respLen - $read)
            if ($n -eq 0) { throw 'fpm-nmhost truncated response frame.' }
            $read += $n
        }
        $proc.WaitForExit(5000) | Out-Null
        return ([System.Text.Encoding]::UTF8.GetString($respBuf) | ConvertFrom-Json)
    } finally {
        if (-not $proc.HasExited) { $proc.Kill() }
        $proc.Dispose()
    }
}

Write-Output 'Building Rust binaries (labserver, fpm-downloads, fpm-nmhost)...'
Push-Location $RustDir
try {
    & cargo build --offline -p mdm-labserver -p fpm-dl-sidecar -p fpm-dl-nmhost
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
} finally {
    Pop-Location
}

$LabServerExe = Join-Path $RustDir 'target\debug\labserver.exe'
$SidecarExe   = Join-Path $RustDir 'target\debug\fpm-downloads.exe'
$NmHostExe    = Join-Path $RustDir 'target\debug\fpm-nmhost.exe'

foreach ($bin in @($LabServerExe, $SidecarExe, $NmHostExe)) {
    if (-not (Test-Path -LiteralPath $bin)) { throw "Missing binary: $bin" }
}

$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("fpm-nmhost-e2e-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$sidecarDir = Join-Path $tempRoot 'sidecar'
$downloadDir = Join-Path $tempRoot 'downloads'
$manifestDir = Join-Path $tempRoot 'nmhost-manifests'
New-Item -ItemType Directory -Path $sidecarDir, $downloadDir -Force | Out-Null

$labProc = $null
$sidecarProc = $null

try {
    if (-not $SkipRegistryCheck) {
        Write-Output 'Testing nmhost-integration.ps1 (Install -> List -> Remove)...'
        $testExtId = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'
        & $IntegrationScript -Action Install -ChromiumExtensionId $testExtId -HostPath $NmHostExe -ManifestDir $manifestDir | Out-Null
        $listOut = (& $IntegrationScript -Action List -ManifestDir $manifestDir) -join "`n"
        if ($listOut -notmatch 'com\.farmanullah\.fpm\.downloads\.chromium\.json') {
            throw 'List output missing Chromium manifest path.'
        }
        & $IntegrationScript -Action Remove -ManifestDir $manifestDir | Out-Null

        $hostName = 'com.farmanullah.fpm.downloads'
        $keysToCheck = @(
            "HKCU:\Software\Google\Chrome\NativeMessagingHosts\$hostName",
            "HKCU:\Software\Microsoft\Edge\NativeMessagingHosts\$hostName",
            "HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\$hostName",
            "HKCU:\Software\Opera Software\NativeMessagingHosts\$hostName",
            "HKCU:\Software\Vivaldi\NativeMessagingHosts\$hostName",
            "HKCU:\Software\Mozilla\NativeMessagingHosts\$hostName"
        )
        foreach ($k in $keysToCheck) {
            if (Test-Path -LiteralPath $k) { throw "Registry key survived Remove: $k" }
        }
        if (Test-Path -LiteralPath $manifestDir) { throw "Manifest dir survived Remove: $manifestDir" }
        Write-Output 'Registry Install/List/Remove check PASSED (0 keys left).'
    }

    Write-Output 'Starting mdm-labserver...'
    $tcpProbe = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
    $tcpProbe.Start()
    $labPort = ($tcpProbe.LocalEndpoint).Port
    $tcpProbe.Stop()

    $labUrl = "http://127.0.0.1:$labPort"
    $labProc = Start-Process -FilePath $LabServerExe -ArgumentList @('--bind', "127.0.0.1:$labPort") -NoNewWindow -PassThru

    $labReady = $false
    for ($i = 0; $i -lt 50; $i++) {
        Start-Sleep -Milliseconds 100
        if ($labProc.HasExited) {
            throw "mdm-labserver exited early with code $($labProc.ExitCode)."
        }
        try {
            $client = [System.Net.Sockets.TcpClient]::new()
            $client.Connect([System.Net.IPAddress]::Loopback, $labPort)
            $client.Dispose()
            $labReady = $true
            break
        } catch {
            # still starting
        }
    }
    if (-not $labReady) { throw 'Timed out waiting for mdm-labserver port.' }
    Write-Output "mdm-labserver listening at $labUrl"

    Write-Output 'Starting fpm-downloads sidecar...'
    $ipcPath = Join-Path $sidecarDir 'ipc.json'
    $sidecarPsi = New-Object System.Diagnostics.ProcessStartInfo
    $sidecarPsi.FileName = $SidecarExe
    $sidecarPsi.UseShellExecute = $false
    $sidecarPsi.CreateNoWindow = $true
    $sidecarPsi.Environment['FPM_DOWNLOADS_DIR'] = $sidecarDir
    $sidecarPsi.Environment['NO_PROXY'] = '127.0.0.1,localhost'
    $sidecarProc = [System.Diagnostics.Process]::Start($sidecarPsi)

    $ipcReady = $false
    for ($i = 0; $i -lt 50; $i++) {
        Start-Sleep -Milliseconds 100
        if (Test-Path -LiteralPath $ipcPath) {
            $ipcReady = $true
            break
        }
    }
    if (-not $ipcReady) { throw "Timed out waiting for $ipcPath" }

    Write-Output 'Sending ping via fpm-nmhost...'
    $pingResp = Invoke-NativeHostFrame -ExePath $NmHostExe -IpcPath $ipcPath -JsonPayload '{"action":"ping"}'
    if (-not $pingResp.ok) { throw "ping failed: $($pingResp.error)" }

    Write-Output 'Sending add via fpm-nmhost...'
    $addPayload = @{
        action = 'add'
        url    = "$labUrl/gen/4K/hello.bin"
        dir    = $downloadDir
        name   = 'hello.bin'
    } | ConvertTo-Json -Compress
    $addResp = Invoke-NativeHostFrame -ExePath $NmHostExe -IpcPath $ipcPath -JsonPayload $addPayload
    if (-not $addResp.ok -or [string]::IsNullOrWhiteSpace($addResp.id)) {
        throw "add failed: $($addResp.error)"
    }
    Write-Output "Queued download id=$($addResp.id)"

    $targetFile = Join-Path $downloadDir 'hello.bin'
    $downloaded = $false
    for ($i = 0; $i -lt 100; $i++) {
        Start-Sleep -Milliseconds 100
        if (Test-Path -LiteralPath $targetFile) {
            $len = (Get-Item -LiteralPath $targetFile).Length
            if ($len -eq 4096) {
                $downloaded = $true
                break
            }
        }
    }
    if (-not $downloaded) { throw "Timed out waiting for 4096-byte $targetFile" }
    Write-Output "E2E PASSED: $targetFile downloaded (4096 bytes) via fpm-nmhost -> fpm-downloads -> mdm-labserver."
} finally {
    if ($sidecarProc -and -not $sidecarProc.HasExited) {
        $sidecarProc.Kill()
        $sidecarProc.Dispose()
    }
    if ($labProc -and -not $labProc.HasExited) {
        Stop-Process -Id $labProc.Id -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $tempRoot) {
        Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
