// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.Windows.Threading;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Agents;
using PCManager.Core.Windows;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// V8-16 "Agent management · Preview": the edition-aware Sandbox card, the measured agent/IDE list
/// and the read-only footprint report. Everything on this page is refreshed from the services; there
/// are no sample rows, and an unavailable sandbox says why instead of offering a fake launch.
/// </summary>
public sealed partial class AgentsViewModel : ViewModelBase
{
    private readonly IAiToolDiscoveryService _discovery;
    private readonly ISandboxService _sandboxService;
    private readonly ISettingsService _settings;
    private readonly IUserConfirmationService _confirmation;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;
    private readonly DispatcherTimer _timer;
    private AgentFootprintReport _footprint = new();

    public AgentsViewModel(
        IAiToolDiscoveryService discovery,
        ISandboxService sandbox,
        ISettingsService settings,
        IUserConfirmationService confirmation,
        IToolLauncher launcher,
        IAppLogger logger)
    {
        _discovery = discovery;
        _sandboxService = sandbox;
        _settings = settings;
        _confirmation = confirmation;
        _launcher = launcher;
        _logger = logger;

        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        CreateSandboxCommand = new AsyncRelayCommand(CreateSandboxAsync, CanCreateSandbox);
        EnableSandboxCommand = new AsyncRelayCommand(EnableSandboxAsync, CanEnableSandbox);
        RunInSandboxCommand = new AsyncRelayCommand<AiAgentInfo>(RunInSandboxAsync, CanRunInSandbox);
        CleanCacheCommand = new RelayCommand<AiAgentInfo>(CleanCache, agent => agent?.CanCleanCache == true);
        ExportFootprintCommand = new AsyncRelayCommand(ExportFootprintAsync, () => HasFootprint);
        OpenWindowsFeaturesCommand = new RelayCommand(OpenWindowsFeatures);
        OpenSandboxFolderCommand = new RelayCommand(OpenSandboxFolder);

        _timer = new DispatcherTimer { Interval = TimeSpan.FromMinutes(10) };
        _timer.Tick += async (_, _) => await RefreshAsync();
        _timer.Start();
    }

    public ObservableCollection<AiAgentInfo> Agents { get; } = new();
    public ObservableCollection<AgentStartupFootprint> StartupEntries { get; } = new();
    public ObservableCollection<AgentStartupFootprint> ScheduledTasks { get; } = new();
    public ObservableCollection<AgentFolderFootprint> Folders { get; } = new();
    public ObservableCollection<AgentPortFootprint> Ports { get; } = new();
    public ObservableCollection<string> Notes { get; } = new();

    public IReadOnlyList<int> CacheBudgetOptions { get; } = new[] { 1, 2, 5, 10 };

    public AsyncRelayCommand RefreshCommand { get; }
    public AsyncRelayCommand CreateSandboxCommand { get; }
    public AsyncRelayCommand EnableSandboxCommand { get; }
    public AsyncRelayCommand<AiAgentInfo> RunInSandboxCommand { get; }
    public RelayCommand<AiAgentInfo> CleanCacheCommand { get; }
    public AsyncRelayCommand ExportFootprintCommand { get; }
    public RelayCommand OpenWindowsFeaturesCommand { get; }
    public RelayCommand OpenSandboxFolderCommand { get; }

    [ObservableProperty]
    private SandboxAvailability _sandbox = new(
        SandboxAvailabilityState.Unknown,
        "Not measured",
        false,
        "Windows Sandbox has not been measured yet.",
        "Refresh this page to check the edition and optional feature.");

    [ObservableProperty]
    private string _summaryText = "Measuring the installed agents and IDEs…";

    [ObservableProperty]
    private string _editionText = "Windows edition: not measured";

    [ObservableProperty]
    private string _footprintSummary = "No footprint has been measured yet.";

    [ObservableProperty]
    private string _cacheBudgetText = "Cache budget: not measured";

    [ObservableProperty]
    private bool _isOverCacheBudget;

    [ObservableProperty]
    private string _cacheAlertText = string.Empty;

    [ObservableProperty]
    private string _emptyText = "Measuring this PC…";

    private int _selectedCacheBudgetGb;

    public int SelectedCacheBudgetGb
    {
        get => _selectedCacheBudgetGb;
        set
        {
            if (!SetProperty(ref _selectedCacheBudgetGb, value) || value <= 0)
            {
                return;
            }

            _settings.Current.AgentCacheBudgetBytes = value * 1024L * 1024L * 1024L;
            _settings.Save();
            ApplyCacheBudget();
        }
    }

    public bool HasAgents => Agents.Count > 0;

    public bool IsEmpty => !HasAgents && !IsBusy;

    public bool HasFootprint => _footprint.MeasuredUtc != default;

    public bool IsSandboxAvailable => Sandbox.IsAvailable;

    public bool IsFeatureOff => Sandbox.State == SandboxAvailabilityState.FeatureOff;

    public string SandboxActionText => Sandbox.IsAvailable
        ? "Create sandbox and deploy"
        : "Windows Sandbox unavailable";

    public string SandboxOptionsText =>
        "Host folders read-only · networking off · clipboard off · vGPU off by default";

    public override Task LoadAsync() => RefreshAsync();

