// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Infrastructure;

public sealed class PrivacyDataService : IPrivacyDataService
{
    private readonly IWhitelistService _whitelist;
    private readonly IQuarantineService _quarantine;
    private readonly ICleanupHistoryService _history;
    private readonly ICleanupReportExporter _exporter;
    private readonly IGrowthWatchService _growth;
    private readonly ISettingsService _settings;
    private readonly IPortableModeService? _portable;
    private readonly string _dataRoot;

    public PrivacyDataService(
        IWhitelistService whitelist,
        IQuarantineService quarantine,
        ICleanupHistoryService history,
        ICleanupReportExporter exporter,
        IGrowthWatchService growth,
        ISettingsService settings,
        IAppLogger logger,
        IPortableModeService? portable = null,
        string? dataRoot = null)
    {
        _whitelist = whitelist;
        _quarantine = quarantine;
        _history = history;
        _exporter = exporter;
        _growth = growth;
        _settings = settings;
        _portable = portable;
        _dataRoot = dataRoot ?? AppInfo.DataFolder;
    }

    public PrivacyReport Inspect()
    {
        string root = _dataRoot;
        string logs = Path.Combine(root, "logs");
        string debloat = Path.Combine(root, "debloat");
        string android = Path.Combine(root, "android");

        var locations = new List<DataLocation>
        {
            new("data", "Data folder", root, true,
                "Holds everything below. Delete it only after closing FPM.",
                "The root FPM resolves at startup; portable mode points this beside the executable."),
            new("settings", "Settings", Path.Combine(root, "settings.json"), false,
                "Kept until you replace it through Export/Import or reset FPM.",
                "Appearance, Smart Boost, quarantine retention, quiet hours and other preferences."),
            new("logs", "Logs", logs, true,
                "One file per day (app-yyyyMMdd.log), 2 MB cap per file, not pruned automatically.",
                "Messages and exception text only — never file contents, tokens or environment values."),
            new("history", "Cleanup history", _history.HistoryFilePath, false,
                "Newest 50 runs; older entries drop off as new runs are recorded.",
                "Measured totals per completed run, used by the history list and Health Score."),
            new("reports", "Cleanup reports", _exporter.ReportsFolder, true,
                "One Markdown or CSV file per export; kept until you delete it.",
                "Human-readable copies of the same measured report the app shows."),
            new("quarantine", "Quarantine", _quarantine.RootPath, true,
                $"Retention {_settings.Current.QuarantineRetentionDays} days and a " +
                $"{ByteFormatter.Format(_settings.Current.QuarantineMaxBytes)} cap, applied when cleanup runs.",
                "Files moved out of the way instead of deleted; restore them from the Undo Center."),
            new("whitelist", "Protected paths", _whitelist.FilePath, false,
                "Kept until you remove a path.",
                "Folders scans skip and the safety guard refuses."),
            new("growth", "Growth snapshots", _growth.HistoryFilePath, false,
                $"Snapshots kept for {RetentionText(_growth.Retention)}; at most one every six hours.",
                "Free-space readings per volume used for the Growth Watch forecast."),
            new("debloat-journal", "Debloat journal", Path.Combine(debloat, "journal"), true,
                "Kept until you delete it; FPM never prunes it.",
                "What each debloat action changed and how to reverse it."),
            new("debloat-backups", "Debloat backups", Path.Combine(debloat, "backups"), true,
                "Kept until you delete it; FPM never prunes it.",
                "Registry and policy exports taken before a debloat change."),
            new("android-backups", "Android backups", Path.Combine(android, "backups"), true,
                "Kept until you delete it; FPM never prunes it.",
                "Package state exported before an Android debloat action."),
            new("android-lists", "Android package lists", Path.Combine(android, "lists"), true,
                "Replaced only when you request a list update.",
                "Package metadata cached for the Android page."),
            new("android-log", "Android action log", Path.Combine(android, "android_actions.log"), false,
                "Append-only; kept until you delete it.",
                "Each device action with its result."),
            new("adb", "Android platform-tools", Path.Combine(root, "tools", "platform-tools"), true,
                "Downloaded only after your consent; delete the folder to remove it.",
                "Google's adb build, used only for the Android page."),
            new("toolbox", "Toolbox layout", Path.Combine(root, "toolbox.layout.json"), false,
                "Kept until you reset the layout.",
                "Your Toolbox tile arrangement."),
        };

        return new PrivacyReport(
            DataRoot: root,
            ModeText: AppInfo.IsDevInstance
                ? "Dev instance"
                : _portable?.Status.ModeText ?? "Installed mode",
            ModeReason: _portable?.Status.Reason
                ?? "No portable.flag or --portable was found, so FPM keeps its per-user data folder.",
            Locations: locations.Select(Inspect).ToArray(),
            NetworkText:
                "No request is made at launch or in the background. The only network calls are ones " +
                "you start: the download speed test, the Android package-list update and the optional " +
                "ADB download.",
            NotStoredText:
                "FPM stores no telemetry, no file contents, no clipboard or keystroke history and no " +
                "account. Export files stay in the data folder above.");
    }

