// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Core.Processes;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>One measured process on the §7.4 page, with its own End command.</summary>
public sealed class ProcessRowViewModel : ObservableObject
{
    private readonly Func<ProcessRowViewModel, Task> _end;

    public ProcessRowViewModel(ProcessInfo process, Func<ProcessRowViewModel, Task> end)
    {
        Process = process;
        _end = end;
        EndCommand = new AsyncRelayCommand(() => _end(this));
    }

    public ProcessInfo Process { get; }

    public int ProcessId => Process.ProcessId;

    public string Name => Process.Name;

    public string IconKey => "Process";

    public string PidText => $"PID {Process.ProcessId}";

    /// <summary>§7.4 row copy: "Memory usage: 2.2 GB", with the PID so same-name processes differ.</summary>
    public string MemoryLine => $"PID {Process.ProcessId} · Memory usage: {Process.MemoryText}";

    public string CpuText => Process.CpuText;

    public AsyncRelayCommand EndCommand { get; }
}

/// <summary>
/// §7.4 Process page (§M4): Apps · Background · Memory. The Apps tab offers the heaviest eight and
/// then every app; End asks the app to close first and only offers an End task after a second,
/// explicit confirm. The Background tab lists non-system processes without a window, and the Memory
/// tab hosts the existing Memory view rather than duplicating it.
/// </summary>
public sealed partial class ProcessViewModel : ViewModelBase
{
    public const string AppsTab = "apps";
    public const string BackgroundTab = "background";
    public const string MemoryTab = "memory";

    private readonly IProcessService _processes;
    private readonly IAppLogger _logger;

    private IReadOnlyList<ProcessInfo> _foreground = Array.Empty<ProcessInfo>();
    private IReadOnlyList<ProcessInfo> _background = Array.Empty<ProcessInfo>();

    public ProcessViewModel(IProcessService processes, IAppLogger logger, MemoryViewModel? memory = null)
    {
        _processes = processes;
        _logger = logger;
        Memory = memory;

        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        SelectTabCommand = new RelayCommand<string>(SelectTab);
        ConfirmEndTaskCommand = new AsyncRelayCommand(ConfirmEndTaskAsync, () => PendingEnd is not null);
        CancelEndTaskCommand = new RelayCommand(CancelEndTask, () => PendingEnd is not null);
    }

    public ObservableCollection<ProcessRowViewModel> EndTheseApps { get; } = new();

    public ObservableCollection<ProcessRowViewModel> AllApps { get; } = new();

    public ObservableCollection<ProcessRowViewModel> BackgroundApps { get; } = new();

    public IReadOnlyList<string> SortOptions { get; } = new[] { "Memory", "CPU", "Name" };

    /// <summary>The existing Memory page, hosted by the Memory tab; null only in tests.</summary>
    public MemoryViewModel? Memory { get; }

    public AsyncRelayCommand RefreshCommand { get; }

    public RelayCommand<string> SelectTabCommand { get; }

    public AsyncRelayCommand ConfirmEndTaskCommand { get; }

    public RelayCommand CancelEndTaskCommand { get; }

    [ObservableProperty]
    private string _selectedTab = AppsTab;

    [ObservableProperty]
    private string _search = string.Empty;

    [ObservableProperty]
    private string _sort = "Memory";

    [ObservableProperty]
    private string _summary = "Reading running applications…";

    [ObservableProperty]
    private ProcessRowViewModel? _pendingEnd;

    /// <summary>§7.4: the second step is always explicit and names the app it would end.</summary>
    public bool NeedsEndTaskConfirm => PendingEnd is not null;

    public string EndPrompt => PendingEnd is null
        ? string.Empty
        : $"{PendingEnd.Name} is still running. Ending the task closes it without saving.";

    public bool IsAppsTab => SelectedTab == AppsTab;

    public bool IsBackgroundTab => SelectedTab == BackgroundTab;

    public bool IsMemoryTab => SelectedTab == MemoryTab;

    public override Task LoadAsync() => RefreshAsync();

    /// <summary>Palette and legacy routes land on the Memory tab instead of a page of its own (L11).</summary>
    public void ShowMemoryTab() => SelectTab(MemoryTab);

    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;

        try
        {
            IReadOnlyList<ProcessInfo> all = await _processes.GetProcessesAsync();
            _foreground = ProcessList.Foreground(all);
            _background = ProcessList.Background(all);

            ApplyFilter();
            Summary = ProcessList.FootprintText(_foreground);
        }
        catch (Exception ex)
        {
            Summary = "Could not read running processes: " + ex.Message;
            _logger.Error("Process page refresh failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    partial void OnSearchChanged(string value) => ApplyFilter();

    partial void OnSortChanged(string value) => ApplyFilter();

    partial void OnPendingEndChanged(ProcessRowViewModel? value)
    {
        OnPropertyChanged(nameof(NeedsEndTaskConfirm));
        OnPropertyChanged(nameof(EndPrompt));
        ConfirmEndTaskCommand.NotifyCanExecuteChanged();
        CancelEndTaskCommand.NotifyCanExecuteChanged();
    }

    partial void OnSelectedTabChanged(string value)
    {
        OnPropertyChanged(nameof(IsAppsTab));
        OnPropertyChanged(nameof(IsBackgroundTab));
        OnPropertyChanged(nameof(IsMemoryTab));

        if (value == MemoryTab && Memory is { HasLoadedOnce: false })
        {
            _ = Memory.LoadAsync();
        }
    }

    protected override void OnBusyChanged() => RefreshCommand.NotifyCanExecuteChanged();

    private void SelectTab(string? tab)
    {
        if (tab is AppsTab or BackgroundTab or MemoryTab)
        {
            SelectedTab = tab;
        }
    }

    private void ApplyFilter()
    {
        IReadOnlyList<ProcessInfo> apps = ProcessList.FilterAndSort(_foreground, Search, Sort);
        IReadOnlyList<ProcessInfo> background = ProcessList.FilterAndSort(_background, Search, Sort);

        Fill(AllApps, apps);
        Fill(EndTheseApps, ProcessList.Suggested(apps));
        Fill(BackgroundApps, background);
    }

    private void Fill(ObservableCollection<ProcessRowViewModel> target, IEnumerable<ProcessInfo> processes)
    {
        target.Clear();

        foreach (ProcessInfo process in processes)
        {
            target.Add(new ProcessRowViewModel(process, EndAsync));
        }
    }

    /// <summary>
    /// First step: a graceful close. Only when the app is still running does the page offer the
    /// second confirm that ends the task; a refusal from the safety list never reaches it.
    /// </summary>
    private async Task EndAsync(ProcessRowViewModel row)
    {
        try
        {
            OperationResult result = await _processes.RequestCloseAsync(
                row.ProcessId,
                TimeSpan.FromSeconds(5));

            StatusMessage = result.Message;

            if (result.Success)
            {
                await RefreshAsync();
                return;
            }

            PendingEnd = row;
        }
        catch (Exception ex)
        {
            StatusMessage = $"Could not close {row.Name}: {ex.Message}";
            _logger.Error("Process close request failed.", ex);
        }
    }

    private async Task ConfirmEndTaskAsync()
    {
        if (PendingEnd is not { } row)
        {
            return;
        }

        OperationResult result = await _processes.EndProcessAsync(row.ProcessId);
        StatusMessage = result.Message;
        PendingEnd = null;

        if (result.Success)
        {
            await RefreshAsync();
        }
    }

    private void CancelEndTask()
    {
        PendingEnd = null;
        StatusMessage = "The app was left running.";
    }
}
