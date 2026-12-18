// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Text.Json;
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Ownership journal at <c>%LOCALAPPDATA%\FPM\audio-guard\journal.json</c>. Before FPM mutes, it
/// records endpoint id, previous mute/volume, time and reason. Restore uses the entry and never
/// overwrites a newer manual change (L19): if the endpoint's current state differs from the journal
/// (or the journal id is stale), restore does nothing.
/// </summary>
public sealed class AudioGuardJournal
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
        WriteIndented = true,
    };

    private readonly string _filePath;

    public AudioGuardJournal(string path)
    {
        _filePath = path;
    }

    public string Path => _filePath;

    public IReadOnlyList<AudioGuardJournalEntry> Entries
    {
        get
        {
            try
            {
                if (!File.Exists(_filePath))
                {
                    return Array.Empty<AudioGuardJournalEntry>();
                }

                var json = File.ReadAllText(_filePath);
                var entries = JsonSerializer.Deserialize<List<AudioGuardJournalEntry>>(json, JsonOptions);
                return entries is null ? Array.Empty<AudioGuardJournalEntry>() : entries;
            }
            catch (JsonException)
            {
                return Array.Empty<AudioGuardJournalEntry>();
            }
            catch (IOException)
            {
                return Array.Empty<AudioGuardJournalEntry>();
            }
        }
    }

    public void Add(AudioGuardJournalEntry entry)
    {
        var entries = Entries.ToList();
        entries.Add(entry);
        Write(entries);
    }

    public void Remove(string journalId)
    {
        var entries = Entries.Where(e => e.JournalId != journalId).ToList();
        Write(entries);
    }

    /// <summary>
    /// Returns true when <paramref name="entry"/> is still owned by FPM: no later entry for the same
    /// endpoint exists after the recorded time. A stale entry means "not ours" (restore does nothing).
    /// </summary>
    public bool IsStillOwned(AudioGuardJournalEntry entry, DateTimeOffset now)
    {
        if (entry is null)
        {
            return false;
        }

        var entries = Entries;
        var later = entries.FirstOrDefault(e =>
            e.EndpointId == entry.EndpointId &&
            e.RecordedAt > entry.RecordedAt);
        return later is null;
    }

    private void Write(IReadOnlyList<AudioGuardJournalEntry> entries)
    {
        try
        {
            var dir = System.IO.Path.GetDirectoryName(_filePath);
            if (!string.IsNullOrEmpty(dir))
            {
                Directory.CreateDirectory(dir);
            }

            File.WriteAllText(_filePath, JsonSerializer.Serialize(entries, JsonOptions));
        }
        catch (IOException)
        {
            // The journal is best-effort; a failed write must not break the guard.
        }
    }
}