// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>V8-10b: one Disk analysis window with lazy-loaded tabs over existing storage services.</summary>
public sealed partial class DiskAnalysisViewModel : ViewModelBase
{
    private readonly IStorageIntelligenceService? _storage;
    private readonly IAppLogger _logger;
    private string _selectedTab = "map";
    private string _treemapStatus = "Choose Treemap to measure the current folders.";

    public DiskAnalysisViewModel(
        StorageMapViewModel map,
        GrowthWatchViewModel growth,
        IStorageIntelligenceService? storage,
        IAppLogger logger)
    {
        Map = map;
        Growth = growth;
        _storage = storage;
        _logger = logger;
        SelectTabCommand = new RelayCommand<string>(SelectTab);
        RefreshHealthCommand = new AsyncRelayCommand(RefreshHealthAsync, () => !IsBusy);
        RefreshTreemapCommand = new AsyncRelayCommand(RefreshTreemapAsync, () => !IsBusy);
    }

    public StorageMapViewModel Map { get; }

    public GrowthWatchViewModel Growth { get; }

    public ObservableCollection<DriveHealthInfo> Drives { get; } = new();

    public ObservableCollection<StorageFolderItem> TreemapItems { get; } = new();

    public RelayCommand<string> SelectTabCommand { get; }

    public AsyncRelayCommand RefreshHealthCommand { get; }

    public AsyncRelayCommand RefreshTreemapCommand { get; }

    public string SelectedTab
    {
        get => _selectedTab;
        private set
        {
            if (SetProperty(ref _selectedTab, value))
            {
                OnPropertyChanged(nameof(IsMapTab));
                OnPropertyChanged(nameof(IsTreemapTab));
                OnPropertyChanged(nameof(IsGrowthTab));
                OnPropertyChanged(nameof(IsHealthTab));
            }
        }
    }

    public bool IsMapTab => SelectedTab == "map";
    public bool IsTreemapTab => SelectedTab == "treemap";
    public bool IsGrowthTab => SelectedTab == "growth";
    public bool IsHealthTab => SelectedTab == "health";

    public string TreemapStatus
    {
        get => _treemapStatus;
        private set => SetProperty(ref _treemapStatus, value);
    }

    public override Task LoadAsync() => SelectAndLoadAsync("map");

    private void SelectTab(string? tab)
    {
        if (tab is "map" or "treemap" or "growth" or "health")
        {
            _ = SelectAndLoadAsync(tab);
        }
    }

    private async Task SelectAndLoadAsync(string tab)
    {
        SelectedTab = tab;

        if (tab == "map")
        {
            await Map.EnsureLoadedAsync();
        }
        else if (tab == "growth")
        {
            await Growth.LoadAsync();
        }
        else if (tab == "treemap")
        {
            await RefreshTreemapAsync();
        }
        else if (tab == "health")
        {
            await RefreshHealthAsync();
        }
    }

    public async Task MapLoadAsync() => await Map.EnsureLoadedAsync();

    private async Task RefreshTreemapAsync()
    {
        if (IsBusy)
        {
            return;
        }

        if (_storage is null)
        {
            TreemapStatus = "Storage intelligence is unavailable.";
            return;
        }

        IsBusy = true;
        TreemapStatus = "Measuring folder sizes…";
        try
        {
            IReadOnlyList<StorageFolderItem> folders =
                await _storage.AnalyzeStorageMapAsync(Map.CurrentPath, 12);
            TreemapItems.Clear();
            foreach (StorageFolderItem item in folders.OrderByDescending(item => item.Bytes))
            {
                TreemapItems.Add(item);
            }

            TreemapStatus = TreemapItems.Count == 0
                ? "No measurable folders under the selected path."
                : $"{TreemapItems.Count} measured folder(s).";
        }
        catch (Exception ex)
        {
            _logger.Error("Disk analysis treemap measurement failed.", ex);
            TreemapStatus = "The treemap could not be measured.";
        }
        finally
        {
            IsBusy = false;
        }
    }

    private async Task RefreshHealthAsync()
    {
        if (IsBusy)
        {
            return;
        }

        if (_storage is null)
        {
            StatusMessage = "Drive health service is unavailable.";
            return;
        }

        IsBusy = true;
        StatusMessage = "Reading physical drive health…";
        try
        {
            Drives.Clear();
            foreach (DriveHealthInfo drive in await _storage.GetDrivesHealthAsync())
            {
                Drives.Add(drive);
            }
            StatusMessage = Drives.Count == 0
                ? "No physical drive health data was reported."
                : $"{Drives.Count} physical drive(s) reported.";
        }
        catch (Exception ex)
        {
            _logger.Error("Disk analysis drive health refresh failed.", ex);
            StatusMessage = "Physical drive health could not be read.";
        }
        finally
        {
            IsBusy = false;
        }
    }

    protected override void OnBusyChanged()
    {
        RefreshHealthCommand.NotifyCanExecuteChanged();
        RefreshTreemapCommand.NotifyCanExecuteChanged();
    }
}
