// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>Measured post-cleanup report with export and a real quarantine restore route.</summary>
public sealed partial class DeepCleanupViewModel
{
    private CleanupReport? _lastReport;
    private bool _hasReport;
    private bool _isReportVisible;
    private bool _undoCompleted;
    private string _reportText = string.Empty;
    private string _reportFreedText = "0 B";
    private string _reportSkippedText = "0 skipped";
    private string _reportDriveText = "Drive free space was not re-measured.";

    public ObservableCollection<CleanupReportRowViewModel> ReportRows { get; } = new();

    public RelayCommand ExportReportMarkdownCommand { get; }

    public RelayCommand ExportReportCsvCommand { get; }

    public RelayCommand OpenReportFolderCommand { get; }

    public RelayCommand UndoReportCommand { get; }

    public RelayCommand CloseReportCommand { get; }

    public bool HasReport
    {
        get => _hasReport;
        private set
        {
            if (!SetProperty(ref _hasReport, value))
            {
                return;
            }

            ExportReportMarkdownCommand.NotifyCanExecuteChanged();
            ExportReportCsvCommand.NotifyCanExecuteChanged();
            UndoReportCommand.NotifyCanExecuteChanged();
            OnPropertyChanged(nameof(CanUndoReport));
            OnPropertyChanged(nameof(UndoReportText));
        }
    }

    public bool IsReportVisible
    {
        get => _isReportVisible;
        private set => SetProperty(ref _isReportVisible, value);
    }

    public string ReportText
    {
        get => _reportText;
        private set => SetProperty(ref _reportText, value);
    }

    /// <summary>The measured growth of the run's drives, not the sum of removed file lengths.</summary>
    public string ReportFreedText
    {
        get => _reportFreedText;
        private set => SetProperty(ref _reportFreedText, value);
    }

    public string ReportSkippedText
    {
        get => _reportSkippedText;
        private set => SetProperty(ref _reportSkippedText, value);
    }

    public string ReportDriveText
    {
        get => _reportDriveText;
        private set => SetProperty(ref _reportDriveText, value);
    }

    public bool CanUndoReport => HasReport
        && !_undoCompleted
        && _lastReport?.QuarantineEntries.Count > 0
        && _quarantine is not null;

    public string UndoReportText => _lastReport is null || _lastReport.QuarantineEntries.Count == 0
        ? "Nothing to undo"
        : _undoCompleted
            ? "Quarantine restored"
            : $"Undo quarantine ({_lastReport.QuarantineEntries.Count})";

    private void BuildReport(CleanupReport report, string restoreNote)
    {
        _lastReport = report;
        _undoCompleted = false;
        ReportRows.Clear();

        foreach (CleanupItemResult item in report.Items)
        {
            ReportRows.Add(new CleanupReportRowViewModel(item));
        }

        int skipped = report.Items.Count(item => item.Outcome is CleanupItemOutcome.SkippedProtected
            or CleanupItemOutcome.SkippedLocked
            or CleanupItemOutcome.SkippedElevation
            or CleanupItemOutcome.SkippedRunning
            or CleanupItemOutcome.ChangedSinceScan
            or CleanupItemOutcome.Failed);

        // The executor measured each drive twice. Use that growth; the deleted-file total and the
        // original scan estimate are different numbers and are never substituted for it.
        ReportFreedText = report.HasMeasuredFreeSpace
            ? ByteFormatter.Format(report.MeasuredFreedBytes)
            : $"{ByteFormatter.Format(report.BytesDeleted)} (file total; drive not re-measured)";
        ReportSkippedText = $"{skipped} skipped";
        ReportDriveText = report.DriveMeasurements.Count > 0
            ? string.Join(Environment.NewLine, report.DriveMeasurements.Select(measurement => measurement.Text))
            : report.DriveChanges.Count == 0
                ? "Drive free space was not re-measured."
                : string.Join(Environment.NewLine, report.DriveChanges);
        ReportText = string.IsNullOrWhiteSpace(restoreNote)
            ? report.Summary
            : $"{restoreNote}{Environment.NewLine}{report.Summary}";

        HasReport = true;
        RunStatus = string.Empty;
        OnPropertyChanged(nameof(CanUndoReport));
        OnPropertyChanged(nameof(UndoReportText));
        UndoReportCommand.NotifyCanExecuteChanged();
        IsReviewVisible = false;
        IsReportVisible = true;
        _notifications?.Notify(
            NotificationKind.Cleanup,
            "Deep cleanup finished",
            $"{ReportFreedText} reclaimed · {ReportSkippedText}. Open the report for details.");
    }

