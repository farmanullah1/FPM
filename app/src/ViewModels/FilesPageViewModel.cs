// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// §M3 / ST-04–06: Shared Files page uniting Downloads, Large files, and Duplicates
/// with one sticky selection bar and one Recycle Bin review sheet.
/// </summary>
public sealed partial class FilesPageViewModel : ViewModelBase
{
    private readonly IStorageService _storage;
    private readonly IDuplicateFinderService _duplicates;
    private readonly IDuplicateRemovalService _duplicateRemoval;
    private readonly IFileRecycler _recycler;
    private readonly IWhitelistService _whitelist;
    private readonly ISettingsService _settings;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;

    private readonly List<SelectableFileItem> _allDownloads = [];
    private readonly List<SelectableFileItem> _allLargeFiles = [];
    private string? _downloadsFolderOverride;

    [ObservableProperty] private FilesTab _selectedTab = FilesTab.Downloads;
    [ObservableProperty] private bool _isBusy;
    [ObservableProperty] private string _statusMessage = "Choose a tab to scan Downloads, Large files, or Duplicates.";
    [ObservableProperty] private string _scanPath = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
    [ObservableProperty] private long _largeFileThresholdBytes = 100L * 1024 * 1024;
    [ObservableProperty] private LargeFileCategory _selectedLargeCategory = LargeFileCategory.All;
    [ObservableProperty] private LargeFileSort _selectedLargeSort = LargeFileSort.Size;
    [ObservableProperty] private DownloadsFilter _selectedDownloadsFilter = DownloadsFilter.All;
    [ObservableProperty] private DuplicateKeepRule _selectedKeepRule = DuplicateKeepRule.Oldest;
    [ObservableProperty] private string _preferredKeepFolder = string.Empty;
    [ObservableProperty] private string _downloadsSummary = "Not scanned yet.";
    [ObservableProperty] private string _largeFilesSummary = "Not scanned yet.";
    [ObservableProperty] private string _duplicatesSummary = "Not scanned yet.";
    [ObservableProperty] private int _selectedCount;
    [ObservableProperty] private long _selectedBytes;
    [ObservableProperty] private string _selectionSummary = "Nothing selected";
    [ObservableProperty] private bool _isReviewOpen;
    [ObservableProperty] private string _reviewHeadline = string.Empty;
    [ObservableProperty] private bool _showThumbnails;

    public FilesPageViewModel(
        IStorageService storage,
        IDuplicateFinderService duplicates,
        IDuplicateRemovalService duplicateRemoval,
        IFileRecycler recycler,
        IWhitelistService whitelist,
        ISettingsService settings,
        IToolLauncher launcher,
        IAppLogger logger)
    {
        _storage = storage;
        _duplicates = duplicates;
        _duplicateRemoval = duplicateRemoval;
        _recycler = recycler;
        _whitelist = whitelist;
        _settings = settings;
        _launcher = launcher;
        _logger = logger;

        if (_settings.Current.LargeFileThresholdBytes > 0)
        {
            _largeFileThresholdBytes = _settings.Current.LargeFileThresholdBytes;
        }

        SelectTabCommand = new RelayCommand<FilesTab>(tab => OpenTab(tab));
        ScanActiveCommand = new AsyncRelayCommand(ScanActiveTabAsync, () => !IsBusy);
        ScanLargeThresholdCommand = new AsyncRelayCommand<string>(ScanLargeThresholdAsync, _ => !IsBusy);
        SetLargeCategoryCommand = new RelayCommand<LargeFileCategory>(cat => SelectedLargeCategory = cat);
        SetDownloadsFilterCommand = new RelayCommand<DownloadsFilter>(filter => SelectedDownloadsFilter = filter);
        SetKeepRuleCommand = new RelayCommand<DuplicateKeepRule>(rule => SelectedKeepRule = rule);
        OpenFileLocationCommand = new RelayCommand<string>(OpenFileLocation);
        ClearSelectionCommand = new RelayCommand(ClearSelection, () => SelectedCount > 0);
        ReviewRecycleCommand = new RelayCommand(OpenReview, () => !IsBusy && SelectedCount > 0);
        CancelReviewCommand = new RelayCommand(() => IsReviewOpen = false);
        ConfirmRecycleCommand = new AsyncRelayCommand(ConfirmRecycleAsync, () => !IsBusy && IsReviewOpen);
    }

    public ObservableCollection<SelectableFileItem> VisibleDownloads { get; } = [];
    public ObservableCollection<SelectableFileItem> VisibleLargeFiles { get; } = [];
    public ObservableCollection<DuplicateGroupItemViewModel> DuplicateGroups { get; } = [];
    public ObservableCollection<string> ReviewPreviewLines { get; } = [];

    public IReadOnlyList<FilesChipOption<LargeFileCategory>> LargeCategoryOptions { get; } =
    [
        new("All", LargeFileCategory.All),
        new("Video", LargeFileCategory.Video),
        new("Archive", LargeFileCategory.Archive),
        new("Installer", LargeFileCategory.Installer),
        new("Disk image", LargeFileCategory.DiskImage),
        new("Other", LargeFileCategory.Other)
    ];

    public IReadOnlyList<FilesChipOption<DownloadsFilter>> DownloadsFilterOptions { get; } =
    [
        new("All", DownloadsFilter.All),
        new("> 30 days", DownloadsFilter.OlderThan30Days),
        new("> 90 days", DownloadsFilter.OlderThan90Days),
        new("> 180 days", DownloadsFilter.OlderThan180Days),
        new("Installers (.exe/.msi)", DownloadsFilter.Installers),
        new("Extracted archives", DownloadsFilter.ExtractedArchives)
    ];

