// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using PCManager.Core.Audio;
using PCManager.Core.Persistence;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Audio;

/// <summary>
/// Ownership journal at <c>%LOCALAPPDATA%\FPM\audio-guard\journal.json</c>. Before FPM mutes, it
/// records the target, previous mute/volume, time and reason; restore uses the entry and never
/// overwrites a newer manual change (L19). The file uses the schema-versioned envelope, atomic
/// temp-to-move writes, and malformed or newer files are left untouched.
/// </summary>
public sealed class AudioGuardJournal
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
        WriteIndented = true,
    };

    private readonly string _filePath;
    private readonly IAppLogger? _logger;
    private readonly object _gate = new();

    /// <summary>Set when the file exists but cannot be used, so a later write never clobbers it.</summary>
    private bool _blocked;

    public AudioGuardJournal(string filePath, IAppLogger? logger = null)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(filePath);
        _filePath = filePath;
        _logger = logger;
    }

    public string JournalFilePath => _filePath;

    /// <summary>True when the existing file could not be read and is left untouched.</summary>
    public bool IsBlocked
    {
        get
        {
            lock (_gate)
            {
                return _blocked;
            }
        }
    }

    public IReadOnlyList<AudioGuardJournalEntry> Entries
    {
        get
        {
            lock (_gate)
            {
                return Read();
            }
        }
    }

    /// <summary>Adds one entry atomically. False when the journal is unreadable or the write failed.</summary>
    public bool TryAdd(AudioGuardJournalEntry entry)
    {
        ArgumentNullException.ThrowIfNull(entry);

        lock (_gate)
        {
            List<AudioGuardJournalEntry> entries = Read();
            if (_blocked)
            {
                return false;
            }

            entries.Add(entry);
            return TryWrite(entries);
        }
    }

    /// <summary>Removes one entry atomically. True when it is gone (or was absent).</summary>
    public bool TryRemove(string journalId)
    {
        lock (_gate)
        {
            List<AudioGuardJournalEntry> entries = Read();
            if (_blocked)
            {
                return false;
            }

            int removed = entries.RemoveAll(entry =>
                string.Equals(entry.JournalId, journalId, StringComparison.Ordinal));
            return removed == 0 || TryWrite(entries);
        }
    }

    private List<AudioGuardJournalEntry> Read()
    {
        if (_blocked)
        {
            return new List<AudioGuardJournalEntry>();
        }

        try
        {
            if (!File.Exists(_filePath))
            {
                return new List<AudioGuardJournalEntry>();
            }

            string json = File.ReadAllText(_filePath);
            VersionedList.ReadResult<AudioGuardJournalEntry> result =
                VersionedList.Read<AudioGuardJournalEntry>(json, JsonOptions);

            if (result.Ok)
            {
                return result.Entries;
            }

            _blocked = true;
            _logger?.Error(result.Problem == "newer"
                ? "The audio guard journal was written by a newer FPM; it is left untouched and not used."
                : "The audio guard journal could not be read; it is left untouched and not used.");
            return new List<AudioGuardJournalEntry>();
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException)
        {
            _blocked = true;
            _logger?.Error("Could not read the audio guard journal; it is left untouched and not used.", ex);
            return new List<AudioGuardJournalEntry>();
        }
    }

    private bool TryWrite(List<AudioGuardJournalEntry> entries)
    {
        string temporary = $"{_filePath}.{Guid.NewGuid():N}.tmp";
        try
        {
            string? directory = Path.GetDirectoryName(_filePath);
            if (!string.IsNullOrWhiteSpace(directory))
            {
                Directory.CreateDirectory(directory);
            }

            string json = VersionedList.Write(entries, JsonOptions);
            File.WriteAllText(temporary, json, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            File.Move(temporary, _filePath, overwrite: true);
            return true;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            _logger?.Error("Could not write the audio guard journal.", ex);
            return false;
        }
        finally
        {
            try
            {
                if (File.Exists(temporary))
                {
                    File.Delete(temporary);
                }
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            {
                // The temporary file is harmless and stays beside the journal for a later cleanup.
            }
        }
    }
}
