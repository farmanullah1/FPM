// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Settings;

namespace PCManager.ViewModels;

/// <summary>
/// Settings: start with Windows (own Run value), Smart Boost threshold, the Light/Dark
/// switch and the About block. All persistent state lives in
/// %LOCALAPPDATA%\FarmanullahPCManager\settings.json; the Run value is the only registry
/// write and it uses the value name "FarmanullahPCManager".
/// </summary>
public sealed partial class SettingsViewModel : ViewModelBase
{
    private readonly IAppStartupService _appStartup;
    private readonly ISettingsService _settings;
    private readonly IThemeService _theme;
    private readonly IToolLauncher _launcher;
    private readonly IWhitelistService _whitelist;
    private readonly IAppLogger _logger;
    private readonly IMaintenanceReadinessService? _readinessService;
    private readonly ISettingsTransferService _transfer;
    private readonly IQuietModeService _quietMode;
    private readonly IPortableModeService _portable;
    private readonly ITourLauncher? _tourLauncher;
    private readonly ILanguageSwitchService? _languageSwitch;
    private readonly PCManager.Services.Audio.IAudioGuardRuntime? _audioGuardRuntime;

    public SettingsViewModel(
        IAppStartupService appStartup,
        ISettingsService settings,
        IThemeService theme,
        IToolLauncher launcher,
        IWhitelistService whitelist,
        IAppLogger logger,
        BatteryStatusViewModel battery,
        TemperatureStatusViewModel temperature,
        ISettingsTransferService transfer,
        IQuietModeService quietMode,
        IPortableModeService portable,
        IAppDiagnosticsService diagnostics,
        PrivacyViewModel privacy,
        UndoCenterViewModel undoCenter,
        IMaintenanceReadinessService? readinessService = null,
        IFloatingToolbarHost? toolbarHost = null,
        INavigationService? navigation = null,
        ITourLauncher? tourLauncher = null,
        ILanguageSwitchService? languageSwitch = null,
        IGlobalHotkeyService? hotkeys = null,
        RulesViewModel? rules = null,
        PCManager.Services.Audio.IAudioGuardRuntime? audioGuardRuntime = null)
    {
        _appStartup = appStartup;
        _settings = settings;
        _theme = theme;
        _launcher = launcher;
        _whitelist = whitelist;
        _logger = logger;
        _transfer = transfer;
        _quietMode = quietMode;
        _portable = portable;
        _diagnostics = diagnostics;
        Privacy = privacy;
        UndoCenter = undoCenter;
        Rules = rules;
        Battery = battery;
        Temperature = temperature;
        _readinessService = readinessService;
        _hotkeys = hotkeys;
        _tourLauncher = tourLauncher;
        _languageSwitch = languageSwitch;
        _audioGuardRuntime = audioGuardRuntime;

        OpenDataFolderCommand = new RelayCommand(() => OpenFolder(AppInfo.DataFolder));
        OpenLogFolderCommand = new RelayCommand(OpenLogFolder);
        ResetThresholdCommand = new RelayCommand(() => SmartBoostThreshold = 75);
        AddWhitelistCommand = new RelayCommand(AddWhitelistPath);
        RemoveWhitelistCommand = new RelayCommand(RemoveWhitelistPath, () => SelectedWhitelistEntry is not null);
        ReloadWhitelistCommand = new RelayCommand(ReloadWhitelist);
        OpenWhitelistFolderCommand = new RelayCommand(() => OpenFolder(AppInfo.DataFolder));
        SetQuarantineRetentionCommand = new RelayCommand<string>(SetQuarantineRetention);
        SetQuarantineMaxSizeCommand = new RelayCommand<string>(SetQuarantineMaxSize);
        RunReadinessCheckCommand = new AsyncRelayCommand(RunReadinessCheckAsync, () => !IsBusy && !IsRunningReadinessCheck);
        InitializeSettingsTransfer();
        InitializeQuietMode();
        InitializeNotifications();
        InitializeFeatures();
        InitializeSettingsV2(toolbarHost, navigation);
        InitializeAbout();
        InitializeHelp();

        RefreshWhitelist();
    }

