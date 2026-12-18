// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Audio;
using PCManager.Core.Persistence;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardJournalTests
{
    private static readonly JsonSerializerOptions Options = new() { WriteIndented = true };

    private static AudioGuardJournalEntry Entry(string id = "entry-1", string endpointId = "speaker") =>
        new(
            id,
            endpointId,
            WasMuted: false,
            PreviousVolumePercent: 70f,
            Reason: "Earphones disconnected",
            RecordedAt: new DateTimeOffset(2026, 12, 18, 12, 0, 0, TimeSpan.Zero));

    [Fact]
    public void TryAdd_writes_a_versioned_envelope_without_leaving_temp_files()
    {
        using var temp = new TempJournal();
        var logger = new TestLogger();
        var journal = new AudioGuardJournal(temp.Path, logger);

        Assert.True(journal.TryAdd(Entry()));

        string json = File.ReadAllText(temp.Path);
        Assert.Contains("\"schemaVersion\": 1", json, StringComparison.Ordinal);
        Assert.Empty(Directory.GetFiles(Path.GetDirectoryName(temp.Path)!, "*.tmp"));

        VersionedList.ReadResult<AudioGuardJournalEntry> result =
            VersionedList.Read<AudioGuardJournalEntry>(json, Options);
        Assert.True(result.Ok);
        AudioGuardJournalEntry stored = Assert.Single(result.Entries);
        Assert.Equal("entry-1", stored.JournalId);
        Assert.Equal("speaker", stored.EndpointId);
        Assert.False(stored.WasMuted);
        Assert.Equal(70f, stored.PreviousVolumePercent);
        Assert.Equal("Earphones disconnected", stored.Reason);
        Assert.Empty(logger.Errors);
    }

    [Fact]
    public void A_legacy_bare_array_is_read_and_rewritten_in_the_envelope()
    {
        using var temp = new TempJournal();
        Directory.CreateDirectory(Path.GetDirectoryName(temp.Path)!);
        File.WriteAllText(temp.Path, JsonSerializer.Serialize(new[] { Entry("legacy") }, Options));

        var journal = new AudioGuardJournal(temp.Path);

        Assert.Equal("legacy", Assert.Single(journal.Entries).JournalId);
        Assert.True(journal.TryAdd(Entry("new")));
        Assert.Contains("\"schemaVersion\": 1", File.ReadAllText(temp.Path), StringComparison.Ordinal);
        Assert.Equal(2, journal.Entries.Count);
    }

    [Fact]
    public void A_newer_file_is_left_untouched_and_blocks_writes()
    {
        using var temp = new TempJournal();
        Directory.CreateDirectory(Path.GetDirectoryName(temp.Path)!);
        const string newer = "{\"schemaVersion\":99,\"entries\":[]}";
        File.WriteAllText(temp.Path, newer);
        var logger = new TestLogger();
        var journal = new AudioGuardJournal(temp.Path, logger);

        Assert.Empty(journal.Entries);
        Assert.True(journal.IsBlocked);
        Assert.False(journal.TryAdd(Entry()));
        Assert.False(journal.TryRemove("entry-1"));
        Assert.Equal(newer, File.ReadAllText(temp.Path));
        Assert.Single(logger.Errors);
        Assert.Contains("newer FPM", logger.Errors[0], StringComparison.Ordinal);
    }

    [Theory]
    [InlineData("not json")]
    [InlineData("")]
    [InlineData("{\"schemaVersion\":1}")]
    [InlineData("42")]
    public void A_malformed_file_is_left_untouched_and_blocks_writes(string original)
    {
        using var temp = new TempJournal();
        Directory.CreateDirectory(Path.GetDirectoryName(temp.Path)!);
        File.WriteAllText(temp.Path, original);
        var journal = new AudioGuardJournal(temp.Path, new TestLogger());

        Assert.Empty(journal.Entries);
        Assert.True(journal.IsBlocked);
        Assert.False(journal.TryAdd(Entry()));
        Assert.Equal(original, File.ReadAllText(temp.Path));
    }

    [Fact]
    public void TryRemove_deletes_only_the_named_entry_and_keeps_others()
    {
        using var temp = new TempJournal();
        var journal = new AudioGuardJournal(temp.Path);
        Assert.True(journal.TryAdd(Entry("first", "speaker")));
        Assert.True(journal.TryAdd(Entry("second", "headphones")));

        Assert.True(journal.TryRemove("first"));

        AudioGuardJournalEntry remaining = Assert.Single(journal.Entries);
        Assert.Equal("second", remaining.JournalId);
        Assert.True(journal.TryRemove("missing"));
        Assert.Single(journal.Entries);
    }

    [Fact]
    public void TryRemove_on_a_missing_file_does_not_create_one()
    {
        using var temp = new TempJournal();
        var journal = new AudioGuardJournal(temp.Path);

        Assert.True(journal.TryRemove("missing"));
        Assert.False(File.Exists(temp.Path));
    }
}
