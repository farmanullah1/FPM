// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using System.Windows;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// §7.3 Deep cleanup window, first part: the drive chip, the mode chooser, one read-only scan grouped
/// by category, live selection and the two approval paths (buttons or command). Nothing here deletes;
/// the review sheet and its single Confirm live in <c>DeepCleanupViewModel.Review.cs</c>.
/// </summary>
public sealed partial class DeepCleanupViewModel : ViewModelBase
{
    private static readonly string[] StepLabels = { "Scan", "Review", "Confirm", "Clean", "Report" };

    private readonly ICleanupScanner _scanner;
    private readonly ICleanupCommandParser _parser;
    private readonly ICleanupExecutor _executor;
    private readonly ICleanupHistoryService _history;
    private readonly IStorageService _storage;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;
    private readonly ICleanupReportExporter? _exporter;
    private readonly IQuarantineService? _quarantine;
    private readonly StorageViewModel? _storageCenter;
    private readonly IRestorePointService? _restorePoints;
    private readonly ISettingsService? _settings;
    private readonly ITrayNotificationService? _notifications;

    private CleanupScanResult? _scan;
    private CancellationTokenSource? _scanCancellation;
    private bool _isScanning;
    private string _scanStateText = "Scanning measures the supported cleanup roots; nothing is deleted.";
    private string _driveChipText = "Reading the system drive…";
    private string _selectionText = "Nothing selected";
    private int _selectedCount;
    private long _selectedBytes;
    private bool _hasResult;
    private string _resultText = string.Empty;
    private string _advancedCommand = string.Empty;
    private string _advancedHint =
        "Type \"proceed\", \"only 1, 3\" or \"keep 2\". Nothing is deleted before you confirm.";

    public DeepCleanupViewModel(
        ICleanupScanner scanner,
        ICleanupCommandParser parser,
        ICleanupExecutor executor,
        ICleanupHistoryService history,
        IStorageService storage,
        IToolLauncher launcher,
        IAppLogger logger,
        StorageViewModel? storageCenter = null,
        IRestorePointService? restorePoints = null,
        ISettingsService? settings = null,
        ICleanupReportExporter? exporter = null,
        IQuarantineService? quarantine = null,
        ITrayNotificationService? notifications = null)
    {
        _scanner = scanner;
        _parser = parser;
        _executor = executor;
        _history = history;
        _storage = storage;
        _launcher = launcher;
        _logger = logger;
        _exporter = exporter;
        _quarantine = quarantine;
        _storageCenter = storageCenter;
        _restorePoints = restorePoints;
        _settings = settings;
        _notifications = notifications;
        InitializeSheetSettings();

        foreach (CleanupMode mode in CleanupModes.Selectable)
        {
            Modes.Add(new DeepCleanupModeViewModel(mode));
        }

        foreach (string label in StepLabels)
        {
            Steps.Add(new DeepCleanupStepViewModel(label));
        }

        ScanCommand = new AsyncRelayCommand(StartAsync, () => !IsScanning && !IsApplying);
        CancelScanCommand = new RelayCommand(CancelScan, () => IsScanning);
        ApplyModeCommand = new RelayCommand<string>(ApplyMode, _ => HasGroups && !IsScanning && !IsApplying);
        ReviewCommand = new RelayCommand(ReviewSelected, () => CanReview);
        ShowAdvancedCommand = new RelayCommand(() => ShowSection(CleanupWindowSection.Advanced));
        ShowCleanupCommand = new RelayCommand(() => ShowSection(CleanupWindowSection.Cleanup));
        RunAdvancedCommand = new RelayCommand(RunAdvanced, () => HasGroups && !IsScanning && !IsApplying);
        ConfirmCommand = new AsyncRelayCommand(ConfirmAsync, () => CanConfirm);
        BackCommand = new RelayCommand(Back, () => IsReviewVisible && !IsApplying);
        OpenFolderCommand = new RelayCommand<string>(OpenFolder, path => !string.IsNullOrWhiteSpace(path));
        CopyPathCommand = new RelayCommand<string>(CopyPath, path => !string.IsNullOrWhiteSpace(path));
        ExportReportMarkdownCommand = new RelayCommand(ExportReportMarkdown, () => HasReport && _exporter is not null);
        ExportReportCsvCommand = new RelayCommand(ExportReportCsv, () => HasReport && _exporter is not null);
        OpenReportFolderCommand = new RelayCommand(OpenReportFolder, () => _exporter is not null);
        UndoReportCommand = new RelayCommand(UndoReport, () => CanUndoReport);
        CloseReportCommand = new RelayCommand(CloseReport);

        SetStep(0);
    }

    public ObservableCollection<CleanupGroupViewModel> Groups { get; } = new();

    public ObservableCollection<DeepCleanupModeViewModel> Modes { get; } = new();

    public ObservableCollection<DeepCleanupStepViewModel> Steps { get; } = new();

    public AsyncRelayCommand ScanCommand { get; }

    public RelayCommand CancelScanCommand { get; }

    public RelayCommand<string> ApplyModeCommand { get; }

    public RelayCommand ReviewCommand { get; }

    public RelayCommand ShowAdvancedCommand { get; }

    public RelayCommand ShowCleanupCommand { get; }

    public RelayCommand RunAdvancedCommand { get; }

    public AsyncRelayCommand ConfirmCommand { get; }

    public RelayCommand BackCommand { get; }

    public RelayCommand<string> OpenFolderCommand { get; }