    /// <summary>V9-05: the Rules section; null only in tests that do not exercise it.</summary>
    public RulesViewModel? Rules { get; }

    public RelayCommand OpenDataFolderCommand { get; }
    public RelayCommand ReplayTourCommand { get; private set; } = null!;
    public RelayCommand OpenLogFolderCommand { get; }
    public RelayCommand ResetThresholdCommand { get; }
    public RelayCommand AddWhitelistCommand { get; }
    public RelayCommand RemoveWhitelistCommand { get; }
    public RelayCommand ReloadWhitelistCommand { get; }
    public RelayCommand OpenWhitelistFolderCommand { get; }
    public RelayCommand<string> SetQuarantineRetentionCommand { get; }
    public RelayCommand<string> SetQuarantineMaxSizeCommand { get; }
    public AsyncRelayCommand RunReadinessCheckCommand { get; }

    /// <summary>v7 §16.5 consolidated undo surface; the card binds to its own view model.</summary>
    public UndoCenterViewModel UndoCenter { get; }

    public PrivacyViewModel Privacy { get; }

    /// <summary>T1: the same shared battery reading, including its honest unavailable state.</summary>
    public BatteryStatusViewModel Battery { get; }

    /// <summary>T2: shared temperature reading and the °C/°F choice.</summary>
    public TemperatureStatusViewModel Temperature { get; }

    public bool IsFahrenheit
    {
        get => _settings.Current.TemperatureUnit == TemperatureUnit.Fahrenheit;
        set
        {
            TemperatureUnit unit = value ? TemperatureUnit.Fahrenheit : TemperatureUnit.Celsius;
            if (_settings.Current.TemperatureUnit == unit)
            {
                return;
            }

            _settings.Current.TemperatureUnit = unit;
            _settings.Save();
            Temperature.RefreshUnits();
            OnPropertyChanged();
        }
    }

    public ObservableCollection<string> WhitelistEntries { get; } = new();
    public ObservableCollection<ReadinessCheckItem> ReadinessChecks { get; } = new();

    [ObservableProperty]
    private string _whitelistPathInput = string.Empty;

    [ObservableProperty]
    private string? _selectedWhitelistEntry;

    [ObservableProperty]
    private string _whitelistCountText = "No protected paths yet.";

    [ObservableProperty]
    private bool _hasReadinessResult;

    [ObservableProperty]
    private bool _isRunningReadinessCheck;

    [ObservableProperty]
    private string _readinessSummary = "Check FPM subsystems, data folder, rule catalog, and storage headroom.";

    public string WhitelistFilePath => _whitelist.FilePath;

    partial void OnSelectedWhitelistEntryChanged(string? value)
        => RemoveWhitelistCommand.NotifyCanExecuteChanged();

    public override async Task LoadAsync()
    {
        RefreshWhitelist();
        RefreshQuietModeStatus();
        SampleDiagnostics();
        Privacy.Refresh();
        await UndoCenter.LoadAsync();
    }

    public string ProductName => AppInfo.ProductName;
    public string DataFolderPath => AppInfo.DataFolder;

    /// <summary>v7 §19: which root this run writes to, and why it is the portable one or not.</summary>
    public string PortableModeText => _portable.Status.ModeText;

    public string PortableModeDetail => _portable.Status.Reason;

    /// <summary>Portable mode leaves the registry alone, so the Run-value toggle is unavailable.</summary>
    public bool IsStartupEditable => _portable.AllowsStartupRegistration;

    public string StartupBlockedNote => _portable.StartupBlockedReason;
    public string LogFilePath => Path.Combine(AppInfo.LogFolder, $"app-{DateTime.Now:yyyyMMdd}.log");

