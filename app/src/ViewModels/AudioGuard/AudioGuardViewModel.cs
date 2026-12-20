// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Audio;
using PCManager.Core.Models;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;
using PCManager.Services.Audio;

namespace PCManager.ViewModels;

/// <summary>
/// V9-12 Audio Guard page: honest state chip, default device, battery reading with a reason when
/// unavailable, rules with per-rule toggle and Test now, mode/restore options, history with undo,
/// and the opt-in settings (auto-start, notifications, pause, hotkey, safe-volume cap).
/// </summary>
public sealed partial class AudioGuardViewModel : ViewModelBase
{
    private const string NoEventText = "No event yet this session.";

    private readonly IAudioGuardRuntime _runtime;
    private readonly ISettingsService _settings;
    private readonly IDeviceWatcher _devices;
    private readonly IEarphoneBatteryReader _battery;
    private readonly IRuleCatalogService _catalog;
    private readonly IAudioGuardianProbe _guardian;
    private readonly ISessionController _sessions;
    private readonly ITrayNotificationService? _notifications;
    private readonly IAppLogger _logger;
    private readonly Func<DateTimeOffset> _clock;
    private DateTimeOffset _lastNotified;
    private string? _lastEvent;
    private bool _refreshing;
    private bool _loadingSettings;

    public AudioGuardViewModel(
        IAudioGuardRuntime runtime,
        ISettingsService settings,
        IDeviceWatcher devices,
        IEarphoneBatteryReader battery,
        IRuleCatalogService catalog,
        IAudioGuardianProbe guardian,
        ISessionController sessions,
        IAppLogger logger,
        ITrayNotificationService? notifications = null,
        Func<DateTimeOffset>? clock = null)
    {
        _runtime = runtime ?? throw new ArgumentNullException(nameof(runtime));
        _settings = settings ?? throw new ArgumentNullException(nameof(settings));
        _devices = devices ?? throw new ArgumentNullException(nameof(devices));
        _battery = battery ?? throw new ArgumentNullException(nameof(battery));
        _catalog = catalog ?? throw new ArgumentNullException(nameof(catalog));
        _guardian = guardian ?? throw new ArgumentNullException(nameof(guardian));
        _sessions = sessions ?? throw new ArgumentNullException(nameof(sessions));
        _logger = logger ?? throw new ArgumentNullException(nameof(logger));
        _notifications = notifications;
        _clock = clock ?? (() => DateTimeOffset.Now);

        RefreshCommand = new RelayCommand(Refresh);
        Pause15Command = new RelayCommand(() => PauseFor(TimeSpan.FromMinutes(15), "Paused for 15 minutes."));
        Pause60Command = new RelayCommand(() => PauseFor(TimeSpan.FromHours(1), "Paused for 1 hour."));
        PauseUntilRestartCommand = new RelayCommand(PauseUntilRestart);
        ResumeCommand = new RelayCommand(Resume);
        MuteNowCommand = new RelayCommand(MuteNow);
        UnmuteNowCommand = new RelayCommand(UnmuteNow);
        UndoLastCommand = new RelayCommand(UndoLast, () => CanUndo);
        TestNowCommand = new RelayCommand<AudioGuardRuleRow>(TestNow);
        InitializeSettingsCommands();

        AudioGuardController controller = _runtime.Controller;
        controller.StateChanged += OnStateChanged;
        controller.EventRaised += OnEventRaised;
        controller.WarningRaised += OnWarningRaised;
        _runtime.Changed += OnRuntimeChanged;
    }

    public ObservableCollection<AudioGuardRuleRow> Rules { get; } = new();

    public ObservableCollection<AudioGuardSessionRow> Sessions { get; } = new();

    public ObservableCollection<AudioGuardHistoryRow> History { get; } = new();

    public ObservableCollection<AudioGuardHistoryRow> VisibleHistory { get; } = new();

    public IReadOnlyList<string> HistoryFilters { get; } = new[] { "All", "Mute", "Restore", "Event" };

    public IReadOnlyList<string> RestoreDelayOptions { get; } = new[] { "0", "3", "5", "10" };

    public IReadOnlyList<string> SafeVolumeCapOptions { get; } = new[] { "30", "40", "50", "60" };

    public RelayCommand RefreshCommand { get; }
    public RelayCommand Pause15Command { get; }
    public RelayCommand Pause60Command { get; }
    public RelayCommand PauseUntilRestartCommand { get; }
    public RelayCommand ResumeCommand { get; }
    public RelayCommand MuteNowCommand { get; }
    public RelayCommand UnmuteNowCommand { get; }
    public RelayCommand UndoLastCommand { get; }
    public RelayCommand<AudioGuardRuleRow> TestNowCommand { get; }

    /// <summary>Raised when the hotkey settings changed, so the app re-registers the chord.</summary>
    public event Action? HotkeySettingsChanged;

    [ObservableProperty]
    private string _stateKey = "Off";

    [ObservableProperty]
    private string _stateText = "Off";

    [ObservableProperty]
    private string _stateDetail = "Audio Guard is off. Choose Settings → Features to turn it on.";

    [ObservableProperty]
    private bool _isFeatureOn;