    public OperationResult ClearLogs()
    {
        string folder = Path.Combine(_dataRoot, "logs");
        try
        {
            if (!Directory.Exists(folder))
            {
                return OperationResult.Ok("No log files to delete.");
            }

            int deleted = 0;
            int inUse = 0;
            foreach (string file in Directory.EnumerateFiles(folder, "*.log"))
            {
                try
                {
                    File.Delete(file);
                    deleted++;
                }
                catch (IOException)
                {
                    inUse++;
                }
                catch (UnauthorizedAccessException)
                {
                    inUse++;
                }
            }

            return OperationResult.Ok(inUse == 0
                ? $"Deleted {deleted} log file(s)."
                : $"Deleted {deleted} log file(s); {inUse} still in use and removed next time.");
        }
        catch (Exception ex)
        {
            return OperationResult.Fail($"Logs could not be cleared: {ex.Message}");
        }
    }

    public OperationResult ClearGrowthSnapshots()
    {
        try
        {
            _growth.ClearHistory();
            return OperationResult.Ok("Growth snapshots cleared.");
        }
        catch (Exception ex)
        {
            return OperationResult.Fail($"Growth snapshots could not be cleared: {ex.Message}");
        }
    }

    public OperationResult ClearCleanupHistory()
    {
        try
        {
            _history.Clear();
            return OperationResult.Ok("Cleanup history cleared.");
        }
        catch (Exception ex)
        {
            return OperationResult.Fail($"Cleanup history could not be cleared: {ex.Message}");
        }
    }

    private static DataLocationStatus Inspect(DataLocation location)
    {
        try
        {
            if (location.IsFolder)
            {
                if (!Directory.Exists(location.Path))
                {
                    return new DataLocationStatus(location, false, 0, 0, null);
                }

                string[] files = Directory.GetFiles(location.Path, "*", SearchOption.AllDirectories);
                long bytes = files.Sum(file =>
                {
                    try
                    {
                        return new FileInfo(file).Length;
                    }
                    catch (IOException)
                    {
                        return 0L;
                    }
                });

                return new DataLocationStatus(location, true, bytes, files.Length, null);
            }

            if (!File.Exists(location.Path))
            {
                return new DataLocationStatus(location, false, 0, 0, null);
            }

            return new DataLocationStatus(
                location, true, new FileInfo(location.Path).Length, 1, null);
        }
        catch (Exception ex)
        {
            return new DataLocationStatus(location, false, 0, 0, ex.Message);
        }
    }

    private static string RetentionText(SnapshotRetention retention) => retention switch
    {
        SnapshotRetention.Days7 => "7 days",
        SnapshotRetention.Days90 => "90 days",
        SnapshotRetention.Unlimited => "unlimited time",
        _ => "30 days",
    };
}
