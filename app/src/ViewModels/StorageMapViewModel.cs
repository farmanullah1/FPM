// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §14 Storage map: the largest folders under one root, with drill-down, a name filter and an
/// Explorer hand-off. Read-only — it measures file metadata and never deletes, moves or opens a
/// file's contents.
/// </summary>
public sealed class StorageMapViewModel : ViewModelBase
{
    private const int TopFolderCount = 12;

    private readonly IStorageIntelligenceService _storage;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;

    private string _currentPath;
    private string _searchQuery = string.Empty;
    private string _emptyText = "Choose Scan folders to measure the largest folders under this path.";
    private string _summaryText = "No folder sizes measured yet.";
    private string? _lastError;
    private bool _hasMeasured;

    public StorageMapViewModel(
        IStorageIntelligenceService storage,
        IToolLauncher launcher,
        IAppLogger logger,
        string? startPath = null)
    {
        _storage = storage;
        _launcher = launcher;
        _logger = logger;
        _currentPath = Normalise(startPath ?? DefaultRoot());

        ScanCommand = new AsyncRelayCommand(() => ScanAsync(), () => !IsBusy);
        DrillDownCommand = new AsyncRelayCommand<StorageFolderItem>(
            DrillDownAsync,
            item => item is not null && !IsBusy);
        GoUpCommand = new AsyncRelayCommand(GoUpAsync, () => CanGoUp && !IsBusy);
        OpenInExplorerCommand = new RelayCommand<StorageFolderItem>(
            OpenInExplorer,
            item => item is not null);
    }

    public ObservableCollection<StorageFolderItem> Folders { get; } = new();

    public ObservableCollection<StorageFolderItem> VisibleFolders { get; } = new();

    public AsyncRelayCommand ScanCommand { get; }
    public AsyncRelayCommand<StorageFolderItem> DrillDownCommand { get; }
    public AsyncRelayCommand GoUpCommand { get; }
    public RelayCommand<StorageFolderItem> OpenInExplorerCommand { get; }

    public string CurrentPath
    {
        get => _currentPath;
        private set
        {
            if (!SetProperty(ref _currentPath, value))
            {
                return;
            }

            OnPropertyChanged(nameof(CanGoUp));
            OnPropertyChanged(nameof(ParentPath));
            GoUpCommand.NotifyCanExecuteChanged();
        }
    }

    /// <summary>The folder one level up, or empty at a drive root (the Up button is disabled then).</summary>
    public string ParentPath =>
        Directory.GetParent(CurrentPath)?.FullName is { } parent ? Normalise(parent) : string.Empty;

    public bool CanGoUp => Directory.GetParent(CurrentPath) is not null;

    /// <summary>Case-insensitive name filter over the measured folders (never a recursive search).</summary>
    public string SearchQuery
    {
        get => _searchQuery;
        set
        {
            if (SetProperty(ref _searchQuery, value ?? string.Empty))
            {
                ApplyFilter();
            }
        }
    }

    public string EmptyText
    {
        get => _emptyText;
        private set => SetProperty(ref _emptyText, value);
    }

    public string SummaryText
    {
        get => _summaryText;
        private set => SetProperty(ref _summaryText, value);
    }

    public bool HasFolders => VisibleFolders.Count > 0;

    protected override void OnBusyChanged()
    {
        ScanCommand.NotifyCanExecuteChanged();
        DrillDownCommand.NotifyCanExecuteChanged();
        GoUpCommand.NotifyCanExecuteChanged();
    }

    /// <summary>Measures the current root and fills the list. Never throws for a read failure.</summary>
    public async Task ScanAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        StatusMessage = $"Measuring folders under {CurrentPath}…";
        try
        {
            IReadOnlyList<StorageFolderItem> items =
                await _storage.AnalyzeStorageMapAsync(CurrentPath, TopFolderCount);

            Folders.Clear();
            foreach (StorageFolderItem item in items.OrderByDescending(i => i.Bytes))
            {
                Folders.Add(item);
            }

            _hasMeasured = true;
            _lastError = null;
            SummaryText = Folders.Count == 0
                ? $"No folders with a measurable size under {CurrentPath}."
                : $"{Folders.Count} folder(s) measured under {CurrentPath}, largest first.";
            ApplyFilter();
            StatusMessage = Folders.Count == 0
                ? "Nothing was measured; no sizes are shown."
                : "Sizes come from file metadata. Nothing was changed.";
        }
        catch (Exception ex)
        {
            _logger.Error($"Storage map measurement failed for {CurrentPath}.", ex);
            Folders.Clear();
            _lastError = $"Folder sizes could not be measured: {ex.Message}";
            SummaryText = "Measurement failed; no sizes are shown.";
            ApplyFilter();
            StatusMessage = "Storage map measurement failed.";
        }
        finally
        {
            IsBusy = false;
        }
    }

    /// <summary>Moves into one measured folder and measures it.</summary>
    public async Task DrillDownAsync(StorageFolderItem? item)
    {
        if (item is null || IsBusy)
        {
            return;
        }

        CurrentPath = Normalise(item.FullPath);
        SearchQuery = string.Empty;
        await ScanAsync();
    }

    /// <summary>Moves to the parent folder; a drive root has no parent, so the command is disabled.</summary>
    public async Task GoUpAsync()
    {
        if (IsBusy)
        {
            return;
        }

        DirectoryInfo? parent = Directory.GetParent(CurrentPath);
        if (parent is null)
        {
            return;
        }

        CurrentPath = Normalise(parent.FullName);
        SearchQuery = string.Empty;
        await ScanAsync();
    }

    private void OpenInExplorer(StorageFolderItem? item)
    {
        if (item is null)
        {
            return;
        }

        try
        {
            _launcher.OpenFolder(item.FullPath);
        }
        catch (Exception ex)
        {
            _logger.Error($"Could not open {item.FullPath} in Explorer.", ex);
            StatusMessage = "Explorer could not be opened for that folder.";
        }
    }

    private void ApplyFilter()
    {
        string query = SearchQuery.Trim();
        VisibleFolders.Clear();
        foreach (StorageFolderItem item in Folders)
        {
            if (query.Length == 0 ||
                item.Name.Contains(query, StringComparison.OrdinalIgnoreCase))
            {
                VisibleFolders.Add(item);
            }
        }

        OnPropertyChanged(nameof(HasFolders));
        EmptyText = DescribeEmptyState(query);
    }

    private string DescribeEmptyState(string query)
    {
        if (_lastError is not null)
        {
            return _lastError;
        }

        if (!_hasMeasured)
        {
            return "Choose Scan folders to measure the largest folders under this path.";
        }

        if (Folders.Count == 0)
        {
            return $"No folder with a measurable size was found under {CurrentPath}.";
        }

        return $"No folder name matches \"{query}\".";
    }

    private static string DefaultRoot()
    {
        string? root = Path.GetPathRoot(Environment.SystemDirectory);
        return string.IsNullOrEmpty(root) ? "C:\\" : root;
    }

    private static string Normalise(string path)
    {
        string full = Path.GetFullPath(path);
        string root = Path.GetPathRoot(full) ?? string.Empty;
        return full.Length > root.Length ? full.TrimEnd(Path.DirectorySeparatorChar) : full;
    }
}
