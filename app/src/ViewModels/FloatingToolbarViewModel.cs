// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Threading;
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Formatting;
using PCManager.Core.Boost;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Boost;

namespace PCManager.ViewModels;

/// <summary>
/// The always-on-top pill: live memory load, live network download/upload throughput,
/// one-click Boost, screenshot, notepad, calculator, task manager and collapsible tool drawer.
/// </summary>
public sealed partial class FloatingToolbarViewModel : ObservableObject, IDisposable
{
    private readonly IPcBoostService _boost;
    private readonly BoostCoordinator _boostCoordinator;
    private readonly IToolboxService _toolbox;
    private readonly INetworkThroughputService _network;
    private readonly IToolboxLayoutService _layout;
    private readonly IAiToolWindowService _aiTools;
    private readonly IFocusTimerService _focus;
    private readonly ISettingsService _settings;
    private readonly ITempFileCleaner _tempCleaner;
    private readonly IFloatingToolbarHost? _toolbarHost;
    private readonly ToolboxViewModel? _toolboxPage;
    private readonly INavigationService? _navigation;
    private readonly DispatcherTimer _timer;

    public FloatingToolbarViewModel(
        IPcBoostService boost,
        BoostCoordinator boostCoordinator,
        IToolboxService toolbox,
        INetworkThroughputService network,
        BatteryStatusViewModel battery,
        TemperatureStatusViewModel temperature,
        IToolboxLayoutService layout,
        IAiToolWindowService aiTools,
        IFocusTimerService focus,
        ISettingsService settings,
        ITempFileCleaner tempCleaner,
        IFloatingToolbarHost? toolbarHost = null,
        ToolboxViewModel? toolboxPage = null,
        INavigationService? navigation = null)
    {
        _boost = boost;
        _boostCoordinator = boostCoordinator;
        _toolbox = toolbox;
        _network = network;
        _layout = layout;
        _aiTools = aiTools;
        _focus = focus;
        _settings = settings;
        _tempCleaner = tempCleaner;
        _toolbarHost = toolbarHost;
        _toolboxPage = toolboxPage;
        _navigation = navigation;
        Battery = battery;
        Temperature = temperature;

        // §4: the toolbar has no room for the inline question, so an undecided consent hands the
        // request to the Home card instead of deleting anything unseen.
        BoostCommand = new AsyncRelayCommand(BoostAsync);
        PrimaryBoostCommand = new RelayCommand(() =>
        {
            if (_boostCoordinator.IsBusy)
            {
                _boostCoordinator.Cancel();
                return;
            }

            BoostCommand.Execute(null);
        });
        CancelBoostCommand = new RelayCommand(
            () => _boostCoordinator.Cancel(),
            () => _boostCoordinator.IsBusy);
        ScreenshotCommand = new AsyncRelayCommand(() => RunToolAsync("screenshot"));
        NotepadCommand = new AsyncRelayCommand(() => RunToolAsync("notepad"));
        CalculatorCommand = new AsyncRelayCommand(() => RunToolAsync("calculator"));
        TaskManagerCommand = new AsyncRelayCommand(() => RunToolAsync("taskmgr"));
        ToggleDrawerCommand = new RelayCommand(() => IsDrawerOpen = !IsDrawerOpen);
        OpenFpmCommand = new RelayCommand(OpenFpm);
        OpenToolbarEditorCommand = new RelayCommand(OpenToolbarEditor);
        HideToolbarCommand = new RelayCommand(HideToolbar);
        LaunchLayoutToolCommand = new AsyncRelayCommand<string>(async id =>
        {
            if (string.Equals(id, "tool_quick_links", StringComparison.OrdinalIgnoreCase))
            {
                await RunToolAsync("quick-links");
            }
            else if (!string.IsNullOrEmpty(id))
            {
                string toolId = id.StartsWith("tool_", StringComparison.OrdinalIgnoreCase)
                    ? id["tool_".Length..].Replace('_', '-')
                    : id;
                await RunToolAsync(toolId);
            }
        });
        LaunchPinnedToolCommand = new AsyncRelayCommand<ToolboxTool>(async tool =>
        {
            if (tool is null)
            {
                return;
            }

            if (tool.LaunchKind is AiToolLaunchKind.LocalWindow or AiToolLaunchKind.CircleToAct)
            {
                _aiTools.Open(tool.Id);
                return;
            }

            await RunToolAsync(tool.Id);
        });
        FocusTimerCommand = new RelayCommand(ToggleFocusTimer);
        _layout.Changed += OnLayoutChanged;
        _toolbox.Changed += OnToolboxChanged;
        _focus.Changed += OnFocusChanged;
        RefreshLayout();
        RefreshPinnedTools();

        _boostCoordinator.Changed += OnBoostChanged;
        Refresh();

        _timer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
        _timer.Tick += (_, _) => Refresh();
        _timer.Start();
    }