    private void CloseReport()
    {
        IsReportVisible = false;
    }

    /// <summary>
    /// Restores every file this run moved to quarantine through the existing quarantine service.
    /// A refused restore (for example an occupied original path) is reported per file and leaves
    /// the remaining entries available for another try.
    /// </summary>
    private void UndoReport()
    {
        if (_lastReport is null || _quarantine is null)
        {
            RunStatus = "Quarantine restore is not available in this window.";
            return;
        }

        IReadOnlyList<QuarantineEntry> entries = _lastReport.QuarantineEntries;

        if (entries.Count == 0)
        {
            RunStatus = "This cleanup did not move any files to quarantine.";
            return;
        }

        int restored = 0;
        var failures = new List<string>();

        foreach (QuarantineEntry entry in entries)
        {
            OperationResult result;

            try
            {
                result = _quarantine.Restore(entry.Id);
            }
            catch (Exception ex)
            {
                result = OperationResult.Fail(ex.Message);
            }

            if (result.Success)
            {
                restored++;
            }
            else
            {
                failures.Add($"{entry.Name}: {result.Message}");
            }
        }

        _undoCompleted = restored == entries.Count;

        RunStatus = _undoCompleted
            ? $"Restored {restored:N0} quarantined file(s) to their original locations."
            : $"Restored {restored:N0} of {entries.Count:N0} quarantined file(s). " +
              $"{failures.Count:N0} could not be restored: {string.Join("; ", failures)}";

        _logger.Info($"Deep cleanup quarantine undo: {RunStatus}");
        OnPropertyChanged(nameof(CanUndoReport));
        OnPropertyChanged(nameof(UndoReportText));
        UndoReportCommand.NotifyCanExecuteChanged();
    }

    private void ExportReportMarkdown()
    {
        if (_lastReport is null || _exporter is null)
        {
            return;
        }

        try
        {
            string path = _exporter.ExportMarkdown(_lastReport);
            RunStatus = "Markdown report exported: " + path;
            _launcher.OpenFolder(System.IO.Path.GetDirectoryName(path) ?? _exporter.ReportsFolder);
        }
        catch (Exception ex)
        {
            RunStatus = "Could not export the Markdown report: " + ex.Message;
            _logger.Error("Deep cleanup Markdown export failed.", ex);
        }
    }

    private void ExportReportCsv()
    {
        if (_lastReport is null || _exporter is null)
        {
            return;
        }

        try
        {
            string path = _exporter.ExportCsv(_lastReport);
            RunStatus = "CSV report exported: " + path;
            _launcher.OpenFolder(System.IO.Path.GetDirectoryName(path) ?? _exporter.ReportsFolder);
        }
        catch (Exception ex)
        {
            RunStatus = "Could not export the CSV report: " + ex.Message;
            _logger.Error("Deep cleanup CSV export failed.", ex);
        }
    }

    private void OpenReportFolder()
    {
        if (_exporter is null)
        {
            return;
        }

        try
        {
            System.IO.Directory.CreateDirectory(_exporter.ReportsFolder);
            _launcher.OpenFolder(_exporter.ReportsFolder);
        }
        catch (Exception ex)
        {
            RunStatus = "Could not open the report folder: " + ex.Message;
            _logger.Error("Could not open the cleanup report folder.", ex);
        }
    }
}
