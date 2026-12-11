// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Android;
using PCManager.Core.Debloat;
using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;
using PCManager.Services.Android;

namespace PCManager.Services.Restore;

/// <summary>
/// Builds the Restore timeline from the journals that already own each change. It never invents an
/// undo: a row is available only when the owning service can actually reverse it here, otherwise
/// the row explains which page owns the action.
/// </summary>
public sealed class UndoTimelineService : IUndoTimelineService
{
    private readonly ICleanupHistoryService _history;
    private readonly IQuarantineService _quarantine;
    private readonly IAppLogger _logger;
    private readonly ISettingsService? _settings;
    private readonly IStartupManager? _startup;
    private readonly IHostsBlockService? _hosts;
    private readonly IAndroidBackupService? _android;
    private readonly IStartupChangeJournal? _startupJournal;

    public UndoTimelineService(
        ICleanupHistoryService history,
        IQuarantineService quarantine,
        IAppLogger logger,
        ISettingsService? settings = null,
        IStartupManager? startup = null,
        IHostsBlockService? hosts = null,
        IAndroidBackupService? android = null,
        IStartupChangeJournal? startupJournal = null)
    {
        _history = history;
        _quarantine = quarantine;
        _logger = logger;
        _settings = settings;
        _startup = startup;
        _hosts = hosts;
        _android = android;
        _startupJournal = startupJournal;
    }

    public IReadOnlyList<UndoEntry> Load()
    {
        var entries = new List<UndoEntry>();

        foreach (QuarantineEntry item in _quarantine.GetEntries().Take(15))
        {
            entries.Add(new UndoEntry(
                "quarantine:" + item.Id,
                "Cleanup",
                item.Name,
                $"{item.SizeText} · quarantined from {item.OriginalPath}",
                item.QuarantinedUtc,
                true,
                "Restore",
                string.Empty,
                true));
        }

        foreach (CleanupHistoryEntry run in _history.GetRecent(10))
        {
            entries.Add(new UndoEntry(
                "cleanup:" + run.PlanId,
                "Cleanup",
                "Cleanup run",
                run.DisplayText,
                run.CompletedUtc,
                false,
                "View report",
                "The report can be reviewed, but permanent deletions are not reversible."));
        }

        foreach (DebloatRunRecord run in new DebloatJournalStore().LoadAll(10))
        {
            entries.Add(new UndoEntry(
                "debloat:" + run.RunId,
                "Debloat",
                $"Debloat run · {run.Entries.Count} tweak(s)",
                run.Undone
                    ? "Already undone"
                    : run.Completed
                        ? "Applied; undo is available from the Debloat page."
                        : "Incomplete run; no assumed undo.",
                run.FinishedAtUtc ?? run.StartedAtUtc,
                false,
                "Open Debloat",
                run.Undone
                    ? "This run was already undone."
                    : "Undo is owned by the Debloat journal and is available on the Debloat page.",
                true));
        }

        AddStartupEntries(entries);
        AddHostsEntry(entries);
        AddAndroidEntries(entries);
        AddRestorePointEntry(entries);

        return entries
            .OrderByDescending(entry => entry.OccurredUtc)
            .Take(50)
            .ToList();
    }

    public async Task<OperationResult> UndoAsync(string entryId)
    {
        if (entryId.StartsWith("quarantine:", StringComparison.OrdinalIgnoreCase))
        {
            string id = entryId["quarantine:".Length..];
            try
            {
                OperationResult result = _quarantine.Restore(id);
                _logger.Info($"Restore timeline quarantine {id}: {result.Message}");
                return result;
            }
            catch (Exception ex)
            {
                _logger.Error($"Restore timeline quarantine {id} failed.", ex);
                return OperationResult.Fail(ex.Message);
            }
        }

        if (entryId.StartsWith("startup:", StringComparison.OrdinalIgnoreCase))
        {
            return await UndoStartupAsync(entryId["startup:".Length..]).ConfigureAwait(false);
        }

        if (string.Equals(entryId, "hosts:active", StringComparison.OrdinalIgnoreCase))
        {
            if (_hosts is null)
            {
                return OperationResult.Fail("The hosts service is unavailable.");
            }

            try
            {
                OperationResult result = await _hosts.RemoveAsync().ConfigureAwait(false);
                _logger.Info($"Restore timeline hosts block: {result.Message}");
                return result;
            }
            catch (Exception ex)
            {
                _logger.Error("Restore timeline hosts removal failed.", ex);
                return OperationResult.Fail(ex.Message);
            }
        }

        return OperationResult.Fail("This entry is restored at the page that owns its journal.");
    }