    /// <summary>Shared battery reading (T1), rendered by BatteryTile in the toolbar row.</summary>
    public BatteryStatusViewModel Battery { get; }

    /// <summary>Shared temperature reading (T2), rendered compactly in the toolbar row.</summary>
    public TemperatureStatusViewModel Temperature { get; }

    public AsyncRelayCommand BoostCommand { get; }

    /// <summary>§7.2: pressing the toolbar Boost again cancels the run.</summary>
    public RelayCommand PrimaryBoostCommand { get; }
    public RelayCommand CancelBoostCommand { get; }
    public AsyncRelayCommand ScreenshotCommand { get; }
    public AsyncRelayCommand NotepadCommand { get; }
    public AsyncRelayCommand CalculatorCommand { get; }
    public AsyncRelayCommand TaskManagerCommand { get; }
    public RelayCommand ToggleDrawerCommand { get; }
    public RelayCommand OpenFpmCommand { get; }
    public RelayCommand OpenToolbarEditorCommand { get; }
    public RelayCommand HideToolbarCommand { get; }
    public AsyncRelayCommand<string> LaunchLayoutToolCommand { get; }
    public AsyncRelayCommand<ToolboxTool> LaunchPinnedToolCommand { get; }
    public RelayCommand FocusTimerCommand { get; }
    public ObservableCollection<ToolboxLayoutEntry> ToolbarLayout { get; } = new();
    public ObservableCollection<ToolboxTool> PinnedTools { get; } = new();

    [ObservableProperty]
    private string _focusTimerText = "Focus";

    [ObservableProperty]
    private bool _focusTimerRunning;
    public bool RamEnabled => IsLayoutEnabled("metric_ram");
    public bool BatteryEnabled => IsLayoutEnabled("metric_battery");
    public bool TemperatureEnabled => IsLayoutEnabled("metric_temperature");
    public bool BoostEnabled => IsLayoutEnabled("action_boost");
    public bool ScreenshotEnabled => IsLayoutEnabled("tool_screenshot");
    public bool NotepadEnabled => IsLayoutEnabled("tool_notepad");
    public bool CalculatorEnabled => IsLayoutEnabled("tool_calculator");
    public bool TaskManagerEnabled => IsLayoutEnabled("tool_taskmgr");
    public bool QuickLinksEnabled => IsLayoutEnabled("tool_quick_links");

    private bool IsLayoutEnabled(string id) =>
        _layout.Layout.Any(entry =>
            string.Equals(entry.Id, id, StringComparison.OrdinalIgnoreCase) &&
            entry.Enabled);

    private void OnLayoutChanged(object? sender, EventArgs e)
    {
        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(RefreshLayout);
            return;
        }

