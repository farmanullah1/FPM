// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Boost;

/// <summary>
/// Dev-only decorator used by <c>--boost-fail</c> so the in-button error state can be observed in a
/// running app. Every run fails the way a real trim failure would report itself.
/// </summary>
public sealed class FailingBoostService : IPcBoostService
{
    private readonly IPcBoostService _inner;

    public FailingBoostService(IPcBoostService inner) => _inner = inner;

    public MemorySnapshot GetMemorySnapshot() => _inner.GetMemorySnapshot();

    public Task<MemoryTrimResult> OptimizeAsync(CancellationToken cancellationToken = default) =>
        Task.FromException<MemoryTrimResult>(
            new InvalidOperationException("diagnostic failure requested by --boost-fail"));

    public Task<long> CleanSafeTempFilesAsync(CancellationToken cancellationToken = default) =>
        _inner.CleanSafeTempFilesAsync(cancellationToken);
}