    public IReadOnlyList<FilesChipOption<LargeFileSort>> LargeSortOptions { get; } =
    [
        new("Largest first", LargeFileSort.Size),
        new("Name", LargeFileSort.Name),
        new("Newest first", LargeFileSort.Modified),
        new("Location", LargeFileSort.Location)
    ];

    public IReadOnlyList<FilesChipOption<DuplicateKeepRule>> KeepRuleOptions { get; } =
    [
        new("Keep oldest", DuplicateKeepRule.Oldest),
        new("Keep newest", DuplicateKeepRule.Newest),
        new("Keep in folder", DuplicateKeepRule.InFolder)
    ];

    public IRelayCommand<FilesTab> SelectTabCommand { get; }
    public IAsyncRelayCommand ScanActiveCommand { get; }
    public IAsyncRelayCommand<string> ScanLargeThresholdCommand { get; }
    public IRelayCommand<LargeFileCategory> SetLargeCategoryCommand { get; }
    public IRelayCommand<DownloadsFilter> SetDownloadsFilterCommand { get; }
    public IRelayCommand<DuplicateKeepRule> SetKeepRuleCommand { get; }
    public IRelayCommand<string> OpenFileLocationCommand { get; }
    public IRelayCommand ClearSelectionCommand { get; }
    public IRelayCommand ReviewRecycleCommand { get; }
    public IRelayCommand CancelReviewCommand { get; }
    public IAsyncRelayCommand ConfirmRecycleCommand { get; }

    public bool IsDownloadsTab => SelectedTab == FilesTab.Downloads;
    public bool IsLargeFilesTab => SelectedTab == FilesTab.LargeFiles;
    public bool IsDuplicatesTab => SelectedTab == FilesTab.Duplicates;
    public bool HasSelection => SelectedCount > 0;
    public string LargeThresholdText => $"> {ByteFormatter.Format(LargeFileThresholdBytes)}";
    public string RecycleButtonText => SelectedCount > 0
        ? $"Move to Recycle Bin ({SelectedCount} · {ByteFormatter.Format(SelectedBytes)})"
        : "Move to Recycle Bin";

    public void SetDownloadsFolderForTest(string folder) => _downloadsFolderOverride = folder;

    public void OpenTab(FilesTab tab)
    {
        SelectedTab = tab;
        IsReviewOpen = false;
        UpdateSelectionSummary();
    }

    partial void OnSelectedTabChanged(FilesTab value)
    {
        OnPropertyChanged(nameof(IsDownloadsTab));
        OnPropertyChanged(nameof(IsLargeFilesTab));
        OnPropertyChanged(nameof(IsDuplicatesTab));
        IsReviewOpen = false;
        UpdateSelectionSummary();
    }

    partial void OnIsBusyChanged(bool value)
    {
        ScanActiveCommand.NotifyCanExecuteChanged();
        ScanLargeThresholdCommand.NotifyCanExecuteChanged();
        ReviewRecycleCommand.NotifyCanExecuteChanged();
        ConfirmRecycleCommand.NotifyCanExecuteChanged();
    }

    partial void OnSelectedLargeCategoryChanged(LargeFileCategory value) => ApplyLargeFilesFilter();

    partial void OnSelectedLargeSortChanged(LargeFileSort value) => ApplyLargeFilesFilter();

    partial void OnSelectedDownloadsFilterChanged(DownloadsFilter value) => ApplyDownloadsFilter();

    partial void OnSelectedKeepRuleChanged(DuplicateKeepRule value) => ReapplyKeepRule();

    partial void OnPreferredKeepFolderChanged(string value)
    {
        if (SelectedKeepRule == DuplicateKeepRule.InFolder)
        {
            ReapplyKeepRule();
        }
    }

    private void OpenFileLocation(string? path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return;
        }

        string? dir = File.Exists(path) ? Path.GetDirectoryName(path) : path;
        if (!string.IsNullOrWhiteSpace(dir))
        {
            _launcher.OpenFolder(dir);
        }
    }

    private void ClearSelection()
    {
        foreach (SelectableFileItem item in _allDownloads) item.IsSelected = false;
        foreach (SelectableFileItem item in _allLargeFiles) item.IsSelected = false;
        foreach (DuplicateGroupItemViewModel group in DuplicateGroups) group.IsSelected = false;
        IsReviewOpen = false;
        UpdateSelectionSummary();
    }

    private void UpdateSelectionSummary()
    {
        int count = 0;
        long bytes = 0;

        if (SelectedTab == FilesTab.Downloads)
        {
            foreach (SelectableFileItem item in VisibleDownloads.Where(i => i.IsSelected))
            {
                count++;
                bytes += item.SizeBytes;
            }
        }
        else if (SelectedTab == FilesTab.LargeFiles)
        {
            foreach (SelectableFileItem item in VisibleLargeFiles.Where(i => i.IsSelected))
            {
                count++;
                bytes += item.SizeBytes;
            }
        }
        else
        {
            foreach (DuplicateGroupItemViewModel group in DuplicateGroups.Where(g => g.IsSelected))
            {
                count += group.ExtraCount;
                bytes += group.WasteBytes;
            }
        }

        SelectedCount = count;
        SelectedBytes = bytes;
        SelectionSummary = FilesClassifier.FormatSelectionSummary(count, bytes);
        OnPropertyChanged(nameof(HasSelection));
        OnPropertyChanged(nameof(RecycleButtonText));
        ClearSelectionCommand.NotifyCanExecuteChanged();
        ReviewRecycleCommand.NotifyCanExecuteChanged();
    }
}