    partial void OnSandboxChanged(SandboxAvailability value)
    {
        OnPropertyChanged(nameof(IsSandboxAvailable));
        OnPropertyChanged(nameof(IsFeatureOff));
        OnPropertyChanged(nameof(SandboxActionText));
        CreateSandboxCommand?.NotifyCanExecuteChanged();
        EnableSandboxCommand?.NotifyCanExecuteChanged();
        RunInSandboxCommand?.NotifyCanExecuteChanged();
    }

    protected override void OnBusyChanged()
    {
        RefreshCommand.NotifyCanExecuteChanged();
        CreateSandboxCommand.NotifyCanExecuteChanged();
        EnableSandboxCommand.NotifyCanExecuteChanged();
        OnPropertyChanged(nameof(IsEmpty));
    }

    private async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        SummaryText = "Measuring agents, caches and startup footprint (read-only)…";
        StatusMessage = "Discovery is read-only; configuration files, tokens and chats are never read.";

        try
        {
            AgentDiscoveryResult result = await _discovery.DiscoverAsync(includeFootprint: true);
            Apply(result);
            StatusMessage = HasAgents
                ? $"Measured {Agents.Count} installed agent(s); {FootprintSummary}."
                : "No supported AI agent or IDE install was detected in the catalog's fixed locations.";
        }
        catch (Exception ex)
        {
            StatusMessage = "Agent discovery failed: " + ex.Message;
            SummaryText = "Agent discovery could not be completed.";
            EmptyText = "Discovery failed. Refresh to try again.";
            _logger.Error("Agent management refresh failed.", ex);
        }
        finally
        {
            IsBusy = false;
            OnPropertyChanged(nameof(HasAgents));
            OnPropertyChanged(nameof(IsEmpty));
        }
    }

    private bool CanCreateSandbox() =>
        !IsBusy && Sandbox.IsAvailable && Agents.Any(agent => agent.IsInstalled);

    private bool CanEnableSandbox() => !IsBusy && IsFeatureOff;

    private bool CanRunInSandbox(AiAgentInfo? agent) =>
        !IsBusy && Sandbox.IsAvailable && agent is { IsInstalled: true };

    private async Task CreateSandboxAsync()
    {
        AiAgentInfo? agent = Agents.FirstOrDefault(row => row.IsInstalled);

        if (agent is null)
        {
            StatusMessage = "Install a supported AI agent first; no sandbox was written.";
            return;
        }

        await DeployAsync(agent);
    }

    private async Task EnableSandboxAsync()
    {
        if (!IsFeatureOff)
        {
            return;
        }

        if (!_confirmation.Confirm(
                "Enable Windows Sandbox?",
                "FPM will ask Windows to enable the Containers-DisposableClientVM optional " +
                "feature with DISM. Windows will request administrator permission. The command " +
                "does not restart Windows; you must restart before the sandbox can run."))
        {
            StatusMessage = "Cancelled before enabling Windows Sandbox.";
            return;
        }

        IsBusy = true;
        StatusMessage = "Asking Windows to enable the Sandbox optional feature…";
        bool enabled = false;

        try
        {
            var outcome = await _sandboxService.EnableFeatureAsync();
            enabled = outcome.Success;
            StatusMessage = outcome.Cancelled
                ? "Administrator permission was declined; Windows Sandbox was not enabled."
                : outcome.Success
                    ? "Windows Sandbox was enabled. Restart Windows before using it."
                    : "Windows Sandbox could not be enabled: " + outcome.Message;
        }
        catch (Exception ex)
        {
            StatusMessage = "Windows Sandbox could not be enabled: " + ex.Message;
            _logger.Error("Windows Sandbox feature enable failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }

        if (enabled)
        {
            string message = StatusMessage;
            await RefreshAsync();
            StatusMessage = message;
        }
    }

    private async Task RunInSandboxAsync(AiAgentInfo? agent)
    {
        if (agent is not { IsInstalled: true })
        {
            return;
        }

        await DeployAsync(agent);
    }

    private async Task DeployAsync(AiAgentInfo agent)
    {
        if (!_confirmation.Confirm(
                "Create a Windows Sandbox for this agent?",
                $"FPM will write a .wsb for {agent.Name}, map its executable and data folders " +
                "read-only, keep networking, clipboard and vGPU off, then ask Windows to start the " +
                "sandbox. No agent configuration or token is read or copied."))
        {
            StatusMessage = "Cancelled before writing the sandbox configuration.";
            return;
        }

        IsBusy = true;

        try
        {
            SandboxDeploymentResult result = await _sandboxService.CreateAndDeployAsync(
                agent,
                new SandboxOptions(
                    ReadOnlyFolders: true,
                    Networking: false,
                    Clipboard: false,
                    VideoGpu: false));

            StatusMessage = result.Message;
        }
        catch (Exception ex)
        {
            StatusMessage = $"Sandbox deployment failed: {ex.Message}";
            _logger.Error("Agent sandbox deployment failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void CleanCache(AiAgentInfo? agent)
    {
        if (agent is not { CanCleanCache: true })
        {
            StatusMessage = "This app has no supported disposable cache row; its data is left untouched.";
            return;
        }

        string cachePath = AgentCatalog.Find(agent.Id)?.CacheRoots.FirstOrDefault() ?? string.Empty;
        FeatureWindows.Show(
            FeatureSurfaces.DeepCleanup,
            new AgentCacheCleanupRequest(agent.Name, agent.CacheRuleId, cachePath));

        StatusMessage = $"Opened Deep cleanup filtered to {agent.Name}. Nothing has been deleted; " +
                        "review and confirm there.";
    }
}