        RefreshLayout();
    }

    private void RefreshLayout()
    {
        ToolbarLayout.Clear();
        foreach (ToolboxLayoutEntry entry in _layout.Layout)
        {
            ToolbarLayout.Add(entry);
        }

        OnPropertyChanged(nameof(RamEnabled));
        OnPropertyChanged(nameof(BatteryEnabled));
        OnPropertyChanged(nameof(TemperatureEnabled));
        OnPropertyChanged(nameof(BoostEnabled));
        OnPropertyChanged(nameof(ScreenshotEnabled));
        OnPropertyChanged(nameof(NotepadEnabled));
        OnPropertyChanged(nameof(CalculatorEnabled));
        OnPropertyChanged(nameof(TaskManagerEnabled));
        OnPropertyChanged(nameof(QuickLinksEnabled));
    }

    private void OnToolboxChanged(object? sender, EventArgs e)
    {
        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(RefreshPinnedTools);
            return;
        }

        RefreshPinnedTools();
    }

    private void RefreshPinnedTools()
    {
        PinnedTools.Clear();
        foreach (ToolboxTool tool in _toolbox.GetTools())
        {
            if (!_settings.Current.PinnedAiToolIds.Contains(tool.Id, StringComparer.OrdinalIgnoreCase) ||
                _settings.Current.HiddenAiToolIds.Contains(tool.Id, StringComparer.OrdinalIgnoreCase))
            {
                continue;
            }

            PinnedTools.Add(tool);
        }

        OnPropertyChanged(nameof(HasPinnedTools));
    }

    public bool HasPinnedTools => PinnedTools.Count > 0;

    private void ToggleFocusTimer()
    {
        FocusTimerSnapshot snapshot = _focus.Snapshot;
        if (snapshot.IsRunning)
        {
            _focus.TogglePause();
        }
        else if (!snapshot.IsComplete && snapshot.Remaining < TimeSpan.FromMinutes(snapshot.TotalMinutes))
        {
            _focus.TogglePause();
        }
        else
        {
            _focus.Start(25);
        }
    }

    private void OnFocusChanged(object? sender, EventArgs e)
    {
        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(RefreshFocusTimer);
            return;
        }

        RefreshFocusTimer();
    }

    private void RefreshFocusTimer()
    {
        FocusTimerSnapshot snapshot = _focus.Snapshot;
        FocusTimerRunning = snapshot.IsRunning;
        FocusTimerText = snapshot.IsRunning || snapshot.IsComplete || snapshot.Remaining < TimeSpan.FromMinutes(snapshot.TotalMinutes)
            ? $"Focus {snapshot.Remaining.Minutes:00}:{snapshot.Remaining.Seconds:00}"
            : "Focus";
    }

    [ObservableProperty]
    private string _loadText = "-";

    [ObservableProperty]
    private double _loadPercent;

    [ObservableProperty]
    private string _toolbarTooltip = "Memory and network readings";

    [ObservableProperty]
    private string _freeText = string.Empty;

    [ObservableProperty]
    private string _downloadSpeedText = "↓ 0 KB/s";

    [ObservableProperty]
    private string _uploadSpeedText = "↑ 0 KB/s";

    [ObservableProperty]
    private string _networkTooltip = "Network throughput";

    [ObservableProperty]
    private bool _isDrawerOpen;

    // Shared Boost state, rendered by BoostAnimationHost at compact scale (W5).
    public BoostPhase BoostPhase => _boostCoordinator.Phase;

    public MotionLevel BoostMotionLevel =>
        _settings.Current.ReduceMotion ? MotionLevel.Reduced : MotionLevel.Full;

    public bool BoostWasCancelled => _boostCoordinator.WasCancelled;

    public double BoostProgress => double.NaN;

    public string BoostHeadline => _boostCoordinator.Headline;

    public string BoostResultText => _boostCoordinator.ResultText;

    public long BoostFreedBytes => _boostCoordinator.TempFreedBytes;

    private void Refresh()
    {
        try
        {
            ApplySnapshot(_boost.GetMemorySnapshot());
        }
        catch (Exception)
        {
            LoadText = "-";
            LoadPercent = 0;
        }

        try
        {
            _network.Refresh();
            NetworkThroughputSnapshot net = _network.GetCurrentThroughput();
            DownloadSpeedText = $"↓ {net.FormattedDownloadSpeed}";
            UploadSpeedText = $"↑ {net.FormattedUploadSpeed}";
            NetworkTooltip = $"Adapter: {net.ActiveAdapterName}\nDownload: {net.FormattedDownloadSpeed}\nUpload: {net.FormattedUploadSpeed}";
            ToolbarTooltip = $"Memory: {LoadText} ({FreeText})\nUpload: {net.FormattedUploadSpeed}\nDownload: {net.FormattedDownloadSpeed}\nAdapter: {net.ActiveAdapterName}\nUpdated: {DateTime.Now:HH:mm:ss}";
        }
        catch (Exception)
        {
            DownloadSpeedText = "↓ 0 KB/s";
            UploadSpeedText = "↑ 0 KB/s";
            ToolbarTooltip = $"Memory: {LoadText} ({FreeText})\nUpload: 0 KB/s\nDownload: 0 KB/s\nUpdated: {DateTime.Now:HH:mm:ss}";
        }
    }

    private void OnBoostChanged(object? sender, EventArgs e)
    {
        void Apply()
        {
            if (_boostCoordinator.LastResult is { } trim)
            {
                ApplySnapshot(trim.After);
            }

            OnPropertyChanged(nameof(BoostPhase));
            OnPropertyChanged(nameof(BoostHeadline));
            OnPropertyChanged(nameof(BoostResultText));
            OnPropertyChanged(nameof(BoostFreedBytes));
            CancelBoostCommand.NotifyCanExecuteChanged();
        }

        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(Apply);
            return;
        }

        Apply();
    }

    /// <summary>Raised when a Boost needs the inline consent question on Home.</summary>
    public event EventHandler? TempConsentRequired;

    private async Task BoostAsync()
    {
        TempConsentChoice consent = _settings.Current.BoostTempConsent;
        long reclaimable = consent == TempConsentChoice.Ask ? SafeReclaimableBytes() : 0;
        TempConsentDecision plan = TempConsentPolicy.Plan(consent, reclaimable);

        if (plan.Ask)
        {
            TempConsentRequired?.Invoke(this, EventArgs.Empty);
            return;
        }

        await _boostCoordinator.RunAsync(BoostTrigger.Manual, plan.AllowTemp);
    }

    private long SafeReclaimableBytes()
    {
        try
        {
            return _tempCleaner.GetReclaimableBytes();
        }
        catch
        {
            return 0;
        }
    }

    private Task RunToolAsync(string toolId) => _toolbox.LaunchAsync(toolId);

    private void OpenFpm()
    {
        if (_toolbarHost is not null)
        {
            // The host shows the shell, or hands off to the full UI in toolbar-only mode.
            _toolbarHost.OpenMainWindow();
            return;
        }

        Window? mainWindow = Application.Current?.MainWindow;
        if (mainWindow is null) return;

        mainWindow.Show();
        if (mainWindow.WindowState == WindowState.Minimized)
        {
            mainWindow.WindowState = WindowState.Normal;
        }
        mainWindow.Activate();
    }

    private void OpenToolbarEditor()
    {
        OpenFpm();
        _navigation?.Navigate(PageKeys.Toolbox);
        if (_toolboxPage is not null)
        {
            _toolboxPage.IsToolbarEditorOpen = true;
        }
        IsDrawerOpen = false;
    }

    private void HideToolbar()
    {
        _settings.Current.ShowFloatingToolbar = false;
        _settings.Save();
        _toolbarHost?.Hide();
        IsDrawerOpen = false;
    }

    private void ApplySnapshot(MemorySnapshot snapshot)
    {
        LoadText = $"{snapshot.LoadPercent:0}%";
        LoadPercent = snapshot.LoadPercent;
        FreeText = $"{ByteFormatter.Format((long)snapshot.AvailableBytes)} free";
    }

    public void Dispose()
    {
        _timer.Stop();
        _boostCoordinator.Changed -= OnBoostChanged;
        _layout.Changed -= OnLayoutChanged;
        _toolbox.Changed -= OnToolboxChanged;
        _focus.Changed -= OnFocusChanged;
    }
}
