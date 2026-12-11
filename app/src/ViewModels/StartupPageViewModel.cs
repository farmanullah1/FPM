// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Restore;

namespace PCManager.ViewModels;

/// <summary>V8-09: the dedicated Startup page over the existing startup manager.</summary>
public sealed partial class StartupPageViewModel : ViewModelBase
{
    private readonly IProcessService _processes;
    private readonly ISettingsService _settings;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;
    private readonly IStartupChangeJournal? _journal;
    private readonly UndoToastViewModel? _undoToast;
    private IReadOnlyList<StartupAppViewModel> _all = Array.Empty<StartupAppViewModel>();
    private StartupAppViewModel? _undoApp;
    private string? _undoRecordId;
    private bool _undoEnabled;

    public StartupPageViewModel(
        IProcessService processes,
        ISettingsService settings,
        IToolLauncher launcher,
        IAppLogger logger,
        BootTimeViewModel bootTime,
        IStartupChangeJournal? journal = null,
        UndoToastViewModel? undoToast = null)
    {
        _processes = processes;
        _settings = settings;
        _launcher = launcher;
        _logger = logger;
        _journal = journal;
        _undoToast = undoToast;
        BootTime = bootTime;

        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        SetBaselineCommand = new RelayCommand(SetBaseline, () => _all.Count > 0);
        UndoCommand = new AsyncRelayCommand(UndoAsync, () => _undoApp is not null);
        OpenSettingsCommand = new RelayCommand(OpenStartupSettings);
    }

    public BootTimeViewModel BootTime { get; }

    public ObservableCollection<StartupAppViewModel> VisibleApps { get; } = new();

    public IReadOnlyList<string> Filters { get; } = new[] { "All", "Enabled", "Disabled", "New" };

    [ObservableProperty]
    private string _filter = "All";

    [ObservableProperty]
    private int _enabledCount;

    [ObservableProperty]
    private int _totalCount;

    [ObservableProperty]
    private string _headerText = "Reading startup apps…";

    [ObservableProperty]
    private bool _hasUndo;

    [ObservableProperty]
    private string _undoText = string.Empty;

    public AsyncRelayCommand RefreshCommand { get; }

    public RelayCommand SetBaselineCommand { get; }

    public AsyncRelayCommand UndoCommand { get; }

    public RelayCommand OpenSettingsCommand { get; }

    public override Task LoadAsync() => RefreshAsync();

    partial void OnFilterChanged(string value) => ApplyFilter();

    protected override void OnBusyChanged() => RefreshCommand.NotifyCanExecuteChanged();

    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            IReadOnlyList<StartupApp> apps = await _processes.GetStartupAppsAsync();
            _all = apps.Select(app => new StartupAppViewModel(
                app,
                _processes,
                ReportToggle,
                RecordUndo)).ToArray();

            TotalCount = _all.Count;
            EnabledCount = _all.Count(app => app.IsEnabled);

            if (!_settings.Current.StartupBaselineInitialized)
            {
                _settings.Current.StartupBaselineIds =
                    _all.Select(app => app.Model.Id).Distinct(StringComparer.Ordinal).ToList();
                _settings.Current.StartupBaselineInitialized = true;
                _settings.Save();
            }

            await BootTime.EnsureLoadedAsync();
            UpdateHeader();
            ApplyFilter();
            SetBaselineCommand.NotifyCanExecuteChanged();
        }
        catch (Exception ex)
        {
            StatusMessage = $"Could not read startup apps: {ex.Message}";
            _logger.Error("Startup page refresh failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    public static IReadOnlyList<StartupAppViewModel> FilterApps(
        IEnumerable<StartupAppViewModel> apps,
        string? filter,
        IReadOnlySet<string>? baseline)
    {
        return filter switch
        {
            "Enabled" => apps.Where(app => app.IsEnabled).ToArray(),
            "Disabled" => apps.Where(app => !app.IsEnabled).ToArray(),
            "New" => baseline is null
                ? Array.Empty<StartupAppViewModel>()
                : apps.Where(app => !baseline.Contains(app.Model.Id)).ToArray(),
            _ => apps.ToArray(),
        };
    }

    private void ApplyFilter()
    {
        var baseline = _settings.Current.StartupBaselineInitialized
            ? _settings.Current.StartupBaselineIds.ToHashSet(StringComparer.Ordinal)
            : null;

        VisibleApps.Clear();
        foreach (StartupAppViewModel app in FilterApps(_all, Filter, baseline))
        {
            VisibleApps.Add(app);
        }
    }

    private void SetBaseline()
    {
        _settings.Current.StartupBaselineIds =
            _all.Select(app => app.Model.Id).Distinct(StringComparer.Ordinal).ToList();
        _settings.Current.StartupBaselineInitialized = true;
        _settings.Save();
        ApplyFilter();
        StatusMessage = "New baseline set. Entries added after this point are marked New.";
    }

    private void ReportToggle(string message)
    {
        StatusMessage = message;
        HasUndo = _undoApp is not null;
        UndoText = _undoApp is null ? string.Empty : $"Undo: {_undoApp.Name}";
        UndoCommand.NotifyCanExecuteChanged();
    }

    private void RecordUndo(StartupApp app, bool previousEnabled)
    {
        _undoApp = _all.FirstOrDefault(row => row.Model.Id == app.Id);
        _undoEnabled = previousEnabled;
        _undoRecordId = _journal?.Record(app.Id, app.Name, previousEnabled, app.IsEnabled).Id;
        string message = $"{app.Name} will {(app.IsEnabled ? "start" : "not start")} with Windows.";
        ReportToggle(message);
        _undoToast?.Show(message, () => UndoCommand.Execute(null));
    }

    private async Task UndoAsync()
    {
        if (_undoApp is null)
        {
            return;
        }

        StartupApp app = _undoApp.Model;
        OperationResult result = await _processes.SetStartupAppEnabledAsync(app, _undoEnabled);
        if (result.Success)
        {
            app.IsEnabled = _undoEnabled;
            _undoApp.IsEnabled = _undoEnabled;
            if (_undoRecordId is not null)
            {
                _journal?.MarkUndone(_undoRecordId);
            }
        }

        StatusMessage = result.Success ? $"Undid the change to {app.Name}." : result.Message;
        _undoApp = null;
        _undoRecordId = null;
        HasUndo = false;
        UndoText = string.Empty;
        UndoCommand.NotifyCanExecuteChanged();
        ApplyFilter();
    }

    private void OpenStartupSettings()
    {
        _launcher.OpenUri("ms-settings:startupapps");
    }

    private void UpdateHeader()
    {
        HeaderText = $"{EnabledCount} apps start with Windows · {BootTime.LastBootText}";
    }
}
