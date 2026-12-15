// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §16.5 Undo Center: one card that shows what FPM can give back — quarantined files with their
/// restore action, the protected paths that are never touched, the Recycle Bin size and the recent
/// cleanup runs. It surfaces the existing services instead of reimplementing any of them, and it
/// never deletes anything itself.
/// </summary>
public sealed class UndoCenterViewModel : ObservableObject
{
    private const int HistoryDepth = 5;
    private const int QuarantinePreviewDepth = 20;
    private const string RecycleBinTarget = "shell:RecycleBinFolder";

    private readonly IQuarantineService _quarantine;
    private readonly IWhitelistService _whitelist;
    private readonly ICleanupHistoryService _history;
    private readonly ICleanupReportExporter _exporter;
    private readonly IRecycleBinService _recycleBin;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;

    private bool _isBusy;
    private string _statusMessage = string.Empty;
    private string _quarantineSummary = "Quarantine is empty.";
    private string _protectedSummary = "No protected paths.";
    private string _recycleBinSummary = "Recycle Bin size is unavailable.";
    private string _historySummary = "No cleanup runs recorded yet.";

    public UndoCenterViewModel(
        IQuarantineService quarantine,
        IWhitelistService whitelist,
        ICleanupHistoryService history,
        ICleanupReportExporter exporter,
        IRecycleBinService recycleBin,
        IToolLauncher launcher,
        IAppLogger logger)
    {
        _quarantine = quarantine;
        _whitelist = whitelist;
        _history = history;
        _exporter = exporter;
        _recycleBin = recycleBin;
        _launcher = launcher;
        _logger = logger;

        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        RestoreCommand = new RelayCommand<string>(Restore);
        OpenRecycleBinCommand = new RelayCommand(OpenRecycleBin);
        OpenReportsCommand = new RelayCommand(OpenReports);
    }

    public ObservableCollection<QuarantineEntry> QuarantineEntries { get; } = new();

    public ObservableCollection<string> ProtectedPaths { get; } = new();

    public ObservableCollection<CleanupHistoryEntry> RecentRuns { get; } = new();

    public AsyncRelayCommand RefreshCommand { get; }
    public RelayCommand<string> RestoreCommand { get; }
    public RelayCommand OpenRecycleBinCommand { get; }
    public RelayCommand OpenReportsCommand { get; }

    public bool IsBusy
    {
        get => _isBusy;
        private set
        {
            if (SetProperty(ref _isBusy, value))
            {
                RefreshCommand.NotifyCanExecuteChanged();
            }
        }
    }

    public string StatusMessage
    {
        get => _statusMessage;
        private set => SetProperty(ref _statusMessage, value);
    }

    public string QuarantineSummary
    {
        get => _quarantineSummary;
        private set => SetProperty(ref _quarantineSummary, value);
    }

    public string ProtectedSummary
    {
        get => _protectedSummary;
        private set => SetProperty(ref _protectedSummary, value);
    }

    public string RecycleBinSummary
    {
        get => _recycleBinSummary;
        private set => SetProperty(ref _recycleBinSummary, value);
    }

    public string HistorySummary
    {
        get => _historySummary;
        private set => SetProperty(ref _historySummary, value);
    }

    public bool HasQuarantineEntries => QuarantineEntries.Count > 0;

    public string RestoreInstructions =>
        "Restore puts a quarantined file back at its original path and refuses to overwrite a file " +
        "that already exists there. This card removes nothing: quarantined files leave only through " +
        "the retention policy in the Quarantine card above.";

    public string RecycleBinNote =>
        "Windows owns the Recycle Bin item list, so FPM shows its size and opens the bin instead of " +
        "copying a list it cannot verify.";

    public Task LoadAsync() => RefreshAsync();

    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            await Task.Yield();
            ReloadQuarantine();
            ReloadProtectedPaths();
            ReloadHistory();
            ReadRecycleBin();
            StatusMessage = "Undo Center refreshed.";
        }
        catch (Exception ex)
        {
            _logger.Error("Undo Center could not be refreshed.", ex);
            StatusMessage = $"Undo Center could not be refreshed: {ex.Message}";
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void Restore(string? entryId)
    {
        if (string.IsNullOrWhiteSpace(entryId))
        {
            return;
        }

        try
        {
            OperationResult result = _quarantine.Restore(entryId);
            StatusMessage = result.Message;
            if (result.Success)
            {
                ReloadQuarantine();
            }
        }
        catch (Exception ex)
        {
            _logger.Error($"Restore of quarantine entry {entryId} failed.", ex);
            StatusMessage = $"The file could not be restored: {ex.Message}";
        }
    }

    private void OpenRecycleBin()
    {
        try
        {
            _launcher.Start("explorer.exe", RecycleBinTarget);
        }
        catch (Exception ex)
        {
            _logger.Error("Could not open the Recycle Bin.", ex);
            StatusMessage = "The Recycle Bin could not be opened.";
        }
    }

    private void OpenReports()
    {
        try
        {
            _launcher.OpenFolder(_exporter.ReportsFolder);
        }
        catch (Exception ex)
        {
            _logger.Error("Could not open the cleanup reports folder.", ex);
            StatusMessage = "The reports folder could not be opened.";
        }
    }

    private void ReloadQuarantine()
    {
        QuarantineEntries.Clear();
        QuarantineEntry[] entries = _quarantine.GetEntries()
            .OrderByDescending(entry => entry.QuarantinedUtc)
            .ToArray();

        foreach (QuarantineEntry entry in entries.Take(QuarantinePreviewDepth))
        {
            QuarantineEntries.Add(entry);
        }

        long totalBytes = entries.Sum(entry => entry.Bytes);
        QuarantineSummary = entries.Length == 0
            ? "Quarantine is empty. Nothing from cleanup is waiting to be restored."
            : entries.Length > QuarantinePreviewDepth
                ? $"{entries.Length} file(s), {ByteFormatter.Format(totalBytes)}, restorable. Showing the {QuarantinePreviewDepth} most recent; the rest stay in quarantine."
                : $"{entries.Length} file(s), {ByteFormatter.Format(totalBytes)}, restorable.";
        OnPropertyChanged(nameof(HasQuarantineEntries));
    }

    private void ReloadProtectedPaths()
    {
        ProtectedPaths.Clear();
        foreach (string path in _whitelist.GetEntries())
        {
            ProtectedPaths.Add(path);
        }

        ProtectedSummary = ProtectedPaths.Count == 0
            ? "No protected paths. Add one in the Whitelist card above to keep a folder out of every scan."
            : $"{ProtectedPaths.Count} protected path(s); scans skip them and the safety guard refuses them.";
    }

    private void ReloadHistory()
    {
        RecentRuns.Clear();
        foreach (CleanupHistoryEntry entry in _history.GetRecent(HistoryDepth))
        {
            RecentRuns.Add(entry);
        }

        HistorySummary = RecentRuns.Count == 0
            ? "No cleanup run has been recorded yet."
            : $"{RecentRuns.Count} recent run(s); the full history stays in the append-only file.";
    }

    private void ReadRecycleBin()
    {
        try
        {
            long bytes = _recycleBin.GetSize();
            RecycleBinSummary = $"{ByteFormatter.Format(bytes)} currently in the Recycle Bin.";
        }
        catch (Exception ex)
        {
            _logger.Error("Could not read the Recycle Bin size.", ex);
            RecycleBinSummary = $"Recycle Bin size is unavailable: {ex.Message}";
        }
    }
}
