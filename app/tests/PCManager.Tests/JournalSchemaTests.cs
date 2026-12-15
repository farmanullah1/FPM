// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Debloat;
using PCManager.Core.Persistence;
using PCManager.Core.Restore;
using PCManager.Core.Rules;
using PCManager.Services.Cleanup;
using PCManager.Services.Restore;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V9-74: the journals, the quarantine index and the rule overrides read a 1.0 file (a bare
/// array, or no version field) and never overwrite a file written by a newer FPM.
/// </summary>
public sealed class JournalSchemaTests : IDisposable
{
    private static readonly JsonSerializerOptions Options = new() { WriteIndented = true };

    private readonly string _root = Path.Combine(
        Path.GetTempPath(),
        "fpm-journal-" + Guid.NewGuid().ToString("N"));

    public JournalSchemaTests() => Directory.CreateDirectory(_root);

    public void Dispose()
    {
        try
        {
            Directory.Delete(_root, recursive: true);
        }
        catch (IOException)
        {
            // A locked file must not fail the run.
        }
    }

    [Fact]
    public void A_bare_array_is_read_as_version_zero()
    {
        VersionedList.ReadResult<string> result =
            VersionedList.Read<string>("[\"a\",\"b\"]", Options);

        Assert.True(result.Ok);
        Assert.Equal(0, result.Version);
        Assert.Equal(new[] { "a", "b" }, result.Entries);
    }

    [Fact]
    public void An_envelope_is_read_with_its_version()
    {
        VersionedList.ReadResult<string> result =
            VersionedList.Read<string>("{\"schemaVersion\":1,\"entries\":[\"a\"]}", Options);

        Assert.True(result.Ok);
        Assert.Equal(1, result.Version);
        Assert.Single(result.Entries);
    }

    [Theory]
    [InlineData("{\"schemaVersion\":99,\"entries\":[]}", "newer")]
    [InlineData("{\"schemaVersion\":1}", "shape")]
    [InlineData("not json", "shape")]
    [InlineData("", "shape")]
    public void An_unusable_file_reports_why(string json, string problem)
    {
        VersionedList.ReadResult<string> result = VersionedList.Read<string>(json, Options);

        Assert.False(result.Ok);
        Assert.Equal(problem, result.Problem);
    }

    [Fact]
    public void Cleanup_history_reads_a_legacy_array()
    {
        string path = Path.Combine(_root, "cleanup_history.json");
        var entry = new PCManager.Core.Models.CleanupHistoryEntry(
            DateTime.UtcNow, "plan-1", false, 100, 90, 3, 1, "Freed 90 bytes.");
        File.WriteAllText(path, JsonSerializer.Serialize(new[] { entry }, Options));

        var service = new CleanupHistoryService(new TestLogger(), path);

        Assert.Single(service.GetRecent());
    }

    [Fact]
    public void A_newer_cleanup_history_is_not_overwritten()
    {
        string path = Path.Combine(_root, "cleanup_history.json");
        const string newer = "{\"schemaVersion\":99,\"entries\":[]}";
        File.WriteAllText(path, newer);

        var service = new CleanupHistoryService(new TestLogger(), path);
        service.Add(new PCManager.Core.Models.CleanupReport { Summary = "test" });

        Assert.Equal(newer, File.ReadAllText(path));
    }

    [Fact]
    public void The_startup_journal_reads_a_legacy_array_and_writes_an_envelope()
    {
        string path = Path.Combine(_root, "startup-changes.json");
        var legacy = new StartupChangeRecord("id-1", "app", "App", false, true, DateTime.UtcNow, false);
        File.WriteAllText(path, JsonSerializer.Serialize(new[] { legacy }, Options));

        var journal = new StartupChangeJournal(new TestLogger(), path);
        Assert.Single(journal.Load());

        journal.Record("app-2", "App 2", true, false);

        string written = File.ReadAllText(path);
        Assert.Contains("\"schemaVersion\": 1", written, StringComparison.Ordinal);
        Assert.Equal(2, journal.Load().Count);
    }

    [Fact]
    public void A_newer_startup_journal_is_not_overwritten()
    {
        string path = Path.Combine(_root, "startup-changes.json");
        const string newer = "{\"schemaVersion\":99,\"entries\":[]}";
        File.WriteAllText(path, newer);

        var journal = new StartupChangeJournal(new TestLogger(), path);
        journal.Record("app", "App", false, true);

        Assert.Equal(newer, File.ReadAllText(path));
    }

    [Fact]
    public void A_debloat_record_from_a_newer_fpm_is_skipped_and_counted()
    {
        string directory = Path.Combine(_root, "debloat");
        Directory.CreateDirectory(directory);
        File.WriteAllText(
            Path.Combine(directory, "new.json"),
            "{\"schemaVersion\":99,\"runId\":\"new\"}");
        File.WriteAllText(
            Path.Combine(directory, "old.json"),
            "{\"RunId\":\"old\",\"StartedAtUtc\":\"2026-01-01T00:00:00Z\"}");

        var store = new DebloatJournalStore(directory);
        IReadOnlyList<DebloatRunRecord> records = store.LoadAll();

        Assert.Equal("old", Assert.Single(records).RunId);
        Assert.Equal(1, store.SkippedNewerRecords);
    }

    [Fact]
    public void The_quarantine_index_reads_a_legacy_array_and_refuses_a_newer_one()
    {
        string root = Path.Combine(_root, "quarantine");
        Directory.CreateDirectory(root);
        string manifest = Path.Combine(root, "manifest.json");
        var entry = new PCManager.Core.Models.QuarantineEntry(
            "id-1", "C:\\temp\\a.tmp", "id-1.bin", DateTime.UtcNow, "sha", 10, "rule", "reason");
        File.WriteAllText(manifest, JsonSerializer.Serialize(new[] { entry }, Options));

        Assert.Single(new QuarantineService(new TestLogger(), root).GetEntries());

        File.WriteAllText(manifest, "{\"schemaVersion\":99,\"entries\":[]}");
        Assert.Empty(new QuarantineService(new TestLogger(), root).GetEntries());
    }

    [Fact]
    public void Rule_overrides_from_a_newer_fpm_are_ignored_with_a_reason()
    {
        var shipped = new RuleDocument(1, Array.Empty<Rule>());

        RuleDocument result = RuleOverrides.Apply(
            shipped,
            "{\"schemaVersion\":99,\"rules\":[{\"id\":\"rule-1\",\"enabled\":false}]}",
            out IReadOnlyList<string> warnings);

        Assert.Same(shipped, result);
        Assert.Contains(warnings, warning => warning.Contains("newer FPM", StringComparison.Ordinal));
    }
}
