// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.Windows.Threading;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

public sealed partial class RestoreViewModel : ViewModelBase
{
    private const string SystemRestoreKey = @"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore";

    private readonly IUndoTimelineService _timeline;
    private readonly IDefaultSettingsDriftService _drift;
    private readonly IRestorePointService _restorePoints;
    private readonly ISettingsService _settings;
    private readonly IToolLauncher _launcher;
    private readonly INavigationService _navigation;
    private readonly IUserConfirmationService _confirmation;
    private readonly IAppLogger _logger;
    private DispatcherTimer? _refreshTimer;
    private string _selectedTab = "defaults";
    private string _timelineFilter = "All";
    private string _timelineDateFilter = "Any time";

    public RestoreViewModel(
        IUndoTimelineService timeline,
        IDefaultSettingsDriftService drift,
        IRestorePointService restorePoints,
        ISettingsService settings,
        IToolLauncher launcher,
        INavigationService navigation,
        IUserConfirmationService confirmation,
        IAppLogger logger)
    {
        _timeline = timeline;
        _drift = drift;
        _restorePoints = restorePoints;
        _settings = settings;
        _launcher = launcher;
        _navigation = navigation;
        _confirmation = confirmation;
        _logger = logger;

        SelectTabCommand = new RelayCommand<string>(SelectTab);
        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        CreateRestorePointCommand = new AsyncRelayCommand(CreateRestorePointAsync, () => !IsBusy);
        UndoCommand = new AsyncRelayCommand<UndoEntry>(UndoAsync);
        OpenDebloatCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Debloat));
        OpenSystemProtectionCommand = new RelayCommand(OpenSystemProtection);
        OpenSystemRestoreCommand = new RelayCommand(OpenSystemRestore);
        RestoreSettingCommand = new AsyncRelayCommand<RestoreDefaultSettingItem>(RestoreSettingAsync);
        KeepSettingCommand = new RelayCommand<RestoreDefaultSettingItem>(KeepSetting);
        StartRefreshTimer();
        _ = Task.Run(() =>
        {
            try
            {
                _drift.Measure();
            }
            catch (Exception ex)
            {
                _logger.Error("Startup default-settings check failed.", ex);
            }
        });
    }

    public ObservableCollection<RestoreDefaultSettingItem> DefaultSettings { get; } = new();

    public ObservableCollection<UndoEntry> Timeline { get; } = new();

    public ObservableCollection<UndoEntry> VisibleTimeline { get; } = new();

    public ObservableCollection<RestorePointInfo> RestorePoints { get; } = new();

    public IReadOnlyList<string> TimelineFilters { get; } =
        new[] { "All", "Cleanup", "Debloat", "Android", "Startup", "Hosts", "Restore point" };

    public IReadOnlyList<string> TimelineDateFilters { get; } =
        new[] { "Any time", "Last 7 days", "Last 30 days" };

    public RelayCommand<string> SelectTabCommand { get; }
    public AsyncRelayCommand RefreshCommand { get; }
    public AsyncRelayCommand CreateRestorePointCommand { get; }
    public AsyncRelayCommand<UndoEntry> UndoCommand { get; }
    public RelayCommand OpenDebloatCommand { get; }
    public RelayCommand OpenSystemProtectionCommand { get; }
    public RelayCommand OpenSystemRestoreCommand { get; }
    public AsyncRelayCommand<RestoreDefaultSettingItem> RestoreSettingCommand { get; }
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

    public string TimelineDateFilter
    {
        get => _timelineDateFilter;
        set
        {
            if (SetProperty(ref _timelineDateFilter, value))
            {
                ApplyTimelineFilter();
            }
        }
    }

    [ObservableProperty]
    private string _lastRestorePointText = "No restore point created through FPM.";

    [ObservableProperty]
    private string _restorePointStatus = "System Protection status is not measured here.";

    [ObservableProperty]
    private bool _isSystemProtectionOff;

    [ObservableProperty]
    private string _defaultSettingsSummary = "Reading the accepted baseline…";

    [ObservableProperty]
    private string _defaultSettingsChangedText = string.Empty;

    [ObservableProperty]
    private string _defaultSettingsRecommendationText = "Recommend restoring 0 items";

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

    private void StartRefreshTimer()
    {
        if (_refreshTimer is not null)
        {
            return;
        }

        _refreshTimer = new DispatcherTimer { Interval = TimeSpan.FromMinutes(15) };
        _refreshTimer.Tick += async (_, _) => await RefreshAsync();
        _refreshTimer.Start();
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
            else
            {
                LastRestorePointText = "No restore point created through FPM.";
            }

            ReadSystemProtection();
            await LoadRestorePointsAsync();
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

    private async Task LoadRestorePointsAsync()
    {
        RestorePoints.Clear();
        try
        {
            IReadOnlyList<RestorePointInfo> points = await _restorePoints.ListAsync();
            foreach (RestorePointInfo point in points)
            {
                RestorePoints.Add(point);
            }

            if (points.Count > 0)
            {
                LastRestorePointText =
                    $"Latest Windows restore point: {points[0].CreatedLocal:yyyy-MM-dd HH:mm}";
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Restore-point list could not be read.", ex);
            RestorePointStatus = IsSystemProtectionOff
                ? "System Protection is off; open System Protection to view or enable it."
                : "Windows requires administrator permission to list restore points. " +
                  "Open System Protection to view them.";
        }
    }

    private void ReadSystemProtection()
    {
        try
        {
            using RegistryKey? key = Registry.LocalMachine.OpenSubKey(SystemRestoreKey);
            if (key?.GetValue("DisableSR") is int disabled && disabled != 0)
            {
                IsSystemProtectionOff = true;
                RestorePointStatus =
                    "System Protection appears disabled (DisableSR = 1). Open System Protection and " +
                    "turn it on before relying on restore points.";
                return;
            }

            IsSystemProtectionOff = false;
            RestorePointStatus = key is null
                ? "System Protection status is not exposed by this Windows install; open System Protection to check it."
                : "System Protection is enabled according to Windows.";
        }
        catch (Exception ex)
        {
            IsSystemProtectionOff = false;
            RestorePointStatus = $"System Protection status could not be read: {ex.Message}";
        }
    }

    private async Task CreateRestorePointAsync()
    {
        if (!_confirmation.Confirm(
                "Create a restore point?",
                "Windows will ask for administrator approval. FPM only requests the restore point; " +
                "Windows creates it."))
        {
            RestorePointStatus = "Cancelled before requesting a restore point.";
            return;
        }

        IsBusy = true;
        RestorePointStatus = "Waiting for administrator approval...";
        bool created = false;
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
                created = true;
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

        if (created)
        {
            await RefreshAsync();
        }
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

    private void OpenSystemRestore()
    {
        try
        {
            _launcher.Start("rstrui.exe", string.Empty);
            RestorePointStatus = "Opened System Restore.";
        }
        catch (Exception ex)
        {
            RestorePointStatus = $"Could not open System Restore: {ex.Message}";
        }
    }
}
