using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

public sealed partial class RestoreViewModel : ViewModelBase
{
    private readonly IUndoTimelineService _timeline;
    private readonly IRestorePointService _restorePoints;
    private readonly ISettingsService _settings;
    private readonly IToolLauncher _launcher;
    private readonly INavigationService _navigation;
    private readonly IAppLogger _logger;
    private string _selectedTab = "defaults";
    private string _timelineFilter = "All";

    public RestoreViewModel(
        IUndoTimelineService timeline,
        IRestorePointService restorePoints,
        ISettingsService settings,
        IToolLauncher launcher,
        INavigationService navigation,
        IAppLogger logger)
    {
        _timeline = timeline;
        _restorePoints = restorePoints;
        _settings = settings;
        _launcher = launcher;
        _navigation = navigation;
        _logger = logger;

        SelectTabCommand = new RelayCommand<string>(SelectTab);
        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        CreateRestorePointCommand = new AsyncRelayCommand(CreateRestorePointAsync, () => !IsBusy);
        UndoCommand = new AsyncRelayCommand<UndoEntry>(UndoAsync);
        OpenDebloatCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Debloat));
        OpenSystemProtectionCommand = new RelayCommand(OpenSystemProtection);
        RestoreSettingCommand = new RelayCommand<RestoreDefaultSettingItem>(RestoreSetting);
        KeepSettingCommand = new RelayCommand<RestoreDefaultSettingItem>(KeepSetting);
    }

    public ObservableCollection<RestoreDefaultSettingItem> DefaultSettings { get; } = new();

    public ObservableCollection<UndoEntry> Timeline { get; } = new();

    public ObservableCollection<UndoEntry> VisibleTimeline { get; } = new();

    public IReadOnlyList<string> TimelineFilters { get; } = new[] { "All", "Cleanup", "Debloat", "Android", "Startup", "Hosts", "Restore point" };

    public RelayCommand<string> SelectTabCommand { get; }
    public AsyncRelayCommand RefreshCommand { get; }
    public AsyncRelayCommand CreateRestorePointCommand { get; }
    public AsyncRelayCommand<UndoEntry> UndoCommand { get; }
    public RelayCommand OpenDebloatCommand { get; }
    public RelayCommand OpenSystemProtectionCommand { get; }
    public RelayCommand<RestoreDefaultSettingItem> RestoreSettingCommand { get; }
    public RelayCommand<RestoreDefaultSettingItem> KeepSettingCommand { get; }

    public string SelectedTab
    {
        get => _selectedTab;
        private set
        {
            if (SetProperty(ref _selectedTab, value))
            {
                OnPropertyChanged(nameof(IsDefaultsTab));
                OnPropertyChanged(nameof(IsTimelineTab));
            }
        }
    }

    public bool IsDefaultsTab => SelectedTab == "defaults";
    public bool IsTimelineTab => SelectedTab == "timeline";

    public string TimelineFilter
    {
        get => _timelineFilter;
        set
        {
            if (SetProperty(ref _timelineFilter, value))
            {
                ApplyTimelineFilter();
            }
        }
    }

    [ObservableProperty]
    private string _lastRestorePointText = "No restore point created through FPM.";

    [ObservableProperty]
    private string _restorePointStatus = "System Protection status is not measured here.";

    public override Task LoadAsync() => RefreshAsync();

    protected override void OnBusyChanged()
    {
        RefreshCommand.NotifyCanExecuteChanged();
        CreateRestorePointCommand.NotifyCanExecuteChanged();
    }

    private void SelectTab(string? tab)
    {
        if (tab is "defaults" or "timeline")
        {
            SelectedTab = tab;
        }
    }

    private async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            await Task.Yield();
            BuildDefaultSettings();
            Timeline.Clear();
            foreach (UndoEntry entry in _timeline.Load())
            {
                Timeline.Add(entry);
            }
            ApplyTimelineFilter();

            if (_settings.Current.LastRestorePointUtc is { } last)
            {
                LastRestorePointText = $"Last FPM restore point request: {last.ToLocalTime():yyyy-MM-dd HH:mm}";
            }

            StatusMessage = "Restore and recovery data refreshed.";
        }
        catch (Exception ex)
        {
            _logger.Error("Restore page refresh failed.", ex);
            StatusMessage = $"Restore page could not be refreshed: {ex.Message}";
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void BuildDefaultSettings()
    {
        DefaultSettings.Clear();
        HashSet<string> accepted = _settings.Current.RestoredDefaultSettingAcceptedIds
            .ToHashSet(StringComparer.OrdinalIgnoreCase);

        DefaultSettings.Add(new RestoreDefaultSettingItem(
            "browser",
            "Default browser",
            "Open Windows Default apps.",
            "Open Default apps",
            accepted.Contains("browser")));
        DefaultSettings.Add(new RestoreDefaultSettingItem(
            "startup",
            "Startup entries",
            "Review entries that start with Windows.",
            "Open Startup",
            accepted.Contains("startup")));
        DefaultSettings.Add(new RestoreDefaultSettingItem(
            "notifications",
            "Notification and pop-up settings",
            "Open Windows notification settings.",
            "Open Notifications",
            accepted.Contains("notifications")));
        DefaultSettings.Add(new RestoreDefaultSettingItem(
            "hosts",
            "Hosts block",
            "FPM can remove only its marked hosts section.",
            "Open Protection",
            accepted.Contains("hosts")));
    }

    private void ApplyTimelineFilter()
    {
        VisibleTimeline.Clear();
        foreach (UndoEntry entry in Timeline.Where(entry =>
                     TimelineFilter == "All" ||
                     string.Equals(entry.Type, TimelineFilter, StringComparison.OrdinalIgnoreCase)))
        {
            VisibleTimeline.Add(entry);
        }
    }

    private async Task CreateRestorePointAsync()
    {
        IsBusy = true;
        RestorePointStatus = "Waiting for administrator approval...";
        try
        {
            ElevationOutcome outcome = await _restorePoints.CreateAsync();
            RestorePointStatus = outcome.Cancelled
                ? "SKIPPED_ELEVATION — administrator permission was not approved."
                : outcome.Success
                    ? "Restore point request completed."
                    : $"Restore point request failed: {outcome.Message}";
            if (outcome.Success)
            {
                _settings.Current.LastRestorePointUtc = DateTime.UtcNow;
                _settings.Save();
                await RefreshAsync();
            }
        }
        catch (Exception ex)
        {
            RestorePointStatus = $"Restore point request failed: {ex.Message}";
            _logger.Error("Restore page restore-point request failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private async Task UndoAsync(UndoEntry? entry)
    {
        if (entry is null)
        {
            return;
        }

        if (!entry.UndoAvailable)
        {
            if (entry.Type == "Debloat")
            {
                _navigation.Navigate(PageKeys.Debloat);
            }
            return;
        }

        OperationResult result = _timeline.Undo(entry.Id);
        StatusMessage = result.Message;
        await RefreshAsync();
    }

    private void RestoreSetting(RestoreDefaultSettingItem? item)
    {
        if (item is null)
        {
            return;
        }

        switch (item.Id)
        {
            case "browser":
                _launcher.OpenUri("ms-settings:defaultapps");
                break;
            case "startup":
                _launcher.OpenUri("ms-settings:startupapps");
                break;
            case "notifications":
                _launcher.OpenUri("ms-settings:notifications");
                break;
            case "hosts":
                _navigation.Navigate(PageKeys.Protection);
                break;
        }
        StatusMessage = $"Opened the Windows setting for {item.Title}.";
    }

    private void KeepSetting(RestoreDefaultSettingItem? item)
    {
        if (item is null)
        {
            return;
        }

        if (!_settings.Current.RestoredDefaultSettingAcceptedIds.Any(id =>
                string.Equals(id, item.Id, StringComparison.OrdinalIgnoreCase)))
        {
            _settings.Current.RestoredDefaultSettingAcceptedIds.Add(item.Id);
            _settings.Save();
        }
        StatusMessage = $"{item.Title} accepted as the current baseline.";
        BuildDefaultSettings();
    }

    private void OpenSystemProtection()
    {
        try
        {
            _launcher.Start("SystemPropertiesProtection.exe", string.Empty);
            RestorePointStatus = "Opened System Protection.";
        }
        catch (Exception ex)
        {
            RestorePointStatus = $"Could not open System Protection: {ex.Message}";
        }
    }
}
