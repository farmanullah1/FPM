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

/// <summary>§7.3 compact row: stable number, title, size, path, detail and the safety note.</summary>
public sealed class CleanupRowViewModel : ObservableObject
{
    private readonly CleanupCandidate _candidate;
    private readonly Action _changed;
    private bool _isWhyVisible;

    public CleanupRowViewModel(CleanupCandidate candidate, Action changed)
    {
        _candidate = candidate;
        _changed = changed;
        ToggleWhyCommand = new RelayCommand(() => IsWhyVisible = !IsWhyVisible);
    }

    public CleanupCandidate Candidate => _candidate;

    public RelayCommand ToggleWhyCommand { get; }

    public int Number => _candidate.Number;

    public string NumberText => $"#{_candidate.Number}";

    public string Title => _candidate.Title;

    public string SizeText => _candidate.SizeText;

    public string PathText => _candidate.PathText;

    public string DetailText => _candidate.DetailText;

    public string SafetyText => _candidate.SafetyText;

    public string RebuildText => _candidate.RebuildText;

    public string TierText => _candidate.TierText;

    public CleanupTier Tier => _candidate.Tier;

    public bool IsCaution => _candidate.Tier == CleanupTier.Caution;

    public bool IsOptIn => _candidate.Tier == CleanupTier.OptIn;

    public string AutomationName => $"{NumberText} {Title}";

    /// <summary>The first measured root, or empty for the Recycle Bin row.</summary>
    public string OpenTarget => _candidate.Roots.FirstOrDefault() ?? string.Empty;

    public bool CanOpenFolder => OpenTarget.Length > 0;

    public bool IsSelected
    {
        get => _candidate.IsSelected;
        set
        {
            if (_candidate.IsSelected == value)
            {
                return;
            }

            _candidate.IsSelected = value;
            OnPropertyChanged();
            _changed();
        }
    }

    public bool IsWhyVisible
    {
        get => _isWhyVisible;
        set
        {
            if (SetProperty(ref _isWhyVisible, value))
            {
                OnPropertyChanged(nameof(WhyText));
            }
        }
    }

    public string WhyText => _isWhyVisible ? "Hide why it is safe" : "Why is it safe?";

    /// <summary>Called when a mode or a group checkbox changed the candidate behind this row.</summary>
    public void RefreshSelection() => OnPropertyChanged(nameof(IsSelected));
}

/// <summary>One category header with its own tri-state checkbox and rows.</summary>
public sealed class CleanupGroupViewModel : ObservableObject
{
    private readonly Action _changed;
    private bool _isExpanded = true;

    public CleanupGroupViewModel(CleanupGroup group, Action changed)
    {
        Group = group;
        _changed = changed;
        Rows = group.Rows.Select(candidate => new CleanupRowViewModel(candidate, OnRowChanged)).ToList();
        ToggleExpandedCommand = new RelayCommand(() => IsExpanded = !IsExpanded);
    }

    public CleanupGroup Group { get; }

    public IReadOnlyList<CleanupRowViewModel> Rows { get; }

    public RelayCommand ToggleExpandedCommand { get; }

    public string Title => Group.Title;

    public string IconKey => Group.IconKey;

    public string SizeText => Group.SizeText;

    public string CountText => Group.CountText;

    public string TierText => Group.TierText;

    public bool IsCaution => Group.Tier == CleanupTier.Caution;

    public bool IsOptIn => Group.Tier == CleanupTier.OptIn;

    public string SelectAllName => $"Select every row in {Title}";

    /// <summary>Reads the real state of a partially ticked group next to its checkbox.</summary>
    public string SelectedText => $"{Rows.Count(row => row.IsSelected)} of {Rows.Count} ticked";

    public bool IsExpanded
    {
        get => _isExpanded;
        set
        {
            if (SetProperty(ref _isExpanded, value))
            {
                OnPropertyChanged(nameof(ExpandText));
            }
        }
    }

    public string ExpandText => _isExpanded ? "Hide" : "Show";

    /// <summary>True, false or null (some rows ticked); setting a bool ticks or clears every row.</summary>
    public bool? IsSelected
    {
        get
        {
            int selected = Rows.Count(row => row.IsSelected);

            if (selected == 0)
            {
                return false;
            }

            return selected == Rows.Count ? true : null;
        }
        set
        {
            if (value is not bool target)
            {
                return;
            }

            foreach (CleanupRowViewModel row in Rows)
            {
                row.IsSelected = target;
            }

            OnPropertyChanged();
        }
    }

    public void Refresh()
    {
        OnPropertyChanged(nameof(IsSelected));
        OnPropertyChanged(nameof(SelectedText));

        foreach (CleanupRowViewModel row in Rows)
        {
            row.RefreshSelection();
        }
    }

    private void OnRowChanged()
    {
        OnPropertyChanged(nameof(IsSelected));
        OnPropertyChanged(nameof(SelectedText));
        _changed();
    }
}

/// <summary>One button in the mode chooser.</summary>
public sealed class DeepCleanupModeViewModel : ObservableObject
{
    private bool _isActive;

    public DeepCleanupModeViewModel(CleanupMode mode)
    {
        Mode = mode;
    }

    public CleanupMode Mode { get; }

    public string Id => Mode.Id;

    public string Label => Mode.Label;

