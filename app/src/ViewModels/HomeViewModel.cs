// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Windows;
using System.Windows.Threading;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Boost;

namespace PCManager.ViewModels;

/// <summary>
/// Home: the contextual tip, the PC Boost hero card (live memory load + temporary-file
/// size), the Boost action, the Smart Boost switch, the 2x2 quick-action grid and the
/// compact capture strip.
/// </summary>
public sealed partial class HomeViewModel : ViewModelBase, IDisposable
{
    // HM-01: the twelve tips live in Core so they can be tested and shown in the Tips window.
    private static IReadOnlyList<HomeTip> Tips => Core.Models.HomeTips.All;

    private readonly IPcBoostService _boost;
    private bool _boostRunning;
    private readonly BoostCoordinator _boostCoordinator;
    private readonly ITempFileCleaner _tempCleaner;
    private readonly ISettingsService _settings;
    private readonly INavigationService _navigation;
    private readonly IProcessService _processes;
    private readonly IStorageService _storage;
    private readonly IToolLauncher _launcher;
    private readonly IAiToolWindowService _aiTools;
    private readonly IAppLogger _logger;
    private readonly ICoexistenceProbe _coexistence;
    private readonly SettingsViewModel _settingsViewModel;
    private readonly DispatcherTimer _timer;

    private DateTime _lastSmartBoost = DateTime.MinValue;
    private int _tipIndex;

