using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;
using PCManager.Services.Restore;
using Xunit;

namespace PCManager.Tests;

public sealed class RestoreTimelineTests
{
    [Fact]
    public void Timeline_lists_real_quarantine_entries_before_cleanup_history()
    {
        var quarantine = new FakeQuarantine();
        quarantine.Entries.Add(new QuarantineEntry(
            "q1",
            @"C:\Temp\cache.bin",
            @"C:\FPM\quarantine\cache.bin",
            new DateTime(2026, 12, 4, 12, 0, 0, DateTimeKind.Utc),
            string.Empty,
            4096,
            "windows.temp",
            "Measured temporary cache"));
        var history = new FakeHistory();
        var service = new UndoTimelineService(history, quarantine, new TestLogger());

        IReadOnlyList<UndoEntry> entries = service.Load();

        UndoEntry quarantineEntry = Assert.Single(entries, entry => entry.Type == "Cleanup");
        Assert.True(quarantineEntry.UndoAvailable);
        Assert.Equal("Restore", quarantineEntry.ActionText);
    }

    [Fact]
    public async Task Quarantine_entry_can_be_restored_through_the_timeline()
    {
        var quarantine = new FakeQuarantine();
        quarantine.Entries.Add(new QuarantineEntry(
            "q1",
            @"C:\Temp\cache.bin",
            @"C:\FPM\quarantine\cache.bin",
            DateTime.UtcNow,
            string.Empty,
            4096,
            "windows.temp",
            "Measured temporary cache"));
        var service = new UndoTimelineService(
            new FakeHistory(),
            quarantine,
            new TestLogger());

        OperationResult result = await Task.FromResult(service.Undo("quarantine:q1"));

        Assert.True(result.Success);
        Assert.Equal("q1", quarantine.LastRestoredId);
    }

    [Fact]
    public void Permanent_cleanup_run_is_not_claimed_as_reversible()
    {
        var history = new FakeHistory();
        history.Entries.Add(new CleanupHistoryEntry(
            DateTime.UtcNow,
            "plan1",
            false,
            8192,
            8192,
            2,
            0,
            "Cleaned 2 files"));
        var service = new UndoTimelineService(history, new FakeQuarantine(), new TestLogger());

        UndoEntry entry = Assert.Single(service.Load());

        Assert.False(entry.UndoAvailable);
        Assert.Contains("not reversible", entry.Reason, StringComparison.OrdinalIgnoreCase);
    }

    private sealed class FakeHistory : ICleanupHistoryService
    {
        public string HistoryFilePath => "cleanup-history.json";
        public List<CleanupHistoryEntry> Entries { get; } = new();
        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) =>
            Entries.Take(maximum).ToList();
        public void Add(CleanupReport report) { }
        public void Clear() => Entries.Clear();
    }

    private sealed class FakeQuarantine : IQuarantineService
    {
        public string RootPath => "quarantine";
        public string ManifestPath => "quarantine.json";
        public string? LastRestoredId { get; private set; }
        public List<QuarantineEntry> Entries { get; } = new();
        public IReadOnlyList<QuarantineEntry> GetEntries() => Entries;
        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths,
            string ruleId,
            string reason) => Array.Empty<QuarantineFileResult>();
        public OperationResult Restore(string entryId)
        {
            LastRestoredId = entryId;
            return OperationResult.Ok("Restored");
        }
        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
    }
}
