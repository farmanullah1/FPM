// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;
using Xunit;

namespace PCManager.Tests;

public sealed class PrivacyTests
{
    [Fact]
    public void Every_location_uses_the_resolved_data_root()
    {
        string root = TemporaryFolder();

        try
        {
            PrivacyReport report = Service(root).Inspect();

            Assert.Equal(root, report.DataRoot);
            Assert.Contains(report.Locations, l => l.Location.Path == Path.Combine(root, "settings.json"));
            Assert.Contains(report.Locations, l => l.Location.Path == Path.Combine(root, "logs"));
            Assert.Contains(report.Locations, l => l.Location.Path == Path.Combine(root, "quarantine"));
            Assert.All(report.Locations, l => Assert.StartsWith(root, l.Location.Path, StringComparison.OrdinalIgnoreCase));
            Assert.Equal($"{report.Locations.Count} location(s) listed.", report.LocationCountText);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Missing_folders_are_reported_as_not_created_without_being_created()
    {
        string root = TemporaryFolder();

        try
        {
            PrivacyReport report = Service(root).Inspect();
            DataLocationStatus logs = report.Locations.Single(l => l.Location.Key == "logs");

            Assert.False(logs.Exists);
            Assert.Equal("Not created yet", logs.SizeText);
            Assert.False(Directory.Exists(Path.Combine(root, "logs")));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Folder_sizes_add_up_real_files()
    {
        string root = TemporaryFolder();

        try
        {
            string logs = Path.Combine(root, "logs");
            Directory.CreateDirectory(logs);
            File.WriteAllBytes(Path.Combine(logs, "a.log"), new byte[100]);
            File.WriteAllBytes(Path.Combine(logs, "b.log"), new byte[50]);

            DataLocationStatus status = Service(root).Inspect().Locations.Single(l => l.Location.Key == "logs");

            Assert.True(status.Exists);
            Assert.Equal(150, status.Bytes);
            Assert.Equal(2, status.Files);
            Assert.Contains("150 B", status.SizeText, StringComparison.Ordinal);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Clearing_logs_deletes_only_log_files()
    {
        string root = TemporaryFolder();

        try
        {
            string logs = Path.Combine(root, "logs");
            Directory.CreateDirectory(logs);
            File.WriteAllText(Path.Combine(logs, "app-20260101.log"), "one");
            File.WriteAllText(Path.Combine(logs, "app-20260102.log"), "two");
            File.WriteAllText(Path.Combine(logs, "keep.txt"), "not a log");

            OperationResult result = Service(root).ClearLogs();

            Assert.True(result.Success);
            Assert.Contains("Deleted 2 log file(s)", result.Message, StringComparison.Ordinal);
            Assert.True(File.Exists(Path.Combine(logs, "keep.txt")));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Clearing_logs_without_a_folder_says_so()
    {
        string root = TemporaryFolder();

        try
        {
            OperationResult result = Service(root).ClearLogs();

            Assert.True(result.Success);
            Assert.Equal("No log files to delete.", result.Message);
            Assert.False(Directory.Exists(Path.Combine(root, "logs")));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Clearing_history_uses_the_history_service_and_clearing_growth_uses_the_snapshots()
    {
        string root = TemporaryFolder();

        try
        {
            var history = new FakeHistory(root);
            var growth = new FakeGrowth(root);
            PrivacyDataService service = Service(root, history: history, growth: growth);

            Assert.True(service.ClearCleanupHistory().Success);
            Assert.True(service.ClearGrowthSnapshots().Success);
            Assert.Equal(1, history.ClearCalls);
            Assert.Equal(1, growth.ClearCalls);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Retention_text_comes_from_the_live_settings_and_snapshot_retention()
    {
        string root = TemporaryFolder();

        try
        {
            var settings = new FakeSettings();
            settings.Current.QuarantineRetentionDays = 21;
            var growth = new FakeGrowth(root) { Retention = SnapshotRetention.Days90 };

            PrivacyReport report = Service(root, settings: settings, growth: growth).Inspect();

            Assert.Contains("21 days", report.Locations.Single(l => l.Location.Key == "quarantine").Location.Retention);
            Assert.Contains("90 days", report.Locations.Single(l => l.Location.Key == "growth").Location.Retention);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Network_and_not_stored_statements_name_the_real_behaviour()
    {
        PrivacyReport report = Service(TemporaryFolder()).Inspect();

        Assert.Contains("speed test", report.NetworkText, StringComparison.Ordinal);
        Assert.Contains("ADB", report.NetworkText, StringComparison.Ordinal);
        Assert.Contains("no telemetry", report.NotStoredText, StringComparison.OrdinalIgnoreCase);
        Assert.Contains("no account", report.NotStoredText, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public void Portable_mode_text_is_shown_when_a_portable_service_exists()
    {
        string root = TemporaryFolder();

        try
        {
            PrivacyReport report = Service(root, portable: new FakePortable()).Inspect();

            Assert.Equal("Portable mode", report.ModeText);
            Assert.Contains("portable.flag", report.ModeReason, StringComparison.Ordinal);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    private static PrivacyDataService Service(
        string root,
        FakeHistory? history = null,
        FakeGrowth? growth = null,
        FakeSettings? settings = null,
        FakePortable? portable = null) =>
        new(
            new FakeWhitelist(root),
            new FakeQuarantine(root),
            history ?? new FakeHistory(root),
            new FakeExporter(root),
            growth ?? new FakeGrowth(root),
            settings ?? new FakeSettings(),
            new TestLogger(),
            portable,
            root);

    private static string TemporaryFolder()
    {
        string folder = Path.Combine(Path.GetTempPath(), "fpm-privacy-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(folder);
        return folder;
    }

    private sealed class FakeWhitelist(string root) : IWhitelistService
    {
        public string FilePath => Path.Combine(root, "whitelist.json");

        public IReadOnlyList<string> GetEntries() => Array.Empty<string>();

        public bool IsWhitelisted(string path) => false;

        public void Reload()
        {
        }

        public void Add(string path)
        {
        }

        public bool Remove(string path) => false;
    }

    private sealed class FakeQuarantine(string root) : IQuarantineService
    {
        public string RootPath => Path.Combine(root, "quarantine");

        public string ManifestPath => Path.Combine(RootPath, "manifest.json");

        public IReadOnlyList<QuarantineEntry> GetEntries() => Array.Empty<QuarantineEntry>();

        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths, string ruleId, string reason) =>
            Array.Empty<QuarantineFileResult>();

        public OperationResult Restore(string entryId) => OperationResult.Fail("not supported");

        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) =>
            new(0, 0);
    }

    private sealed class FakeHistory(string root) : ICleanupHistoryService
    {
        public int ClearCalls { get; private set; }

        public string HistoryFilePath => Path.Combine(root, "cleanup_history.json");

        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) =>
            Array.Empty<CleanupHistoryEntry>();

        public void Add(CleanupReport report)
        {
        }

        public void Clear() => ClearCalls++;
    }

    private sealed class FakeExporter(string root) : ICleanupReportExporter
    {
        public string ReportsFolder => Path.Combine(root, "reports");

        public string ExportMarkdown(CleanupReport report) => "report.md";

        public string ExportCsv(CleanupReport report) => "report.csv";
    }

    private sealed class FakeGrowth(string root) : IGrowthWatchService
    {
        public int ClearCalls { get; private set; }

        public SnapshotRetention Retention { get; init; } = SnapshotRetention.Days30;

        public string HistoryFilePath => Path.Combine(root, "storage", "growth.json");

        public bool IsPaused => false;

        public Task<StorageGrowthReport> GetReportAsync(
            bool recordSnapshot, CancellationToken cancellationToken = default) =>
            throw new NotSupportedException();

        public void SetPaused(bool paused)
        {
        }

        public void SetRetention(SnapshotRetention retention)
        {
        }

        public void SetLimits(string volumeName, double minimumFreeGb, double budgetUsedGb)
        {
        }

        public void ClearHistory() => ClearCalls++;

        public string Export() => string.Empty;
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public void Save()
        {
        }
    }

    private sealed class FakePortable : IPortableModeService
    {
        public PortableModeStatus Status { get; } = new(
            true, "Portable mode", "portable.flag beside the executable chose .\\Data.", "portable.flag");

        public bool AllowsStartupRegistration => false;

        public bool IsPortable => true;

        public string StartupBlockedReason => "Portable mode keeps startup registration off.";
    }
}