    [ObservableProperty]
    private bool _canAct;

    [ObservableProperty]
    private bool _isPaused;

    [ObservableProperty]
    private string _pauseStatusText = string.Empty;

    [ObservableProperty]
    private string _defaultDeviceText = "Unavailable — Audio Guard is off.";

    [ObservableProperty]
    private string _connectionText = "Unavailable — Audio Guard is off.";

    [ObservableProperty]
    private string _lastEventText = NoEventText;

    [ObservableProperty]
    private bool _hasCoexistenceWarning;

    [ObservableProperty]
    private string _coexistenceWarningText = "Another audio guard is running";

    [ObservableProperty]
    private bool _hasBattery;

    [ObservableProperty]
    private string _batterySummary = "Unavailable";

    [ObservableProperty]
    private string _batteryPartsText = string.Empty;

    [ObservableProperty]
    private string _batteryUnavailableText = "Unavailable — no Bluetooth earphone is connected.";

    [ObservableProperty]
    private bool _canUndo;

    [ObservableProperty]
    private bool _hasHistory;

    [ObservableProperty]
    private bool _isWholeSystemMode = true;

    [ObservableProperty]
    private bool _isPerAppMode;

    [ObservableProperty]
    private string _modeText = "Whole system";

    private string _selectedHistoryFilter = "All";

    public string SelectedHistoryFilter
    {
        get => _selectedHistoryFilter;
        set
        {
            if (SetProperty(ref _selectedHistoryFilter, value))
            {
                ApplyHistoryFilter();
            }
        }
    }

    public override Task LoadAsync()
    {
        Refresh();
        return Task.CompletedTask;
    }

    private void ApplyHistoryFilter()
    {
        VisibleHistory.Clear();
        foreach (AudioGuardHistoryRow row in History)
        {
            bool show = SelectedHistoryFilter switch
            {
                "Mute" => row.Kind == "Mute",
                "Restore" => row.Kind == "Restore",
                "Event" => row.Kind == "Event",
                _ => true,
            };
            if (show)
            {
                VisibleHistory.Add(row);
            }
        }

        HasHistory = VisibleHistory.Count > 0;
    }

    private void Record(string kind, string text)
    {
        History.Insert(0, new AudioGuardHistoryRow(kind, text, _clock().ToLocalTime().ToString("HH:mm:ss")));
        ApplyHistoryFilter();
    }

    private void OnStateChanged(AudioGuardState state)
    {
        if (_runtime.IsEnabled)
        {
            NotifyOnce($"Audio Guard state: {StateLabel(state)}.");
        }

        Post(() =>
        {
            if (!_runtime.IsEnabled)
            {
                return;
            }

            Record("Event", $"State: {StateLabel(state)}");
            Refresh();
        });
    }

    private void OnEventRaised(string text)
    {
        if (string.IsNullOrWhiteSpace(text))
        {
            return;
        }

        _lastEvent = text;
        NotifyOnce(text);
        Post(() =>
        {
            Record(ClassifyEvent(text), text);
            LastEventText = text;
            Refresh();
        });
    }

    private void OnWarningRaised(string text)
    {
        if (string.IsNullOrWhiteSpace(text))
        {
            return;
        }

        _lastEvent = text;
        Post(() =>
        {
            Record("Event", text);
            LastEventText = text;
            Refresh();
        });
    }

    private void OnRuntimeChanged()
    {
        Post(Refresh);
    }

    private void NotifyOnce(string message)
    {
        if (_notifications is null || !_settings.Current.AudioGuardNotificationsEnabled)
        {
            return;
        }

        DateTimeOffset now = _clock();
        if (_lastNotified != default && now - _lastNotified < TimeSpan.FromSeconds(60))
        {
            return;
        }

        _lastNotified = now;
        try
        {
            _notifications.Notify(NotificationKind.AudioGuard, "Audio Guard", message);
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard notification failed: {ex.Message}");
        }
    }

    private void Post(Action action)
    {
        System.Windows.Threading.Dispatcher? dispatcher = System.Windows.Application.Current?.Dispatcher;
        if (dispatcher is null || dispatcher.CheckAccess())
        {
            RunSafe(action);
            return;
        }

        _ = dispatcher.BeginInvoke(new Action(() => RunSafe(action)));
    }

    private void RunSafe(Action action)
    {
        try
        {
            action();
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard UI update failed: {ex.Message}");
        }
    }

    private static string StateLabel(AudioGuardState state) => state switch
    {
        AudioGuardState.Watching => "Watching",
        AudioGuardState.MutedByFpm => "Muted by FPM",
        AudioGuardState.Paused => "Paused",
        _ => "Off",
    };

    private static string ClassifyEvent(string text)
    {
        if (text.Contains("restore", StringComparison.OrdinalIgnoreCase) ||
            text.Contains("reconnect", StringComparison.OrdinalIgnoreCase))
        {
            return "Restore";
        }

        if (text.Contains("mute", StringComparison.OrdinalIgnoreCase) &&
            !text.Contains("Skipped", StringComparison.OrdinalIgnoreCase))
        {
            return "Mute";
        }

        return "Event";
    }
}
