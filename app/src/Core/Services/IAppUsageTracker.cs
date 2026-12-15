// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Services;

/// <summary>
/// Tracks local observed app usage timestamps so Deep uninstall can sort by Last used
/// and identify rarely-used apps without inventing dates or telemetry.
/// </summary>
public interface IAppUsageTracker
{
    DateTime TrackingStartedUtc { get; }

    DateTime? GetLastUsed(InstalledApp app);

    bool IsRarelyUsed(InstalledApp app, DateTime utcNow, out string reason);

    void RecordObservedRunning(
        IEnumerable<InstalledApp> installedApps,
        IEnumerable<string> runningProcessNamesOrPaths,
        DateTime utcNow);
}