    public HomeViewModel(
        IPcBoostService boost,
        BoostCoordinator boostCoordinator,
        ITempFileCleaner tempCleaner,
        ISettingsService settings,
        INavigationService navigation,
        IProcessService processes,
        IStorageService storage,
        IToolLauncher launcher,
        IAiToolWindowService aiTools,
        BatteryStatusViewModel battery,
        TemperatureStatusViewModel temperature,
        HealthScoreViewModel healthScore,
        ICoexistenceProbe coexistence,
        SettingsViewModel settingsViewModel,
        IAppLogger logger)
    {
        _boost = boost;
        _boostCoordinator = boostCoordinator;
        _tempCleaner = tempCleaner;
        _settings = settings;
        _navigation = navigation;
        _processes = processes;
        _storage = storage;
        _launcher = launcher;
        _aiTools = aiTools;
        Battery = battery;
        Temperature = temperature;
        HealthScore = healthScore;
        _coexistence = coexistence;
        _settingsViewModel = settingsViewModel;
        _logger = logger;

        // HM-01: the close button persists, and Settings can bring the card back.
        _isTipVisible = settings.Current.ShowHomeTips;

        // HM-07: only worth asking when the user has not dismissed the notice already.
        DismissCoexistenceCommand = new RelayCommand(DismissCoexistence);
        if (!settings.Current.CoexistenceNoticeDismissed)
        {
            _ = CheckCoexistenceAsync();
        }

        // The command itself must not disable the button during the 2 s result window; the
        // in-flight phase and the guard below own re-entry instead.
        BoostCommand = new AsyncRelayCommand(
            BoostAsync,
            AsyncRelayCommandOptions.AllowConcurrentExecutions);
        CancelBoostCommand = new RelayCommand(
            () => _boostCoordinator.Cancel(),
            () => _boostCoordinator.IsBusy);
        AllowTempBoostCommand = new AsyncRelayCommand(() => DecideTempAsync(allow: true));
        SkipTempBoostCommand = new AsyncRelayCommand(() => DecideTempAsync(allow: false));
        CancelTempConsentCommand = new RelayCommand(() => IsTempConsentOpen = false);
        PrimaryBoostCommand = new RelayCommand(() =>
        {
            if (BoostInFlight)
            {
                CancelBoostCommand.Execute(null);
                return;
            }

            if (BoostCommand.CanExecute(null))
            {
                BoostCommand.Execute(null);
            }
        });
        CaptureCommand = new AsyncRelayCommand(CaptureAsync, () => !IsBusy);
        // M1: every cleanup entry opens the one Deep cleanup window, not a page section.
        CleanEverythingCommand = new RelayCommand(
            () => Core.Windows.FeatureWindows.Show(PCManager.Core.Windows.FeatureSurfaces.DeepCleanup));
        OpenProtectionCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Protection));
        OpenProcessesCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Process));
        OpenHealthCheckCommand = new RelayCommand(
            () => Core.Windows.FeatureWindows.Show(PCManager.Core.Windows.FeatureSurfaces.HealthCheck));
        OpenCleanupCommand = new RelayCommand(
            () => Core.Windows.FeatureWindows.Show(PCManager.Core.Windows.FeatureSurfaces.DeepCleanup));
        OpenStartupCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Startup));
        OpenTipLinkCommand = new RelayCommand(OpenTipLink);
        PreviousTipCommand = new RelayCommand(() => MoveTip(-1));
        NextTipCommand = new RelayCommand(() => MoveTip(1));
        DismissTipCommand = new RelayCommand(DismissTip);
        // HM-02: the link opens Settings with Performance expanded, not a second copy of the switch.
        OpenSmartBoostSettingsCommand = new RelayCommand(() =>
        {
            _settingsViewModel.IsPerformanceGroupExpanded = true;
            _navigation.Navigate(PageKeys.Settings);
        });
        OpenMemoryCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Memory));
        OpenStorageCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Storage));

        StatusMessage = "Ready.";

        _boostCoordinator.Changed += OnBoostChanged;
        _boostCoordinator.Changed += (_, _) =>
        {
            if (_boostCoordinator.Phase == BoostPhase.Completed)
            {
                _logger.Info($"Boost result: {_boostCoordinator.ResultText}");
            }
        };

        // Live gauge: GlobalMemoryStatusEx is allocation-free, so a 4 s poll is cheap.
        _timer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(4) };
        _timer.Tick += (_, _) => OnTick();
        _timer.Start();
    }

    /// <summary>Shared battery reading (T1); the tile hides itself when there is no battery.</summary>
    public BatteryStatusViewModel Battery { get; }

    /// <summary>Shared temperature reading (T2), rendered next to the battery tile.</summary>
    public TemperatureStatusViewModel Temperature { get; }

    /// <summary>v7 §9 Health Score card, calculated from the readings this PC exposes.</summary>
    public HealthScoreViewModel HealthScore { get; }

    public AsyncRelayCommand BoostCommand { get; }
    public RelayCommand CancelBoostCommand { get; }

    /// <summary>§7.2: the in-button Boost press also cancels an in-flight run (press again).</summary>
    public RelayCommand PrimaryBoostCommand { get; }
    public AsyncRelayCommand AllowTempBoostCommand { get; }
    public AsyncRelayCommand SkipTempBoostCommand { get; }
    public RelayCommand CancelTempConsentCommand { get; }
    public AsyncRelayCommand CaptureCommand { get; }

    /// <summary>HM-04: the Home strip badge mirrors the recorded Capture & Act shortcut.</summary>
    public string CircleToActShortcut => _settings.Current.CircleToActShortcut;
    public RelayCommand CleanEverythingCommand { get; }
    public RelayCommand OpenProtectionCommand { get; }

    /// <summary>§7.1: the Home health check tile opens the running window.</summary>
    public RelayCommand OpenHealthCheckCommand { get; }
    public RelayCommand OpenProcessesCommand { get; }
    public RelayCommand OpenCleanupCommand { get; }
    public RelayCommand OpenStartupCommand { get; }
    public RelayCommand OpenTipLinkCommand { get; }
    public RelayCommand PreviousTipCommand { get; }
    public RelayCommand NextTipCommand { get; }
    public RelayCommand DismissTipCommand { get; }

    /// <summary>HM-07: hides the Microsoft PC Manager notice and remembers the choice.</summary>
    public RelayCommand DismissCoexistenceCommand { get; }

    /// <summary>HM-02: "Set Smart boost" opens Settings → Performance with the group open.</summary>
    public RelayCommand OpenSmartBoostSettingsCommand { get; }
    public RelayCommand OpenMemoryCommand { get; }
    public RelayCommand OpenStorageCommand { get; }

    [ObservableProperty]
    private bool _isTipVisible = true;

    /// <summary>HM-07: Microsoft PC Manager is on this PC and the notice was not dismissed.</summary>
    [ObservableProperty]
    private bool _isCoexistenceVisible;

    [ObservableProperty]
    private string _boostStatusText = "0 KB of temporary files released so far.";

    [ObservableProperty]
    private string _processCountText = "-";

    [ObservableProperty]
    private string _diskUsageText = "-";

    [ObservableProperty]
    private double _diskUsedPercent;

    [ObservableProperty]
    private double _loadPercent;

    [ObservableProperty]
    private string _availableText = "-";

    [ObservableProperty]
    private string _tempFilesText = "-";

    [ObservableProperty]
    private string _resultText = "Nothing has been optimised yet.";

    /// <summary>§7.1: the Home tile shows the last check's verdict and when it ran.</summary>
    [ObservableProperty]
    private string _lastCheckText = "Check now";

    public string LoadText => $"{LoadPercent:0}%";

    public string MemoryChipText => $"Memory {LoadText}";

    public string StorageChipText => $"Disk {DiskUsageText}";

    public string TipTitle => Tips[_tipIndex].Title;

    public string TipBody => Tips[_tipIndex].Body;

    public string TipLinkText => Tips[_tipIndex].LinkText;

    public int TipIndex => _tipIndex;

    /// <summary>Boost button caption; the command itself disables the button while busy.</summary>
    public string BoostButtonText => IsBusy ? "Optimizing..." : "Boost";

    partial void OnLoadPercentChanged(double value)
    {
        OnPropertyChanged(nameof(LoadText));
        OnPropertyChanged(nameof(MemoryChipText));
    }

    partial void OnDiskUsageTextChanged(string value) => OnPropertyChanged(nameof(StorageChipText));

    /// <summary>True when Smart Boost should trim automatically (settings-backed).</summary>
    public bool SmartBoostEnabled
    {
        get => _settings.Current.SmartBoostEnabled;
        set
        {
            if (_settings.Current.SmartBoostEnabled == value)
            {
                return;
            }

            _settings.Current.SmartBoostEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? $"Smart Boost on - memory is trimmed automatically above {_settings.Current.SmartBoostThresholdPercent}%."
                : "Smart Boost off.";
        }
    }

    public override async Task LoadAsync()
    {
        RefreshMemory();
        await RefreshTempAsync();
        await RefreshOverviewAsync();
        await HealthScore.LoadAsync();
        RefreshLastCheck();
    }

    private void RefreshLastCheck()
    {
        DateTime? last = _settings.Current.LastHealthCheckUtc;

        if (last is null)
        {
            LastCheckText = "Check now";
            return;
        }

        DateTime local = last.Value.ToLocalTime();
        int days = (DateTime.Today - local.Date).Days;
        string when = days switch
        {
            <= 0 => $"today at {local:HH:mm}",
            1 => "yesterday",
            _ => $"{days} days ago",
        };

        string status = _settings.Current.LastHealthCheckStatus;
        LastCheckText = string.IsNullOrWhiteSpace(status)
            ? $"Checked {when}"
            : $"Checked {when} · {status}";
    }

    protected override void OnBusyChanged()
    {
        BoostCommand.NotifyCanExecuteChanged();
        CancelBoostCommand.NotifyCanExecuteChanged();
        CaptureCommand.NotifyCanExecuteChanged();
        OnPropertyChanged(nameof(BoostButtonText));
        OnPropertyChanged(nameof(BoostMotionLevel));
    }

    private void OnTick()
    {
        RefreshMemory();

        if (!_settings.Current.SmartBoostEnabled || IsBusy)
        {
            return;
        }

        if (LoadPercent < _settings.Current.SmartBoostThresholdPercent)
        {
            return;
        }

        // At most one automatic trim per minute so the machine is not constantly poked.
        if (DateTime.UtcNow - _lastSmartBoost < TimeSpan.FromMinutes(1))
        {
            return;
        }

        _lastSmartBoost = DateTime.UtcNow;
        _logger.Info($"Smart Boost triggered at {LoadPercent:0}% load.");
        _ = RunBoostAsync(BoostTrigger.Automatic, allowTemp: false);
    }

    private void RefreshMemory()
    {
        try
        {
            ApplySnapshot(_boost.GetMemorySnapshot());
        }
        catch (Exception ex)
        {
            StatusMessage = ex.Message;
        }
    }

    private async Task RefreshTempAsync()
    {
        try
        {
            TempFilesText = ByteFormatter.Format(await Task.Run(_tempCleaner.GetReclaimableBytes));
        }
        catch (Exception ex)
        {
            TempFilesText = "unavailable";
            _logger.Error("Temp size scan failed.", ex);
        }
    }

    /// <summary>
    /// HM-01: a tip's link stays inside FPM — the Tips window or the surface the tip is about.
    /// Nothing here opens an external page.
    /// </summary>
    private void OpenTipLink()
    {
        HomeTip tip = Tips[_tipIndex];

        switch (tip.Action)
        {
            case HomeTipAction.CleanupCenter:
                CleanEverythingCommand.Execute(null);
                StatusMessage = "Opened Deep cleanup.";
                return;
            case HomeTipAction.Startup:
                OpenStartupCommand.Execute(null);
                StatusMessage = "Opened startup apps.";
                return;
            case HomeTipAction.HealthCheck:
                OpenHealthCheckCommand.Execute(null);
                StatusMessage = "Opened Health check.";
                return;
            case HomeTipAction.Storage:
                OpenStorageCommand.Execute(null);
                StatusMessage = "Opened Storage.";
                return;
            case HomeTipAction.Files:
                _navigation.Navigate(PageKeys.Files);
                StatusMessage = "Opened Files.";
                return;
            case HomeTipAction.Toolbar:
                _navigation.Navigate(PageKeys.Settings);
                StatusMessage = "Opened Settings for the desktop toolbar.";
                return;
            case HomeTipAction.Shortcuts:
                _navigation.Navigate(PageKeys.Settings);
                StatusMessage = "Opened Settings → Help for the shortcut map.";
                return;
            default:
                Core.Windows.FeatureWindows.Show(Core.Windows.FeatureSurfaces.Tips);
                StatusMessage = "Opened the tips window.";
                return;
        }
    }

    /// <summary>
    /// HM-07: shows the notice only when the probe positively finds Microsoft PC Manager. A failed
    /// or slow read leaves it hidden — the card never guesses.
    /// </summary>
    private async Task CheckCoexistenceAsync()
    {
        try
        {
            IsCoexistenceVisible = await _coexistence.IsMicrosoftPcManagerPresentAsync().ConfigureAwait(true);
        }
        catch (Exception ex)
        {
            IsCoexistenceVisible = false;
            _logger.Info($"Coexistence probe failed: {ex.Message}");
        }
    }

    private void DismissCoexistence()
    {
        IsCoexistenceVisible = false;
        _settings.Current.CoexistenceNoticeDismissed = true;
        _settings.Save();
    }

    /// <summary>HM-01: closing the card persists, and Settings → General can bring it back.</summary>
    private void DismissTip()
    {
        IsTipVisible = false;
        _settings.Current.ShowHomeTips = false;
        _settings.Save();
        StatusMessage = "Tips hidden. Settings → General shows them again.";
    }

    private void MoveTip(int delta)
    {
        _tipIndex = (_tipIndex + delta + Tips.Count) % Tips.Count;
        OnPropertyChanged(nameof(TipTitle));
        OnPropertyChanged(nameof(TipBody));
        OnPropertyChanged(nameof(TipLinkText));
        OnPropertyChanged(nameof(TipIndex));
    }

    /// <summary>Counts the user-facing processes and reads the system drive, exactly as the cards show them.</summary>
    private async Task RefreshOverviewAsync()
    {
        try
        {
            IReadOnlyList<ProcessInfo> processes = await _processes.GetProcessesAsync();
            int count = processes.Count(p =>
                !p.IsSystem && !AppInfo.IsProtectedProcessName(p.Name) && !string.IsNullOrWhiteSpace(p.Name));
            // §7.4/V8-07: the Home card reports the live state as one line, not a bare count.
            ProcessCountText = $"In progress · {(count == 1 ? "1 app" : $"{count} apps")}";
        }
        catch (Exception ex)
        {
            ProcessCountText = "In progress · unavailable";
            _logger.Error("Process count failed.", ex);
        }

        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync();
            string root = Path.GetPathRoot(Environment.GetFolderPath(Environment.SpecialFolder.Windows)) ?? "C:\\";
            DriveSpace? systemDrive = drives.FirstOrDefault(d =>
                string.Equals(d.Name, root, StringComparison.OrdinalIgnoreCase));
            systemDrive ??= drives.FirstOrDefault();

            if (systemDrive is null || systemDrive.TotalBytes <= 0)
            {
                DiskUsageText = "unavailable";
                return;
            }

            const double gigabyte = 1024d * 1024d * 1024d;
            DiskUsageText = $"{systemDrive.UsedBytes / gigabyte:0.#}/{systemDrive.TotalBytes / gigabyte:0.#} GB";
            DiskUsedPercent = systemDrive.UsedPercent;
        }
        catch (Exception ex)
        {
            DiskUsageText = "unavailable";
            _logger.Error("Drive usage failed.", ex);
        }
    }

    private async Task CaptureAsync()
    {
        _aiTools.Open("circle-to-act");
        StatusMessage = "Capture & Act opened. Drag a region to read its text.";
        await Task.CompletedTask;
    }

    /// <summary>§7.2: the in-button visual follows the shared phase and the motion level.</summary>
    public BoostPhase BoostPhase => _boostCoordinator.Phase;

    public MotionLevel BoostMotionLevel =>
        _settings.Current.ReduceMotion ? MotionLevel.Reduced : MotionLevel.Full;

    public bool BoostWasCancelled => _boostCoordinator.WasCancelled;

    /// <summary>No stage reports a denominator yet, so the fill shimmers instead of inventing one.</summary>
    public double BoostProgress => double.NaN;

    /// <summary>§7.2: the button is inert only while the run is actually working, not during the result.</summary>
    public bool CanPressBoost => !BoostInFlight;

    public bool BoostInFlight => BoostPhase is BoostPhase.Measuring or BoostPhase.Working;

    /// <summary>True while the inline §4 consent panel is open on the PC boost card.</summary>
    [ObservableProperty]
    private bool _isTempConsentOpen;

    [ObservableProperty]
    private bool _rememberTempChoice;

    [ObservableProperty]
    private string _tempConsentText = string.Empty;

    public string BoostHeadline => _boostCoordinator.Headline;

    public string BoostResultText => _boostCoordinator.ResultText;

    public long BoostFreedBytes => _boostCoordinator.TempFreedBytes;

    /// <summary>
    /// §4: the first Boost asks inline before releasing temp files. A remembered answer, or an
    /// explicit setting, runs straight away; declining still trims memory.
    /// </summary>
    private async Task BoostAsync()
    {
        if (_boostRunning)
        {
            return;
        }

        TempConsentChoice consent = _settings.Current.BoostTempConsent;
        long reclaimable = consent == TempConsentChoice.Ask ? GetReclaimableTempBytes() : 0;
        TempConsentDecision plan = TempConsentPolicy.Plan(consent, reclaimable);

        if (plan.Ask)
        {
            TempConsentText = $"Release {ByteFormatter.Format(reclaimable)} of safe temporary files from your own temp folder?";
            IsTempConsentOpen = true;
            return;
        }

        await RunBoostAsync(BoostTrigger.Manual, plan.AllowTemp);
    }

    /// <summary>W5: a toolbar Boost with an undecided consent hands the question to this panel.</summary>
    public Task RequestBoostAsync() => BoostAsync();

    private async Task DecideTempAsync(bool allow)
    {
        if (_boostRunning)
        {
            return;
        }

        TempConsentChoice current = _settings.Current.BoostTempConsent;
        _settings.Current.BoostTempConsent = TempConsentPolicy.Remember(current, allow, RememberTempChoice);
        _settings.Save();
        IsTempConsentOpen = false;

        if (RememberTempChoice)
        {
            _logger.Info($"Boost temp-file consent remembered: {TempConsentPolicy.Label(_settings.Current.BoostTempConsent)}.");
        }

        await RunBoostAsync(BoostTrigger.Manual, allow);
    }

    private long GetReclaimableTempBytes()
    {
        try
        {
            return _tempCleaner.GetReclaimableBytes();
        }
        catch (Exception ex)
        {
            _logger.Error("Temp size scan failed.", ex);
            return 0;
        }
    }

    private async Task RunBoostAsync(BoostTrigger trigger, bool allowTemp)
    {
        _boostRunning = true;
        IsBusy = true;

        try
        {
            await _boostCoordinator.RunAsync(trigger, allowTemp);
            _boostRunning = false; // the run is over; the refresh below must not swallow the next press
            RefreshMemory();
            await RefreshTempAsync();

            if (_boostCoordinator.WasCancelled)
            {
                BoostStatusText = "Boost cancelled.";
                StatusMessage = "Boost cancelled.";
                return;
            }

            if (_boostCoordinator.Phase == BoostPhase.Failed)
            {
                BoostStatusText = "Boost failed — nothing was trimmed.";
                StatusMessage = "Boost failed — nothing was trimmed.";
                return;
            }

            StatusMessage = trigger == BoostTrigger.Automatic ? "Smart Boost finished." : "Boost complete.";
        }
        catch (Exception ex)
        {
            StatusMessage = $"Boost failed: {ex.Message}";
            _logger.Error("Boost failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void OnBoostChanged(object? sender, EventArgs e)
    {
        void Apply()
        {
            if (_boostCoordinator.LastResult is { } trim)
            {
                ApplySnapshot(trim.After);
                ResultText = $"{trim.WorkingSetsTrimmed} working sets trimmed · {trim.AvailableDeltaText} available";
            }

            if (_boostCoordinator.Phase == BoostPhase.Completed)
            {
                BoostStatusText = _boostCoordinator.Headline;
            }
            else if (_boostCoordinator.Phase == BoostPhase.Failed)
            {
                BoostStatusText = "Boost failed — nothing was trimmed.";
            }

            if (BoostPhase is BoostPhase.Measuring or BoostPhase.Working)
            {
                StatusMessage = _boostCoordinator.Headline;
            }

            OnPropertyChanged(nameof(BoostPhase));
            OnPropertyChanged(nameof(BoostHeadline));
            OnPropertyChanged(nameof(BoostResultText));
            OnPropertyChanged(nameof(BoostFreedBytes));
            OnPropertyChanged(nameof(BoostWasCancelled));
            OnPropertyChanged(nameof(BoostButtonText));
            OnPropertyChanged(nameof(BoostInFlight));
            OnPropertyChanged(nameof(CanPressBoost));
            CancelBoostCommand.NotifyCanExecuteChanged();
        }

        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(Apply);
            return;
        }

        Apply();
    }

    private void ApplySnapshot(MemorySnapshot snapshot)
    {
        LoadPercent = snapshot.LoadPercent;
        AvailableText = $"{ByteFormatter.Format((long)snapshot.AvailableBytes)} free of {ByteFormatter.Format((long)snapshot.TotalPhysicalBytes)}";
    }

    public void Dispose()
    {
        _timer.Stop();
        _boostCoordinator.Changed -= OnBoostChanged;
    }

}
