// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Persistence;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Cleanup;

/// <summary>
/// Keeps the last 50 completed runs in `cleanup_history.json`. History is advisory: a read or
/// write failure is logged and never prevents cleanup from running.
/// </summary>
public sealed class CleanupHistoryService : ICleanupHistoryService
{
    private const int MaximumEntries = 50;

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true
    };

    private readonly IAppLogger _logger;
    private readonly object _gate = new();

    /// <summary>Set when the file exists but cannot be used, so a later write never clobbers it.</summary>
    private bool _blocked;

    public CleanupHistoryService(IAppLogger logger, string? historyFilePath = null)
    {
        _logger = logger;
        HistoryFilePath = historyFilePath ?? Path.Combine(AppInfo.DataFolder, "cleanup_history.json");
    }

    public string HistoryFilePath { get; }

    public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20)
    {
        lock (_gate)
        {
            return Read().Take(Math.Max(0, maximum)).ToList();
        }
    }

    public void Clear()
    {
        lock (_gate)
        {
            try
            {
                if (File.Exists(HistoryFilePath))
                {
                    File.Delete(HistoryFilePath);
                }
            }
            catch (Exception ex)
            {
                _logger.Error("Cleanup history could not be cleared.", ex);
                throw;
            }
        }
    }

    public void Add(CleanupReport report)
    {
        lock (_gate)
        {
            try
            {
                var entries = Read();

                if (_blocked)
                {
                    _logger.Error("Cleanup history was not written because the existing file could not be read.");
                    return;
                }

                entries.Insert(0, new CleanupHistoryEntry(
                    report.CompletedUtc,
                    report.PlanId,
                    report.DryRun,
                    report.EstimatedBytes,
                    report.BytesDeleted,
                    report.FilesDeleted,
                    report.FilesSkipped,
                    report.Summary));

                string? directory = Path.GetDirectoryName(HistoryFilePath);

                if (!string.IsNullOrWhiteSpace(directory))
                {
                    Directory.CreateDirectory(directory);
                }

                string temporary = HistoryFilePath + ".tmp";
                File.WriteAllText(
                    temporary,
                    VersionedList.Write(entries.Take(MaximumEntries), JsonOptions));
                File.Move(temporary, HistoryFilePath, overwrite: true);
            }
            catch (Exception ex)
            {
                _logger.Error("Could not write cleanup history.", ex);
            }
        }
    }

    private List<CleanupHistoryEntry> Read()
    {
        try
        {
            if (!File.Exists(HistoryFilePath))
            {
                return new List<CleanupHistoryEntry>();
            }

            string json = File.ReadAllText(HistoryFilePath);
            VersionedList.ReadResult<CleanupHistoryEntry> result =
                VersionedList.Read<CleanupHistoryEntry>(json, JsonOptions);

            if (result.Ok)
            {
                return result.Entries;
            }

            _blocked = true;
            _logger.Error(result.Problem == "newer"
                ? "Cleanup history was written by a newer FPM; it is left untouched and not shown."
                : "Cleanup history could not be read; it is left untouched and not shown.");
            return new List<CleanupHistoryEntry>();
        }
        catch (Exception ex)
        {
            _blocked = true;
            _logger.Error("Could not read cleanup history; it is left untouched and not shown.", ex);
            return new List<CleanupHistoryEntry>();
        }
    }
}