    public string Hint => Mode.Hint;

    public bool IsActive
    {
        get => _isActive;
        set => SetProperty(ref _isActive, value);
    }
}

/// <summary>One label in the Scan → Review → Confirm → Clean → Report header.</summary>
public sealed class DeepCleanupStepViewModel : ObservableObject
{
    private bool _isCurrent;
    private bool _isDone;

    public DeepCleanupStepViewModel(string label) => Label = label;

    public string Label { get; }

    public bool IsCurrent
    {
        get => _isCurrent;
        set => SetProperty(ref _isCurrent, value);
    }

    public bool IsDone
    {
        get => _isDone;
        set => SetProperty(ref _isDone, value);
    }
}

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
        IAppLogger logger)
    {
        _scanner = scanner;
        _parser = parser;
        _executor = executor;
        _history = history;
        _storage = storage;
        _launcher = launcher;
        _logger = logger;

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
        RunAdvancedCommand = new RelayCommand(RunAdvanced, () => HasGroups && !IsScanning && !IsApplying);
        ConfirmCommand = new AsyncRelayCommand(ConfirmAsync, () => CanConfirm);
        BackCommand = new RelayCommand(Back, () => IsReviewVisible && !IsApplying);
        OpenFolderCommand = new RelayCommand<string>(OpenFolder, path => !string.IsNullOrWhiteSpace(path));
        CopyPathCommand = new RelayCommand<string>(CopyPath, path => !string.IsNullOrWhiteSpace(path));

        SetStep(0);
    }

    public ObservableCollection<CleanupGroupViewModel> Groups { get; } = new();

    public ObservableCollection<DeepCleanupModeViewModel> Modes { get; } = new();

    public ObservableCollection<DeepCleanupStepViewModel> Steps { get; } = new();

    public AsyncRelayCommand ScanCommand { get; }

    public RelayCommand CancelScanCommand { get; }

    public RelayCommand<string> ApplyModeCommand { get; }

    public RelayCommand ReviewCommand { get; }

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

    public override Task LoadAsync() => StartAsync();

    /// <summary>A fresh window scans once; the drive chip is read at the same time.</summary>
    public async Task StartAsync()
    {
        if (IsScanning)
        {
            return;
        }

        await RefreshDriveAsync();
        await ScanAsync();
    }

    /// <summary>Stops the window's scan when it closes; a closed window never keeps working.</summary>
    public void CancelIfScanning() => CancelScan();

    private async Task RefreshDriveAsync()
    {
        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync();
            string root = Path.GetPathRoot(Environment.GetFolderPath(Environment.SpecialFolder.Windows)) ?? "C:\\";
            DriveSpace? system = drives.FirstOrDefault(drive =>
                    string.Equals(drive.Name, root, StringComparison.OrdinalIgnoreCase))
                ?? drives.FirstOrDefault();

            DriveChipText = system is null
                ? "No fixed drive reported"
                : $"Local Disk ({system.Name.TrimEnd('\\')}) · {ByteFormatter.Format(system.UsedBytes)} used of {ByteFormatter.Format(system.TotalBytes)}";
        }
        catch (Exception ex)
        {
            DriveChipText = "Drive information unavailable";
            _logger.Error("Deep cleanup drive read failed.", ex);
        }
    }

    private async Task ScanAsync()
    {
        _scanCancellation?.Dispose();
        _scanCancellation = new CancellationTokenSource();

        IsScanning = true;
        IsReviewVisible = false;
        PendingPlan = null;
        RunStatus = string.Empty;
        ScanStateText = "Scanning the supported cleanup roots (read-only)…";
        SetStep(0);

        try
        {
            CleanupScanResult result = await _scanner.ScanAsync(_scanCancellation.Token);
            _scan = result;
            BuildGroups(result);

            // The scanner ticks the Safe rows; the One-Click preset describes exactly that set.
            SetActiveMode(CleanupModes.One);
            EvaluateSelection();

            ScanStateText = result.Items.Count == 0
                ? "Nothing measurable was found in the supported roots."
                : $"{result.Items.Count} row(s) measured at {result.ScannedUtc.ToLocalTime():HH:mm}. Ticked rows move to review, never straight to deletion.";
            SetStep(1);
        }
        catch (OperationCanceledException)
        {
            ScanStateText = "The scan was cancelled. Nothing was measured or removed.";
            SetStep(0);
        }
        catch (Exception ex)
        {
            ScanStateText = $"The scan failed: {ex.Message}";
            _logger.Error("Deep cleanup scan failed.", ex);
            SetStep(0);
        }
        finally
        {
            IsScanning = false;
            OnPropertyChanged(nameof(HasGroups));
            OnPropertyChanged(nameof(IsEmpty));
            OnPropertyChanged(nameof(CanReview));
            ReviewCommand.NotifyCanExecuteChanged();
            RunAdvancedCommand.NotifyCanExecuteChanged();
        }
    }

    private void BuildGroups(CleanupScanResult result)
    {
        Groups.Clear();

        foreach (CleanupGroup group in CleanupGroups.Build(result.Items))
        {
            Groups.Add(new CleanupGroupViewModel(group, OnSelectionChanged));
        }
    }

    private void CancelScan()
    {
        if (!IsScanning)
        {
            return;
        }

        _scanCancellation?.Cancel();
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
