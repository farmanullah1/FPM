// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

public sealed record FileHashResult(
    bool Success,
    string Message,
    string Sha256,
    string Sha1,
    string Md5,
    bool? Matches);

public interface IFileHashService
{
    Task<FileHashResult> ComputeAsync(
        string path,
        string? expected,
        CancellationToken cancellationToken = default);
}

public interface IImageResizeService
{
    bool CanEncode(string extension);

    Task<OperationResult> ResizeAsync(
        string inputPath,
        string outputPath,
        int maxSide,
        int quality,
        CancellationToken cancellationToken = default);
}

public sealed record OcrResult(bool Success, string Text, string Message);

public interface IOcrService
{
    Task<OcrResult> RecognizeAsync(string imagePath, CancellationToken cancellationToken = default);
}

public sealed record FocusTimerSnapshot(
    bool IsRunning,
    bool IsComplete,
    TimeSpan Remaining,
    int TotalMinutes);

public interface IFocusTimerService
{
    FocusTimerSnapshot Snapshot { get; }

    event EventHandler? Changed;

    void Start(int minutes);
    void TogglePause();
    void Reset();
}