    /// <summary>V8-19: Windows has no supported pin-to-taskbar API; the card gives the manual step.</summary>
    public string PinToTaskbarText =>
        "Windows has no supported API for pinning a running app. Open the Start menu, right-click " +
        "FPM and choose Pin to taskbar, or right-click its running taskbar icon and choose Pin to taskbar. " +
        "FPM does not edit the taskbar layout or simulate clicks.";
    public string RunValueText => $@"HKCU\{AppInfo.RunKeyPath} → {AppInfo.RunValueName}";

    public bool StartWithWindows
    {
        get => _appStartup.IsEnabled();
        set
        {
            if (StartWithWindows == value)
            {
                return;
            }

            OperationResult result = _appStartup.SetEnabled(value, _settings.Current.ShowFloatingToolbar);
            _settings.Current.StartWithWindows = value;
            _settings.Save();

            OnPropertyChanged();
            StatusMessage = result.Message;
            _logger.Info($"Start with Windows set to {value}: {result.Message}");
        }
    }

    /// <summary>§4: the reversible Boost temp-file behaviour, shown as plain-language options.</summary>
    public IReadOnlyList<string> TempConsentOptions { get; } = new[]
    {
        TempConsentPolicy.Label(TempConsentChoice.Ask),
        TempConsentPolicy.Label(TempConsentChoice.SafeOnly),
        TempConsentPolicy.Label(TempConsentChoice.Never),
    };

    public string SelectedTempConsent
    {
        get => TempConsentPolicy.Label(_settings.Current.BoostTempConsent);
        set
        {
            int index = TempConsentOptions.ToList().IndexOf(value);

            if (index < 0)
            {
                return;
            }

            var choice = (TempConsentChoice)index;

            if (_settings.Current.BoostTempConsent == choice)
            {
                return;
            }

            _settings.Current.BoostTempConsent = choice;
            _settings.Save();
            OnPropertyChanged();
            _logger.Info($"Boost temp-file behaviour set to: {TempConsentPolicy.Label(choice)}.");
        }
    }

