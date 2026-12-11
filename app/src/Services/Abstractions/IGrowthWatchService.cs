// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>
/// v7 §14 Growth Watch: keeps optional local free-space snapshots and returns forecasts and alerts.
/// It never deletes user data; "clear" removes only FPM's own measurement history.
/// </summary>
public interface IGrowthWatchService
{
    bool IsPaused { get; }

    string HistoryFilePath { get; }

    SnapshotRetention Retention { get; }

    Task<StorageGrowthReport> GetReportAsync(bool recordSnapshot, CancellationToken cancellationToken = default);

    void SetPaused(bool paused);

    void SetRetention(SnapshotRetention retention);

    void SetLimits(string volumeName, double minimumFreeGb, double budgetUsedGb);

    void ClearHistory();

    /// <summary>Writes the snapshot history to an export file inside the data folder and returns its path.</summary>
    string Export();
}
