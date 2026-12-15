// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.Windows.Threading;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>One running application with its own End command.</summary>
public sealed class RunningAppViewModel : ObservableObject
{
    private readonly Func<RunningAppViewModel, Task> _end;

    public RunningAppViewModel(ProcessInfo process, Func<RunningAppViewModel, Task> end)
    {
        Process = process;
        _end = end;
        EndCommand = new AsyncRelayCommand(() => _end(this));
    }

    public ProcessInfo Process { get; }
    public int ProcessId => Process.ProcessId;
    public string Name => Process.Name;
    public string PidText => $"PID {Process.ProcessId}";
    public string MemoryText => Process.MemoryText;
    public string CpuText => Process.CpuText;
    public AsyncRelayCommand EndCommand { get; }
}

/// <summary>
/// AP-01: the Apps hub. Each row routes to the dedicated page or Store; the old all-in-one
/// page's process, startup, installed-app and leftover surfaces now live on those pages.
/// </summary>
public sealed partial class AppsViewModel : ViewModelBase, IDisposable
{
    private const int MaxRows = 60;

    private readonly IProcessService _processes;
    private readonly INavigationService _navigation;
    private readonly IToolLauncher _launcher;
    private readonly ISettingsService _settings;
    private readonly IAppLogger _logger;
    private readonly DispatcherTimer _timer;
    private bool _refreshing;

    public AppsViewModel(
        IProcessService processes,
        INavigationService navigation,
        IToolLauncher launcher,
        ISettingsService settings,
        IAppLogger logger)
    {
        _processes = processes;
        _navigation = navigation;
        _launcher = launcher;
        _settings = settings;
        _logger = logger;

        RefreshCommand = new AsyncRelayCommand(LoadAsync, () => !IsBusy);
        OpenProcessCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Process));
        OpenDeepUninstallCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.DeepUninstall));
        OpenStoreCommand = new RelayCommand(OpenStore);
        OpenStartupCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Startup));
        OpenDebloatCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.Debloat));
        OpenAppUpdatesCommand = new RelayCommand(() => _navigation.Navigate(PageKeys.AppUpdates));

        _timer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(10) };
        _timer.Tick += async (_, _) =>
        {
            if (_settings.Current.AutoRefreshProcessList && !_refreshing && !IsBusy)
            {
                await RefreshAsync();
            }
        };
        _timer.Start();
    }

    public AsyncRelayCommand RefreshCommand { get; }
    public RelayCommand OpenProcessCommand { get; }
    public RelayCommand OpenDeepUninstallCommand { get; }
    public RelayCommand OpenStoreCommand { get; }
    public RelayCommand OpenStartupCommand { get; }
    public RelayCommand OpenDebloatCommand { get; }
    public RelayCommand OpenAppUpdatesCommand { get; }

    public IReadOnlyList<string> SortOptions { get; } = new[] { "Memory", "CPU", "Name" };
    public IReadOnlyList<string> StartupFilters { get; } = new[] { "All", "Enabled", "Disabled" };

    [ObservableProperty]
    private int _runningCount;

    [ObservableProperty]
    private string _processSummary = "Reading running applications…";

    [ObservableProperty]
    private string _processSearch = string.Empty;

    [ObservableProperty]
    private string _processSort = "Memory";

    /// <summary>V8-17: the hub row follows either debloat module's Settings gate.</summary>
    public bool IsDebloatEnabled =>
        _settings.Current.WindowsDebloatEnabled || _settings.Current.AndroidDebloatEnabled;

    public override Task LoadAsync()
    {
        OnPropertyChanged(nameof(IsDebloatEnabled));
        return RefreshAsync();
    }

    protected override void OnBusyChanged() => RefreshCommand.NotifyCanExecuteChanged();

    public static IReadOnlyList<StartupAppViewModel> FilterStartupApps(
        IEnumerable<StartupAppViewModel> apps,
        string? filter) =>
        filter switch
        {
            "Enabled" => apps.Where(app => app.IsEnabled).ToArray(),
            "Disabled" => apps.Where(app => !app.IsEnabled).ToArray(),
            _ => apps.ToArray(),
        };

    public static IReadOnlyList<RunningAppViewModel> FilterAndSortProcesses(
        IEnumerable<RunningAppViewModel> apps,
        string? search,
        string? sort)
    {
        IEnumerable<RunningAppViewModel> filtered = apps;

        if (!string.IsNullOrWhiteSpace(search))
        {
            filtered = filtered.Where(app =>
                app.Name.Contains(search, StringComparison.OrdinalIgnoreCase));
        }

        filtered = sort switch
        {
            "CPU" => filtered.OrderByDescending(app => app.Process.CpuPercent)
                             .ThenBy(app => app.Name, StringComparer.OrdinalIgnoreCase),
            "Name" => filtered.OrderBy(app => app.Name, StringComparer.OrdinalIgnoreCase),
            _ => filtered.OrderByDescending(app => app.Process.MemoryBytes)
                          .ThenBy(app => app.Name, StringComparer.OrdinalIgnoreCase),
        };

        return filtered.Take(MaxRows).ToArray();
    }

    private async Task RefreshAsync()
    {
        if (_refreshing)
        {
            return;
        }

        _refreshing = true;

        try
        {
            IReadOnlyList<ProcessInfo> all = await _processes.GetProcessesAsync();

            // Count only user-facing apps, never ourselves or Microsoft PC Manager.
            List<ProcessInfo> apps = all
                .Where(process =>
                    !process.IsSystem &&
                    !AppInfo.IsProtectedProcessName(process.Name) &&
                    !string.IsNullOrWhiteSpace(process.Name))
                .OrderByDescending(process => process.MemoryBytes)
                .ToList();

            var running = new List<RunningAppViewModel>();
            foreach (ProcessInfo process in apps.Take(MaxRows))
            {
                running.Add(new RunningAppViewModel(process, EndAsync));
            }

            RunningCount = apps.Count;
            ProcessSummary = $"{apps.Count} running applications";
        }
        catch (Exception ex)
        {
            ProcessSummary = $"Could not read processes: {ex.Message}";
            _logger.Error("Apps hub process refresh failed.", ex);
        }
        finally
        {
            _refreshing = false;
        }
    }

    private async Task EndAsync(RunningAppViewModel app)
    {
        OperationResult result = await _processes.EndProcessAsync(app.ProcessId);
        StatusMessage = result.Message;

        if (result.Success)
        {
            await RefreshAsync();
        }
    }

    private void OpenStore()
    {
        try
        {
            _launcher.OpenUri("ms-windows-store:");
        }
        catch (Exception ex)
        {
            StatusMessage = $"Could not open Microsoft Store: {ex.Message}";
            _logger.Error("Opening Microsoft Store failed.", ex);
        }
    }

    public void Dispose() => _timer.Stop();
}
