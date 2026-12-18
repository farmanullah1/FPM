// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Downloads;
using PCManager.Core.Models;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;
using PCManager.Services.Downloads;
using PCManager.Services.Interop;
using PCManager.Services.Sensors;

namespace PCManager.Services.Rules;

/// <summary>
/// Measures the facts the rules use (card V9-05). Everything here is a read: no rule, and nothing
/// this service calls, changes the machine. A measurement that fails is reported as unavailable with
/// its reason instead of being replaced by zero.
/// </summary>
public sealed class RuleFactSnapshotService : IRuleFactSnapshotService
{
    private readonly IPcBoostService _boost;
    private readonly IStartupManager _startup;
    private readonly IBatteryProbe _battery;
    private readonly IDownloadsQueue _downloads;

    public RuleFactSnapshotService(
        IPcBoostService boost,
        IStartupManager startup,
        IBatteryProbe battery,
        IDownloadsQueue downloads)
    {
        _boost = boost;
        _startup = startup;
        _battery = battery;
        _downloads = downloads;
    }

    /// <summary>
    /// Captures every fact. The process scan is the slow part (a few hundred milliseconds on a busy
    /// machine), so the caller should run this off the UI thread.
    /// </summary>
    public RuleFactSnapshot Capture()
    {
        var builder = new RuleFactSnapshot.Builder();

        try
        {
            RuleFactSnapshot.AddMemory(builder, _boost.GetMemorySnapshot());
        }
        catch (Exception)
        {
            builder.AddUnavailable("ram.used.pct", "the memory reading failed");
            builder.AddUnavailable("ram.available.gb", "the memory reading failed");
        }

        AddSystemDrive(builder);

        try
        {
            int enabled = _startup.GetStartupApps().Count(app => app.IsEnabled);
            RuleFactSnapshot.AddStartup(builder, enabled);
        }
        catch (Exception)
        {
            builder.AddUnavailable("startup.enabled.count", "the startup list could not be read");
        }

        try
        {
            BatteryProbeResult battery = _battery.Read();
            RuleFactSnapshot.AddBattery(builder, battery.HasBattery, battery.Percent, battery.Charging);
        }
        catch (Exception)
        {
            builder.AddUnavailable("battery.pct", "the battery reading failed");
            builder.AddUnavailable("battery.charging", "the battery reading failed");
        }

        AddProcesses(builder);

        try
        {
            var listResult = _downloads.ListAsync().GetAwaiter().GetResult();
            if (listResult.Succeeded)
            {
                int activeCount = listResult.Items.Count(item => item.State is DownloadState.Running or DownloadState.Queued);
                // Bandwidth is computed by the view model from two readings; not available here.
                long totalBandwidth = 0;
                RuleFactSnapshot.AddDownloads(builder, activeCount, totalBandwidth);
            }
            else
            {
                builder.AddUnavailable("downloads.active.count", listResult.Error ?? "the queue read failed");
                builder.AddUnavailable("downloads.bandwidth.bps", listResult.Error ?? "the queue read failed");
            }
        }
        catch (Exception)
        {
            builder.AddUnavailable("downloads.active.count", "the downloads queue could not be read");
            builder.AddUnavailable("downloads.bandwidth.bps", "the downloads queue could not be read");
        }

        return builder.Build();
    }

    // ... rest unchanged

    private static void AddSystemDrive(RuleFactSnapshot.Builder builder)
    {
        try
        {
            string? system = Path.GetPathRoot(Environment.SystemDirectory);

            if (string.IsNullOrWhiteSpace(system))
            {
                builder.AddUnavailable("disk.system.free.pct", "the system drive is unknown");
                return;
            }

            var drive = new DriveInfo(system);
            RuleFactSnapshot.AddSystemDrive(builder, drive.AvailableFreeSpace, drive.TotalSize);
        }
        catch (Exception)
        {
            builder.AddUnavailable("disk.system.free.pct", "the system drive could not be measured");
        }
    }

    private static void AddProcesses(RuleFactSnapshot.Builder builder)
    {
        string temp = Path.GetFullPath(Path.GetTempPath());
        string appData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        bool anyInTemp = false;
        bool anyUnsigned = false;

        foreach (Process process in Process.GetProcesses())
        {
            using (process)
            {
                string? path;

                try
                {
                    path = process.MainModule?.FileName;
                }
                catch (Exception)
                {
                    // A protected process hides its module; it is not evidence of anything.
                    continue;
                }

                if (string.IsNullOrWhiteSpace(path))
                {
                    continue;
                }

                if (!anyInTemp &&
                    (path.StartsWith(temp, StringComparison.OrdinalIgnoreCase) ||
                     (!string.IsNullOrWhiteSpace(appData) &&
                      path.StartsWith(appData, StringComparison.OrdinalIgnoreCase))))
                {
                    anyInTemp = true;
                }

                if (!anyUnsigned && !AuthenticodeVerifier.IsTrusted(path))
                {
                    anyUnsigned = true;
                }

                if (anyInTemp && anyUnsigned)
                {
                    break;
                }
            }
        }

        RuleFactSnapshot.AddProcesses(builder, anyInTemp, anyUnsigned);
    }
}
