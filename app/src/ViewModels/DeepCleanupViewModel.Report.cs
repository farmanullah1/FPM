using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>Measured post-cleanup report with export and quarantine undo routes.</summary>
public sealed partial class DeepCleanupViewModel
{
    private CleanupReport? _lastReport;
    private bool _hasReport;
    private bool _isReportVisible;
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
            if (SetProperty(ref _hasReport, value))
            {
                ExportReportMarkdownCommand.NotifyCanExecuteChanged();
                ExportReportCsvCommand.NotifyCanExecuteChanged();
            }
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

    private void BuildReport(CleanupReport report, string restoreNote)
    {
        _lastReport = report;
        ReportRows.Clear();

        foreach (CleanupItemResult item in report.Items)
        {
            ReportRows.Add(new CleanupReportRowViewModel(item));
        }

        long released = report.BytesDeleted + report.BytesQuarantined;
        int skipped = report.Items.Count(item => item.Outcome is CleanupItemOutcome.SkippedProtected
            or CleanupItemOutcome.SkippedLocked
            or CleanupItemOutcome.SkippedElevation
            or CleanupItemOutcome.SkippedRunning
            or CleanupItemOutcome.ChangedSinceScan
            or CleanupItemOutcome.Failed);

        ReportFreedText = ByteFormatter.Format(released);
        ReportSkippedText = $"{skipped} skipped";
        ReportDriveText = report.DriveChanges.Count == 0
            ? "Drive free space was not re-measured."
            : string.Join(Environment.NewLine, report.DriveChanges);
        ReportText = string.IsNullOrWhiteSpace(restoreNote)
            ? report.Summary
            : $"{restoreNote}{Environment.NewLine}{report.Summary}";

        HasReport = true;
        IsReviewVisible = false;
        IsReportVisible = true;
    }

    private void CloseReport()
    {
        IsReportVisible = false;
    }

    private void UndoReport()
    {
        if (_storageCenter is null)
        {
            RunStatus = "Quarantine entries are available in the Storage or Settings Undo view.";
            return;
        }

        IsReportVisible = false;
        ShowSection(CleanupWindowSection.Advanced);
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
