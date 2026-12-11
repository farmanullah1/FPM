// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core;
using PCManager.Core.Persistence;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Restore;

public interface IStartupChangeJournal
{
    IReadOnlyList<StartupChangeRecord> Load(int maximum = 20);
    StartupChangeRecord Record(string appId, string appName, bool enabledBefore, bool enabledAfter);
    void MarkUndone(string recordId);
}

/// <summary>
/// Records only startup toggles that FPM itself completed. The file lives with FPM's other data,
/// so no Windows state has to be guessed when the Restore timeline is opened later.
/// </summary>
public sealed class StartupChangeJournal : IStartupChangeJournal
{
    private const int MaximumEntries = 50;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    private readonly IAppLogger _logger;
    private readonly object _gate = new();

    /// <summary>Set when the file exists but cannot be used, so a later write never clobbers it.</summary>
    private bool _blocked;

    public StartupChangeJournal(IAppLogger logger, string? journalFilePath = null)
    {
        _logger = logger;
        JournalFilePath = journalFilePath ??
            Path.Combine(AppInfo.DataFolder, "restore", "startup-changes.json");
    }

    public string JournalFilePath { get; }

    public IReadOnlyList<StartupChangeRecord> Load(int maximum = 20)
    {
        lock (_gate)
        {
            return Read().Take(Math.Max(0, maximum)).ToList();
        }
    }

    public StartupChangeRecord Record(string appId, string appName, bool enabledBefore, bool enabledAfter)
    {
        lock (_gate)
        {
            var record = new StartupChangeRecord(
                Guid.NewGuid().ToString("N"),
                appId,
                appName,
                enabledBefore,
                enabledAfter,
                DateTime.UtcNow,
                false);
            try
            {
                var entries = Read();

                if (_blocked)
                {
                    _logger.Error("The startup change was not journaled because the existing file could not be read.");
                    return record;
                }

                entries.Insert(0, record);
                Write(entries.Take(MaximumEntries));
            }
            catch (Exception ex)
            {
                _logger.Error("Could not write the startup change journal.", ex);
            }

            return record;
        }
    }

    public void MarkUndone(string recordId)
    {
        lock (_gate)
        {
            try
            {
                var entries = Read();

                if (_blocked)
                {
                    _logger.Error("The startup change was not marked undone because the journal could not be read.");
                    return;
                }

                int index = entries.FindIndex(entry =>
                    string.Equals(entry.Id, recordId, StringComparison.Ordinal));
                if (index >= 0)
                {
                    entries[index] = entries[index] with { Undone = true };
                    Write(entries);
                }
            }
            catch (Exception ex)
            {
                _logger.Error("Could not mark a startup change as undone.", ex);
            }
        }
    }

    private List<StartupChangeRecord> Read()
    {
        try
        {
            if (!File.Exists(JournalFilePath))
            {
                return new List<StartupChangeRecord>();
            }

            string json = File.ReadAllText(JournalFilePath);
            VersionedList.ReadResult<StartupChangeRecord> result =
                VersionedList.Read<StartupChangeRecord>(json, JsonOptions);

            if (result.Ok)
            {
                return result.Entries;
            }

            _blocked = true;
            _logger.Error(result.Problem == "newer"
                ? "The startup change journal was written by a newer FPM; it is left untouched and not shown."
                : "The startup change journal could not be read; it is left untouched and not shown.");
            return new List<StartupChangeRecord>();
        }
        catch (Exception ex)
        {
            _blocked = true;
            _logger.Error("Could not read the startup change journal; it is left untouched and not shown.", ex);
            return new List<StartupChangeRecord>();
        }
    }

    private void Write(IEnumerable<StartupChangeRecord> entries)
    {
        string? directory = Path.GetDirectoryName(JournalFilePath);
        if (!string.IsNullOrWhiteSpace(directory))
        {
            Directory.CreateDirectory(directory);
        }

        string temporary = JournalFilePath + ".tmp";
        File.WriteAllText(temporary, VersionedList.Write(entries, JsonOptions));
        File.Move(temporary, JournalFilePath, overwrite: true);
    }
}
