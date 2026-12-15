// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Models;
using PCManager.Core.Services;

namespace PCManager.Services.Toolbox;

/// <summary>
/// JSON-backed local app usage tracker stored under FPM's data directory.
/// Observes running non-system processes during scans and records UTC timestamps.
/// </summary>
public sealed class LocalAppUsageTracker : IAppUsageTracker
{
    private static readonly TimeSpan RarelyUsedThreshold = TimeSpan.FromDays(30);
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    private readonly string _filePath;
    private readonly object _sync = new();
    private UsageStore _store;

    public LocalAppUsageTracker(string? storagePath = null)
    {
        _filePath = string.IsNullOrWhiteSpace(storagePath)
            ? Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "FPM",
                "app-usage.json")
            : storagePath;
        _store = Load(_filePath);
    }

    public DateTime TrackingStartedUtc
    {
        get
        {
            lock (_sync)
            {
                return _store.TrackingStartedUtc;
            }
        }
    }

    public DateTime? GetLastUsed(InstalledApp app)
    {
        lock (_sync)
        {
            string key = BuildKey(app);
            return _store.LastSeenUtcByKey.TryGetValue(key, out DateTime seen) ? seen : null;
        }
    }

    public bool IsRarelyUsed(InstalledApp app, DateTime utcNow, out string reason)
    {
        lock (_sync)
        {
            string key = BuildKey(app);
            if (_store.LastSeenUtcByKey.TryGetValue(key, out DateTime seen))
            {
                TimeSpan age = utcNow - seen;
                if (age >= RarelyUsedThreshold)
                {
                    int days = Math.Max(30, (int)age.TotalDays);
                    reason = $"Last observed {days} day(s) ago.";
                    return true;
                }

                reason = $"Observed recently ({seen:yyyy-MM-dd}).";
                return false;
            }

            if (utcNow - _store.TrackingStartedUtc >= RarelyUsedThreshold)
            {
                reason = "Not observed in 30+ days of local tracking.";
                return true;
            }

            reason = $"Not observed yet (tracking started {_store.TrackingStartedUtc:yyyy-MM-dd}).";
            return false;
        }
    }

    public void RecordObservedRunning(
        IEnumerable<InstalledApp> installedApps,
        IEnumerable<string> runningProcessNamesOrPaths,
        DateTime utcNow)
    {
        var runningStems = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        foreach (string entry in runningProcessNamesOrPaths)
        {
            string? stem = ExtractStem(entry);
            if (!string.IsNullOrWhiteSpace(stem) && stem.Length >= 3)
            {
                runningStems.Add(stem);
            }
        }

        if (runningStems.Count == 0)
        {
            return;
        }

        lock (_sync)
        {
            bool changed = false;
            foreach (InstalledApp app in installedApps)
            {
                if (!MatchesRunning(app, runningStems))
                {
                    continue;
                }

                string key = BuildKey(app);
                _store.LastSeenUtcByKey[key] = utcNow;
                changed = true;
            }

            if (changed)
            {
                Save(_filePath, _store);
            }
        }
    }

    public static string BuildKey(InstalledApp app) =>
        string.IsNullOrWhiteSpace(app.InstallLocation)
            ? app.Name.Trim().ToLowerInvariant()
            : $"{app.Name.Trim().ToLowerInvariant()}|{app.InstallLocation.Trim().ToLowerInvariant()}";

    private static bool MatchesRunning(InstalledApp app, HashSet<string> runningStems)
    {
        string? iconStem = ExtractStem(app.DisplayIcon);
        if (!string.IsNullOrWhiteSpace(iconStem) && runningStems.Contains(iconStem))
        {
            return true;
        }

        string appName = app.Name.Trim();
        return appName.Length >= 3 && runningStems.Contains(appName);
    }

    private static string? ExtractStem(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw))
        {
            return null;
        }

        string cleaned = raw.Trim().Trim('"');
        int comma = cleaned.IndexOf(',');
        if (comma > 0)
        {
            cleaned = cleaned[..comma].Trim().Trim('"');
        }

        try
        {
            string fileName = Path.GetFileNameWithoutExtension(cleaned);
            return string.IsNullOrWhiteSpace(fileName) ? null : fileName.Trim();
        }
        catch
        {
            return null;
        }
    }

    private static UsageStore Load(string path)
    {
        try
        {
            if (File.Exists(path))
            {
                string json = File.ReadAllText(path);
                UsageStore? parsed = JsonSerializer.Deserialize<UsageStore>(json);
                if (parsed is not null)
                {
                    return parsed;
                }
            }
        }
        catch
        {
            // Fall through to a fresh store if unreadable.
        }

        var fresh = new UsageStore { TrackingStartedUtc = DateTime.UtcNow };
        Save(path, fresh);
        return fresh;
    }

    private static void Save(string path, UsageStore store)
    {
        try
        {
            string? dir = Path.GetDirectoryName(path);
            if (!string.IsNullOrWhiteSpace(dir))
            {
                Directory.CreateDirectory(dir);
            }

            File.WriteAllText(path, JsonSerializer.Serialize(store, JsonOptions));
        }
        catch
        {
            // Best-effort persistence; never crash a scan.
        }
    }

    private sealed class UsageStore
    {
        public DateTime TrackingStartedUtc { get; set; } = DateTime.UtcNow;
        public Dictionary<string, DateTime> LastSeenUtcByKey { get; set; } = new(StringComparer.OrdinalIgnoreCase);
    }
}
