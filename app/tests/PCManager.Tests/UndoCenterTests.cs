// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class UndoCenterTests
{
    [Fact]
    public async Task Refresh_lists_quarantine_newest_first_and_summarises_every_source()
    {
        var harness = Create();
        harness.Quarantine.Entries.Add(Entry("old", "2026-11-20T08:00:00Z", 1_000));
        harness.Quarantine.Entries.Add(Entry("new", "2026-11-29T08:00:00Z", 2_048));
        harness.Whitelist.Entries.Add(@"C:\Projects");
        harness.History.Entries.Add(Run("2026-11-29T09:00:00Z"));
        harness.History.Entries.Add(Run("2026-11-28T09:00:00Z"));
        harness.RecycleBin.Bytes = 4_096;

        await harness.Vm.RefreshAsync();

        Assert.Equal(new[] { "new", "old" }, harness.Vm.QuarantineEntries.Select(entry => entry.Id));
        Assert.Contains("2 file(s)", harness.Vm.QuarantineSummary);
        Assert.Contains(ByteFormatter.Format(3_048), harness.Vm.QuarantineSummary);
        Assert.True(harness.Vm.HasQuarantineEntries);
        Assert.Single(harness.Vm.ProtectedPaths);
        Assert.Contains("1 protected path", harness.Vm.ProtectedSummary);
        Assert.Equal(2, harness.Vm.RecentRuns.Count);
        Assert.Contains("2 recent run(s)", harness.Vm.HistorySummary);
        Assert.Contains(ByteFormatter.Format(4_096), harness.Vm.RecycleBinSummary);
        Assert.Equal("Undo Center refreshed.", harness.Vm.StatusMessage);
    }

    [Fact]
    public async Task Empty_sources_report_honest_text_and_no_rows()
    {
        var harness = Create();

        await harness.Vm.RefreshAsync();

        Assert.Empty(harness.Vm.QuarantineEntries);
        Assert.False(harness.Vm.HasQuarantineEntries);
        Assert.Contains("Quarantine is empty", harness.Vm.QuarantineSummary);
        Assert.Empty(harness.Vm.ProtectedPaths);
        Assert.Contains("No protected paths", harness.Vm.ProtectedSummary);
        Assert.Empty(harness.Vm.RecentRuns);
        Assert.Contains("No cleanup run", harness.Vm.HistorySummary);
        Assert.Contains("0 B", harness.Vm.RecycleBinSummary);
    }

    [Fact]
    public async Task A_successful_restore_reloads_the_list_and_keeps_the_service_message()
    {
        var harness = Create();
        harness.Quarantine.Entries.Add(Entry("one", "2026-11-29T08:00:00Z", 1_000));
        await harness.Vm.RefreshAsync();
        harness.Quarantine.NextRestore = OperationResult.Ok("Restored to its original path.");

        harness.Vm.RestoreCommand.Execute("one");

        Assert.Equal(1, harness.Quarantine.RestoreCalls);
        Assert.Empty(harness.Vm.QuarantineEntries);
        Assert.Contains("Quarantine is empty", harness.Vm.QuarantineSummary);
        Assert.Equal("Restored to its original path.", harness.Vm.StatusMessage);
    }

    [Fact]
    public async Task A_refused_restore_keeps_the_entry_and_reports_why()
    {
        var harness = Create();
        harness.Quarantine.Entries.Add(Entry("one", "2026-11-29T08:00:00Z", 1_000));
        await harness.Vm.RefreshAsync();
        harness.Quarantine.NextRestore =
            OperationResult.Fail("The original path is occupied, so nothing was restored.");

        harness.Vm.RestoreCommand.Execute("one");

        Assert.Single(harness.Vm.QuarantineEntries);
        Assert.Equal(
            "The original path is occupied, so nothing was restored.",
            harness.Vm.StatusMessage);
    }

    [Fact]
    public void Restore_without_an_id_does_nothing()
    {
        var harness = Create();

        harness.Vm.RestoreCommand.Execute(null);
        harness.Vm.RestoreCommand.Execute("  ");

        Assert.Equal(0, harness.Quarantine.RestoreCalls);
    }

    [Fact]
    public void A_throwing_restore_is_reported_without_crashing_the_card()
    {
        var harness = Create();
        harness.Quarantine.RestoreFailure = new InvalidOperationException("locked");

        harness.Vm.RestoreCommand.Execute("one");

        Assert.Contains("could not be restored: locked", harness.Vm.StatusMessage);
        Assert.Single(harness.Logger.Errors);
    }

    [Fact]
    public async Task An_unreadable_recycle_bin_keeps_the_card_alive()
    {
        var harness = Create();
        harness.RecycleBin.Failure = new UnauthorizedAccessException("denied");

        await harness.Vm.RefreshAsync();

        Assert.StartsWith("Recycle Bin size is unavailable: denied", harness.Vm.RecycleBinSummary);
        Assert.Single(harness.Logger.Errors);
    }

    [Fact]
    public async Task Quarantine_preview_is_capped_so_a_large_manifest_cannot_freeze_the_card()
    {
        var harness = Create();
        for (int index = 0; index < 60; index++)
        {
            harness.Quarantine.Entries.Add(Entry($"e{index:00}", $"2026-11-{1 + (index % 28):00}T08:00:00Z", 100));
        }

        await harness.Vm.RefreshAsync();

        Assert.Equal(20, harness.Vm.QuarantineEntries.Count);
        Assert.Contains("60 file(s)", harness.Vm.QuarantineSummary);
        Assert.Contains("20 most recent", harness.Vm.QuarantineSummary);
    }

    [Fact]
    public async Task History_keeps_only_the_newest_five_runs()
    {
        var harness = Create();
        for (int index = 0; index < 8; index++)
        {
            harness.History.Entries.Add(Run($"2026-11-{20 + index:00}T09:00:00Z"));
        }

        await harness.Vm.RefreshAsync();

        Assert.Equal(5, harness.Vm.RecentRuns.Count);
    }

    [Fact]
    public void Open_commands_use_the_shell_and_the_reports_folder()
    {
        var harness = Create();

        harness.Vm.OpenRecycleBinCommand.Execute(null);
        harness.Vm.OpenReportsCommand.Execute(null);

        Assert.Equal("explorer.exe", harness.Launcher.Started.FileName);
        Assert.Equal("shell:RecycleBinFolder", harness.Launcher.Started.Arguments);
        Assert.Equal(@"C:\reports", harness.Launcher.OpenedFolder);
    }

    [Fact]
    public async Task A_failed_refresh_is_logged_and_reported()
    {
        var harness = Create();
        harness.Quarantine.Failure = new IOException("missing manifest");

        await harness.Vm.RefreshAsync();

        Assert.Contains("Undo Center could not be refreshed: missing manifest", harness.Vm.StatusMessage);
        Assert.Single(harness.Logger.Errors);
    }

    private static Harness Create()
    {
        var quarantine = new FakeQuarantine();
        var whitelist = new FakeWhitelist();
        var history = new FakeHistory();
        var exporter = new FakeExporter();
        var recycleBin = new FakeRecycleBin();
        var launcher = new FakeLauncher();
        var logger = new FakeLogger();

        return new Harness(
            new UndoCenterViewModel(
                quarantine,
                whitelist,
                history,
                exporter,
                recycleBin,
                launcher,
                logger),
            quarantine,
            whitelist,
            history,
            recycleBin,
            launcher,
            logger);
    }

    private static QuarantineEntry Entry(string id, string timestamp, long bytes) =>
        new(
            id,
            $@"C:\Temp\{id}.tmp",
            $@"C:\Quarantine\{id}.bin",
            DateTime.Parse(timestamp).ToUniversalTime(),
            "hash",
            bytes,
            "rule",
            "cleaned by rule");

    private static CleanupHistoryEntry Run(string timestamp) =>
        new(
            DateTime.Parse(timestamp).ToUniversalTime(),
            "plan",
            DryRun: false,
            EstimatedBytes: 4_096,
            BytesDeleted: 4_096,
            FilesDeleted: 3,
            FilesSkipped: 1,
            Summary: "test run");

    private sealed record Harness(
        UndoCenterViewModel Vm,
        FakeQuarantine Quarantine,
        FakeWhitelist Whitelist,
        FakeHistory History,
        FakeRecycleBin RecycleBin,
        FakeLauncher Launcher,
        FakeLogger Logger);

    private sealed class FakeQuarantine : IQuarantineService
    {
        public List<QuarantineEntry> Entries { get; } = new();

        public OperationResult NextRestore { get; set; } = OperationResult.Ok("restored");

        public Exception? Failure { get; set; }

        public Exception? RestoreFailure { get; set; }

        public int RestoreCalls { get; private set; }

        public string RootPath => @"C:\Quarantine";

        public string ManifestPath => @"C:\Quarantine\manifest.json";

        public IReadOnlyList<QuarantineEntry> GetEntries()
        {
            if (Failure is not null)
            {
                throw Failure;
            }

            return Entries.ToArray();
        }

        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths,
            string ruleId,
            string reason) => Array.Empty<QuarantineFileResult>();

        public OperationResult Restore(string entryId)
        {
            RestoreCalls++;

            if (RestoreFailure is not null)
            {
                throw RestoreFailure;
            }

            if (NextRestore.Success)
            {
                Entries.RemoveAll(entry => entry.Id == entryId);
            }

            return NextRestore;
        }

        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
    }

    private sealed class FakeWhitelist : IWhitelistService
    {
        public List<string> Entries { get; } = new();

        public string FilePath => @"C:\App\whitelist.json";

        public IReadOnlyList<string> GetEntries() => Entries.ToArray();

        public bool IsWhitelisted(string path) => Entries.Contains(path);

        public void Reload()
        {
        }

        public void Add(string path) => Entries.Add(path);

        public bool Remove(string path) => Entries.Remove(path);
    }

    private sealed class FakeHistory : ICleanupHistoryService
    {
        public List<CleanupHistoryEntry> Entries { get; } = new();

        public string HistoryFilePath => @"C:\App\history.jsonl";

        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) =>
            Entries.Take(maximum).ToArray();

        public void Add(CleanupReport report)
        {
        }

        public void Clear() => Entries.Clear();
    }

    private sealed class FakeExporter : ICleanupReportExporter
    {
        public string ReportsFolder => @"C:\reports";

        public string ExportMarkdown(CleanupReport report) => "report.md";

        public string ExportCsv(CleanupReport report) => "report.csv";
    }

    private sealed class FakeRecycleBin : IRecycleBinService
    {
        public long Bytes { get; set; }

        public Exception? Failure { get; set; }

        public long GetSize() => Failure is not null ? throw Failure : Bytes;

        public long Empty() => 0;
    }

    private sealed class FakeLauncher : IToolLauncher
    {
        public (string FileName, string? Arguments) Started { get; private set; }

        public string? OpenedFolder { get; private set; }

        public void Start(string fileName, string? arguments = null) => Started = (fileName, arguments);

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path) => OpenedFolder = path;
    }

    private sealed class FakeLogger : IAppLogger
    {
        public List<string> Errors { get; } = new();

        public string LogFilePath => "test.log";

        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null) => Errors.Add(message);
    }
}