    public RelayCommand<string> CopyPathCommand { get; }

    /// <summary>The scan has produced rows, so the chooser and the bar can act.</summary>
    public bool HasGroups => Groups.Count > 0;

    public bool IsEmpty => !IsScanning && !HasGroups;

    public bool IsScanning
    {
        get => _isScanning;
        private set
        {
            if (!SetProperty(ref _isScanning, value))
            {
                return;
            }

            OnPropertyChanged(nameof(IsNotScanning));
            OnPropertyChanged(nameof(IsEmpty));
            OnPropertyChanged(nameof(CanReview));
            ScanCommand.NotifyCanExecuteChanged();
            CancelScanCommand.NotifyCanExecuteChanged();
            ApplyModeCommand.NotifyCanExecuteChanged();
            RunAdvancedCommand.NotifyCanExecuteChanged();
        }
    }

    public bool IsNotScanning => !IsScanning;

    public string ScanStateText
    {
        get => _scanStateText;
        private set => SetProperty(ref _scanStateText, value);
    }

    public string DriveChipText
    {
        get => _driveChipText;
        private set => SetProperty(ref _driveChipText, value);
    }

    public string SelectionText
    {
        get => _selectionText;
        private set => SetProperty(ref _selectionText, value);
    }

    public int SelectedCount => _selectedCount;

    public long SelectedBytes => _selectedBytes;

    public bool HasSelection => _selectedCount > 0;

    public bool CanReview => HasSelection && !IsScanning && !IsApplying;

    /// <summary>§7.3: gold primary, "Delete selected ({n} · {size})", disabled at zero.</summary>
    public string DeleteButtonText => _selectedCount == 0
        ? "Delete selected"
        : $"Delete selected ({_selectedCount} · {ByteFormatter.Format(_selectedBytes)})";

    public string AdvancedCommand
    {
        get => _advancedCommand;
        set => SetProperty(ref _advancedCommand, value);
    }

    public string AdvancedHint
    {
        get => _advancedHint;
        private set => SetProperty(ref _advancedHint, value);
    }

    /// <summary>The last verified run's summary, kept above the bar until the window closes.</summary>
    public bool HasResult
    {
        get => _hasResult;
        private set => SetProperty(ref _hasResult, value);
    }

    public string ResultText
    {
        get => _resultText;
        private set => SetProperty(ref _resultText, value);
    }

    private void ApplyMode(string? id)
    {
        CleanupMode? mode = CleanupModes.Find(id);

        if (mode is null || !mode.IsSelectable)
        {
            return;
        }

        int ticked = CleanupModes.Apply(mode, Groups.SelectMany(group => group.Rows).Select(row => row.Candidate));
        SetActiveMode(mode);
        IsFromHealthCheck = false;

        foreach (CleanupGroupViewModel group in Groups)
        {
            group.Refresh();
        }

        EvaluateSelection();
        ScanStateText = ticked == 0
            ? $"\"{mode.Label}\" matched no measured row. Nothing is ticked."
            : $"\"{mode.Label}\" ticked {ticked} row(s). Review them; nothing is deleted until you confirm.";
    }

    private void SetActiveMode(CleanupMode mode)
    {
        foreach (DeepCleanupModeViewModel item in Modes)
        {
            item.IsActive = string.Equals(item.Id, mode.Id, StringComparison.OrdinalIgnoreCase);
        }
    }

    private void OnSelectionChanged()
    {
        EvaluateSelection();

        if (IsReviewVisible)
        {
            // The review described the old selection; a changed tick cannot reuse it.
            CloseReview("Selection changed. Review the new selection to build a fresh plan.");
        }
    }

    private void EvaluateSelection()
    {
        CleanupSelection selection = _scan is null
            ? default
            : CleanupGroups.Summarize(Groups.SelectMany(group => group.Rows).Select(row => row.Candidate));

        _selectedCount = selection.Count;
        _selectedBytes = selection.Bytes;
        SelectionText = selection.SummaryText;

        OnPropertyChanged(nameof(SelectedCount));
        OnPropertyChanged(nameof(SelectedBytes));
        OnPropertyChanged(nameof(HasSelection));
        OnPropertyChanged(nameof(CanReview));
        OnPropertyChanged(nameof(DeleteButtonText));
        ReviewCommand.NotifyCanExecuteChanged();
    }

    protected override void OnBusyChanged()
    {
        ConfirmCommand.NotifyCanExecuteChanged();
        BackCommand.NotifyCanExecuteChanged();
    }

    private void OpenFolder(string? path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return;
        }

        try
        {
            if (!Directory.Exists(path))
            {
                AdvancedHint = "That folder no longer exists; scan again to refresh the row.";
                return;
            }

            _launcher.OpenFolder(path);
        }
        catch (Exception ex)
        {
            AdvancedHint = $"Could not open that folder: {ex.Message}";
            _logger.Error("Deep cleanup open folder failed.", ex);
        }
    }

    private void CopyPath(string? path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return;
        }

        try
        {
            Clipboard.SetText(path);
            AdvancedHint = "Path copied to the clipboard.";
        }
        catch (Exception ex)
        {
            AdvancedHint = $"Could not copy the path: {ex.Message}";
        }
    }

    internal void SetStep(int index)
    {
        for (int position = 0; position < Steps.Count; position++)
        {
            Steps[position].IsDone = position < index;
            Steps[position].IsCurrent = position == index;
        }
    }
}
