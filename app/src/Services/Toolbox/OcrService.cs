// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;

namespace PCManager.Services.Toolbox;

/// <summary>
/// Uses the OCR engine that ships with Windows through a fixed PowerShell script. The image path
/// is passed as a typed argument, never interpolated into command text.
/// </summary>
public sealed class OcrService(IAppLogger logger) : IOcrService
{
    private const string Script = """
        param([string]$Path)
        [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
        Add-Type -AssemblyName System.Runtime.WindowsRuntime
        $null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType=WindowsRuntime]
        $null = [Windows.Storage.StorageFile, Windows.Storage, ContentType=WindowsRuntime]
        $null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Foundation, ContentType=WindowsRuntime]
        $asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
        function Await($Task, $Type) {
          $method = $asTask.MakeGenericMethod($Type)
          $net = $method.Invoke($null, @($Task))
          $net.Wait(-1) | Out-Null
          $net.Result
        }
        $file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($Path)) ([Windows.Storage.StorageFile])
        $stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
        $decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
        $bitmap = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
        $engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
        if ($null -eq $engine) { Write-Output '[FPM_OCR_UNAVAILABLE]'; exit 2 }
        $result = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
        Write-Output $result.Text
        """;

    public Task<OcrResult> RecognizeAsync(
        string imagePath,
        CancellationToken cancellationToken = default) => Task.Run(() =>
    {
        if (string.IsNullOrWhiteSpace(imagePath) || !File.Exists(imagePath))
        {
            return new OcrResult(false, string.Empty, "Capture a region before running OCR.");
        }

        ProcessResult result = ProcessRunner.RunPowerShell(
            Script,
            new[] { imagePath },
            TimeSpan.FromSeconds(35));

        if (result.ExitCode == 2 || result.StandardOutput.Contains("[FPM_OCR_UNAVAILABLE]", StringComparison.Ordinal))
        {
            return new OcrResult(false, string.Empty, "Windows OCR has no recognizer installed for this language.");
        }

        if (!result.Success)
        {
            string reason = result.Message.Length > 0 ? result.Message : "Windows OCR did not return a result.";
            logger.Info("OCR failed: " + reason);
            return new OcrResult(false, string.Empty, reason);
        }

        string text = result.StandardOutput.Trim();
        return text.Length == 0
            ? new OcrResult(true, string.Empty, "No text was found in the selected region.")
            : new OcrResult(true, text, "Recognized " + text.Length + " characters.");
    }, cancellationToken);
}