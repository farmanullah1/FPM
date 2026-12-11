// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Boost;

/// <summary>
/// Dev-only decorator used by <c>--boost-slow</c>: gives a run long enough to observe the busy and
/// cancel states in a UI Automation session. It never ships in a normal launch.
/// </summary>
public sealed class SlowBoostService : IPcBoostService
{
    private static readonly TimeSpan Delay = TimeSpan.FromSeconds(4);

    private readonly IPcBoostService _inner;

    public SlowBoostService(IPcBoostService inner) => _inner = inner;

    public MemorySnapshot GetMemorySnapshot() => _inner.GetMemorySnapshot();

    public async Task<MemoryTrimResult> OptimizeAsync(CancellationToken cancellationToken = default)
    {
        await Task.Delay(Delay, cancellationToken);
        return await _inner.OptimizeAsync(cancellationToken);
    }

    public Task<long> CleanSafeTempFilesAsync(CancellationToken cancellationToken = default) =>
        _inner.CleanSafeTempFilesAsync(cancellationToken);
}