    private void AddStartupEntries(List<UndoEntry> entries)
    {
        if (_startupJournal is null)
        {
            return;
        }

        foreach (StartupChangeRecord record in _startupJournal.Load(10).Where(record => !record.Undone))
        {
            entries.Add(new UndoEntry(
                "startup:" + record.Id,
                "Startup",
                $"Startup · {record.AppName}",
                $"{(record.EnabledBefore ? "Enabled" : "Disabled")} → " +
                $"{(record.EnabledAfter ? "enabled" : "disabled")} by FPM",
                record.ChangedUtc,
                true,
                "Undo",
                string.Empty,
                true));
        }
    }

    private void AddHostsEntry(List<UndoEntry> entries)
    {
        if (_hosts is null)
        {
            return;
        }

        try
        {
            HostsBlockState state = _hosts.GetState();
            if (state.BlockedDomains <= 0)
            {
                return;
            }

            entries.Add(new UndoEntry(
                "hosts:active",
                "Hosts",
                "FPM hosts block",
                $"{state.BlockedDomains} domain(s) blocked · {state.Detail}",
                DateTime.UtcNow,
                true,
                "Remove block",
                string.Empty,
                true));
        }
        catch (Exception ex)
        {
            _logger.Error("Restore timeline hosts state failed.", ex);
        }
    }

    private void AddAndroidEntries(List<UndoEntry> entries)
    {
        if (_android is null)
        {
            return;
        }

        try
        {
            foreach (AndroidPackageSnapshot snapshot in _android.ListSnapshots().Take(5))
            {
                entries.Add(new UndoEntry(
                    "android:" + snapshot.Id,
                    "Android",
                    $"Android snapshot · {snapshot.DeviceModel}",
                    $"{snapshot.Packages.Count} package(s) · {snapshot.UserName} · " +
                    $"{snapshot.CreatedAt.LocalDateTime:yyyy-MM-dd HH:mm}",
                    snapshot.CreatedAt.UtcDateTime,
                    false,
                    "Open Android",
                    "Restoring a snapshot requires the same connected device; open Debloat → Android " +
                    "and select this snapshot there.",
                    true));
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Restore timeline Android snapshots failed.", ex);
        }
    }

    private void AddRestorePointEntry(List<UndoEntry> entries)
    {
        if (_settings?.Current.LastRestorePointUtc is not { } last)
        {
            return;
        }

        entries.Add(new UndoEntry(
            "restore-point:last",
            "Restore point",
            "FPM restore point request",
            $"Last request completed at {last.ToLocalTime():yyyy-MM-dd HH:mm}.",
            last,
            false,
            "Open System Protection",
            "Windows owns the restore-point list. Open System Protection to select or undo one.",
            true));
    }

    private Task<OperationResult> UndoStartupAsync(string recordId)
    {
        if (_startup is null || _startupJournal is null)
        {
            return Task.FromResult(OperationResult.Fail("The startup journal is unavailable."));
        }

        StartupChangeRecord? record = _startupJournal.Load(50)
            .FirstOrDefault(item => string.Equals(item.Id, recordId, StringComparison.Ordinal));
        if (record is null)
        {
            return Task.FromResult(OperationResult.Fail("That startup change is no longer in the journal."));
        }

        if (record.Undone)
        {
            return Task.FromResult(OperationResult.Fail("That startup change was already undone."));
        }

        try
        {
            StartupApp? app = _startup.GetStartupApps()
                .FirstOrDefault(item => string.Equals(item.Id, record.AppId, StringComparison.Ordinal));
            if (app is null)
            {
                return Task.FromResult(OperationResult.Fail(
                    "The startup entry no longer exists; its previous state cannot be written."));
            }

            OperationResult result = _startup.SetEnabled(app, record.EnabledBefore);
            if (result.Success)
            {
                _startupJournal.MarkUndone(record.Id);
            }

            return Task.FromResult(result);
        }
        catch (Exception ex)
        {
            _logger.Error($"Restore timeline startup {recordId} failed.", ex);
            return Task.FromResult(OperationResult.Fail(ex.Message));
        }
    }
}