    /// <summary>SH-07: reopen the last page on launch.</summary>
    public bool RememberLastPage
    {
        get => _settings.Current.RememberLastPage;
        set
        {
            if (_settings.Current.RememberLastPage == value)
            {
                return;
            }

            _settings.Current.RememberLastPage = value;
            _settings.Save();
            OnPropertyChanged();
        }
    }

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
            StatusMessage = value ? "Smart Boost enabled." : "Smart Boost disabled.";
        }
    }

    public double SmartBoostThreshold
    {
        get => _settings.Current.SmartBoostThresholdPercent;
        set
        {
            int threshold = (int)Math.Clamp(Math.Round(value), 50, 95);

            if (_settings.Current.SmartBoostThresholdPercent == threshold)
            {
                return;
            }

            _settings.Current.SmartBoostThresholdPercent = threshold;
            _settings.Save();
            OnPropertyChanged();
            OnPropertyChanged(nameof(SmartBoostThresholdText));
        }
    }

    public string SmartBoostThresholdText => $"Trim memory automatically above {_settings.Current.SmartBoostThresholdPercent}%";

    /// <summary>True for the dark palette; the switch writes the same setting the shell uses.</summary>
    public bool IsDark
    {
        get => _theme.Current == ThemeOption.Dark;
        set
        {
            ThemeOption option = value ? ThemeOption.Dark : ThemeOption.Light;
            _theme.Apply(option);
            _settings.Current.Theme = option;
            _settings.Save();
            OnPropertyChanged();
            OnPropertyChanged(nameof(ThemeLabel));
        }
    }

    public string ThemeLabel => IsDark ? "Dark" : "Light";

    /// <summary>Shows the startup splash; --no-splash overrides it for a single launch.</summary>
    public bool ShowSplash
    {
        get => _settings.Current.ShowSplash;
        set
        {
            if (_settings.Current.ShowSplash == value)
            {
                return;
            }

            _settings.Current.ShowSplash = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "Splash screen enabled." : "Splash screen disabled.";
        }
    }

    /// <summary>W3: closing the main window hides it while the toolbar keeps running.</summary>
    public bool CloseToTray
    {
        get => _settings.Current.CloseToTray;
        set
        {
            if (_settings.Current.CloseToTray == value)
            {
                return;
            }

            _settings.Current.CloseToTray = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Closing the window keeps FPM in the tray while the toolbar runs."
                : "Closing the window exits FPM.";
        }
    }

    /// <summary>W2: follow the main window to the active virtual desktop (off by default).</summary>
    public bool MainWindowFollowDesktops
    {
        get => _settings.Current.MainWindowFollowDesktops;
        set
        {
            if (_settings.Current.MainWindowFollowDesktops == value)
            {
                return;
            }

            _settings.Current.MainWindowFollowDesktops = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "The main window follows you across virtual desktops." : "The main window stays on its desktop.";
        }
    }

    /// <summary>W2: keep the floating toolbar on the active virtual desktop (on by default).</summary>
    public bool ToolbarFollowDesktops
    {
        get => _settings.Current.ToolbarFollowDesktops;
        set
        {
            if (_settings.Current.ToolbarFollowDesktops == value)
            {
                return;
            }

            _settings.Current.ToolbarFollowDesktops = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "The toolbar follows you across virtual desktops." : "The toolbar stays on its desktop.";
        }
    }

    /// <summary>App setting read by the motion policy: keeps fades, drops slides/scales/springs.</summary>
    public bool ReduceMotion
    {
        get => _settings.Current.ReduceMotion;
        set
        {
            if (_settings.Current.ReduceMotion == value)
            {
                return;
            }

            _settings.Current.ReduceMotion = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "Reduced motion: fades only." : "Full motion enabled.";
        }
    }

    /// <summary>V8-21c3: Compact spacing density for dense lists and smaller viewports.</summary>
    public bool CompactDensity
    {
        get => _settings.Current.Density == UiDensity.Compact;
        set
        {
            UiDensity next = value ? UiDensity.Compact : UiDensity.Standard;
            if (_settings.Current.Density == next)
            {
                return;
            }

            _settings.Current.Density = next;
            _settings.Save();
            _theme.ApplyDensity(next);
            OnPropertyChanged();
            StatusMessage = value ? "Compact density enabled." : "Standard density enabled.";
        }
    }

    public string QuarantinePolicyText =>
        $"Keeps quarantined files for {_settings.Current.QuarantineRetentionDays} day(s), at most " +
        $"{ByteFormatter.Format(_settings.Current.QuarantineMaxBytes)}. The policy is applied before a " +
        "quarantined cleanup and when you empty the quarantine from Storage.";

    private void SetQuarantineRetention(string? days)
    {
        if (!int.TryParse(days, out int value))
        {
            return;
        }

        value = Math.Clamp(value, 1, 365);
        _settings.Current.QuarantineRetentionDays = value;
        _settings.Save();
        OnPropertyChanged(nameof(QuarantinePolicyText));
        StatusMessage = $"Quarantine retention set to {value} day(s).";
    }

    private void SetQuarantineMaxSize(string? gigabytes)
    {
        if (!long.TryParse(gigabytes, out long value))
        {
            return;
        }

        value = Math.Clamp(value, 1, 100);
        _settings.Current.QuarantineMaxBytes = value * 1024L * 1024 * 1024;
        _settings.Save();
        OnPropertyChanged(nameof(QuarantinePolicyText));
        StatusMessage = $"Quarantine size limit set to {value} GB.";
    }

    private void AddWhitelistPath()
    {
        string input = Environment.ExpandEnvironmentVariables(WhitelistPathInput.Trim());

        if (string.IsNullOrWhiteSpace(input))
        {
            StatusMessage = "Enter a folder or file to protect.";
            return;
        }

        string full;

        try
        {
            full = Path.GetFullPath(input);
        }
        catch (Exception ex)
        {
            StatusMessage = "That path is not valid: " + ex.Message;
            return;
        }

        if (!Directory.Exists(full) && !File.Exists(full))
        {
            StatusMessage = "Choose an existing folder or file. Nothing was added.";
            return;
        }

        _whitelist.Add(full);
        WhitelistPathInput = string.Empty;
        RefreshWhitelist();
        StatusMessage = "Protected from scanning and deletion: " + full;
        _logger.Info("Whitelist entry added: " + full);
    }

    private void RemoveWhitelistPath()
    {
        if (SelectedWhitelistEntry is not { } entry)
        {
            return;
        }

        bool removed = _whitelist.Remove(entry);
        RefreshWhitelist();
        StatusMessage = removed
            ? "Removed from the whitelist: " + entry
            : "That entry was not found in the whitelist.";
    }

    private void ReloadWhitelist()
    {
        _whitelist.Reload();
        RefreshWhitelist();
        StatusMessage = "Whitelist reloaded from disk.";
    }

    private void RefreshWhitelist()
    {
        WhitelistEntries.Clear();

        foreach (string entry in _whitelist.GetEntries())
        {
            WhitelistEntries.Add(entry);
        }

        WhitelistCountText = WhitelistEntries.Count switch
        {
            0 => "No protected paths yet.",
            1 => "1 protected path. It is never scanned or deleted.",
            _ => $"{WhitelistEntries.Count} protected paths. They are never scanned or deleted."
        };

        SelectedWhitelistEntry = null;
        RemoveWhitelistCommand.NotifyCanExecuteChanged();
    }

    public string Language
    {
        get => _settings.Current.Language;
        set
        {
            if (_settings.Current.Language == value)
            {
                return;
            }

            _settings.Current.Language = value;
            _settings.Save();
            bool rightToLeft = _languageSwitch?.Apply(value) == true;
            OnPropertyChanged();
            StatusMessage = rightToLeft
                ? "Language set to Urdu (اردو)."
                : "Language set to English.";
        }
    }

    public bool UsageTrackingEnabled
    {
        get => _settings.Current.UsageTrackingEnabled;
        set
        {
            if (_settings.Current.UsageTrackingEnabled == value)
            {
                return;
            }

            _settings.Current.UsageTrackingEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "Local usage tracking enabled." : "Local usage tracking disabled.";
        }
    }

    public async Task RunReadinessCheckAsync()
    {
        if (_readinessService is null)
        {
            ReadinessSummary = "Readiness service is not available.";
            return;
        }

        IsRunningReadinessCheck = true;
        ReadinessSummary = "Evaluating FPM subsystem readiness and storage headroom...";

        try
        {
            MaintenanceReadinessResult result = await _readinessService.CheckReadinessAsync();
            ReadinessChecks.Clear();
            foreach (ReadinessCheckItem item in result.Checks)
            {
                ReadinessChecks.Add(item);
            }

            HasReadinessResult = true;
            ReadinessSummary = result.Summary;
            StatusMessage = result.Summary;
        }
        catch (Exception ex)
        {
            ReadinessSummary = $"Readiness check failed: {ex.Message}";
            _logger.Error("Readiness check failed.", ex);
        }
        finally
        {
            IsRunningReadinessCheck = false;
        }
    }

    protected override void OnBusyChanged()
    {
        RunReadinessCheckCommand.NotifyCanExecuteChanged();
    }

    private void OpenLogFolder()
    {
        Directory.CreateDirectory(AppInfo.LogFolder);
        OpenFolder(AppInfo.LogFolder);
    }

    private void OpenFolder(string path)
    {
        try
        {
            _launcher.OpenFolder(path);
        }
        catch (Exception ex)
        {
            StatusMessage = ex.Message;
        }
    }
}
