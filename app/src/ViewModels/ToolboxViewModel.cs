// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// Toolbox: the floating-toolbar switch and the tool grid (screenshot, recorder,
/// calculator, notepad, DNS flush, quick links).
/// </summary>
public sealed partial class ToolboxViewModel : ViewModelBase
{
    private string _shortcutStatus = string.Empty;
    private bool _toolsSettingsOpen;
    private bool _toolbarEditorOpen;
    private string _selectedCategory = "All";
    private int _toolColumns = 3;

    private readonly IToolboxService _toolbox;
    private readonly ISettingsService _settings;
    private readonly IFloatingToolbarHost _toolbarHost;
    private readonly IAppLogger _logger;
    private readonly IToolboxLayoutService _layout;
    private readonly IAiToolWindowService _aiTools;

    public ToolboxViewModel(
        IToolboxService toolbox,
        ISettingsService settings,
        IFloatingToolbarHost toolbarHost,
        IAppLogger logger,
        IToolboxLayoutService layout,
        IAiToolWindowService aiTools)
    {
        _toolbox = toolbox;
        _settings = settings;
        _toolbarHost = toolbarHost;
        _logger = logger;
        _layout = layout;
        _aiTools = aiTools;
        _layout.Changed += (_, _) => RefreshLayout();

        Tools = new ObservableCollection<ToolboxTool>(_toolbox.GetTools());
        VisibleTools = new ObservableCollection<ToolboxTool>();
        CategoryFilters = new ObservableCollection<string> { "All", "Capture", "Text", "Convert", "System", "Web" };
        LayoutItems = new ObservableCollection<ToolboxLayoutEntry>();
        UnavailableMetricItems = new ObservableCollection<ToolboxLayoutEntry>(
            new[]
            {
                new ToolboxLayoutEntry { Id = "metric_cpu", Title = "CPU", Icon3DKey = "ProcessList", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — CPU percentage requires a running performance sampler" },
                new ToolboxLayoutEntry { Id = "metric_gpu", Title = "GPU", Icon3DKey = "ResourceMonitor", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — GPU telemetry needs a verified vendor probe" },
                new ToolboxLayoutEntry { Id = "metric_disk", Title = "Disk", Icon3DKey = "Storage", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — disk activity is not measured here" },
                new ToolboxLayoutEntry { Id = "metric_network", Title = "Network", Icon3DKey = "Network", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — upload/download is one paired metric" },
                new ToolboxLayoutEntry { Id = "metric_battery_time", Title = "Battery time", Icon3DKey = "Battery", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — remaining-time estimate needs a measured battery source" },
                new ToolboxLayoutEntry { Id = "metric_cpu_temp", Title = "CPU temperature", Icon3DKey = "Temperature", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — needs owner-approved hardware sensors" },
                new ToolboxLayoutEntry { Id = "metric_gpu_temp", Title = "GPU temperature", Icon3DKey = "Temperature", Kind = ToolboxLayoutKind.Metric, Enabled = false, Status = "Unavailable — needs owner-approved hardware sensors" },
            });
        LaunchToolCommand = new AsyncRelayCommand<string>(LaunchAsync, _ => !IsBusy);
        SelectCategoryCommand = new RelayCommand<string>(SelectCategory);
        PinToolCommand = new RelayCommand<ToolboxTool>(PinTool);
        HideToolCommand = new RelayCommand<ToolboxTool>(HideTool);
        RestoreHiddenToolsCommand = new RelayCommand(RestoreHiddenTools);
        ClearShortcutCommand = new RelayCommand(ClearShortcut);
        OpenToolbarEditorCommand = new RelayCommand(() => IsToolbarEditorOpen = true);
        MoveLayoutUpCommand = new RelayCommand<string>(id =>
        {
            if (!string.IsNullOrEmpty(id)) _layout.Move(id, -1);
        });
        MoveLayoutDownCommand = new RelayCommand<string>(id =>
        {
            if (!string.IsNullOrEmpty(id)) _layout.Move(id, 1);
        });
        ToggleLayoutCommand = new RelayCommand<ToolboxLayoutEntry>(entry =>
        {
            if (entry is not null)
            {
                if (entry.Enabled &&
                    !ToolbarLayoutRules.CanEnableMetric(_layout.Layout, entry))
                {
                    entry.Enabled = false;
                    StatusMessage = $"The toolbar supports 1 ring plus up to {ToolbarLayoutRules.MaximumLines} metric lines.";
                    RefreshLayout();
                    return;
                }

                _layout.SetEnabled(entry.Id, entry.Enabled);
            }
        });
        ResetLayoutCommand = new RelayCommand(() =>
        {
            _layout.Reset();
            StatusMessage = "Toolbox layout reset to defaults.";
        });
        ExportLayoutCommand = new AsyncRelayCommand(ExportLayoutAsync);
        ImportLayoutCommand = new AsyncRelayCommand(ImportLayoutAsync);
        StatusMessage = "Pick a tool to run it.";
        _shortcutStatus = AiShortcut.TryValidate(_settings.Current.CircleToActShortcut, out string shortcutError)
            ? "Default shortcut. It is recorded here; Windows registration is part of the later global-hotkey card."
            : shortcutError;
        RefreshVisibleTools();
        RefreshLayout();
    }

    public ObservableCollection<ToolboxTool> Tools { get; }
    public ObservableCollection<ToolboxTool> VisibleTools { get; }
    public ObservableCollection<string> CategoryFilters { get; }
    public ObservableCollection<ToolboxLayoutEntry> LayoutItems { get; }
    public ObservableCollection<ToolboxLayoutEntry> UnavailableMetricItems { get; } = new();
    public string ToolbarPreviewText { get; private set; } =
        "RAM ring · Battery · Temperature · tools";

    public AsyncRelayCommand<string> LaunchToolCommand { get; }
    public RelayCommand<string> SelectCategoryCommand { get; }
    public RelayCommand<ToolboxTool> PinToolCommand { get; }
    public RelayCommand<ToolboxTool> HideToolCommand { get; }
    public RelayCommand RestoreHiddenToolsCommand { get; }
    public RelayCommand ClearShortcutCommand { get; }
    public RelayCommand OpenToolbarEditorCommand { get; }
    public RelayCommand<string> MoveLayoutUpCommand { get; }
    public RelayCommand<string> MoveLayoutDownCommand { get; }
    public RelayCommand<ToolboxLayoutEntry> ToggleLayoutCommand { get; }
    public RelayCommand ResetLayoutCommand { get; }
    public AsyncRelayCommand ExportLayoutCommand { get; }
    public AsyncRelayCommand ImportLayoutCommand { get; }

    /// <summary>Shows/hides the always-on-top pill and remembers the choice.</summary>
    public bool ShowFloatingToolbar
    {
        get => _settings.Current.ShowFloatingToolbar;
        set
        {
            if (_settings.Current.ShowFloatingToolbar == value)
            {
                return;
            }

            _settings.Current.ShowFloatingToolbar = value;
            _settings.Save();

            try
            {
                if (value)
                {
                    _toolbarHost.Show();
                }
                else
                {
                    _toolbarHost.Hide();
                }
            }
            catch (Exception ex)
            {
                StatusMessage = ex.Message;
                _logger.Error("Floating toolbar toggle failed.", ex);
            }

            OnPropertyChanged();
            StatusMessage = value ? "Floating toolbar shown." : "Floating toolbar hidden.";
        }
    }

    public string CircleToActShortcut
    {
        get => _settings.Current.CircleToActShortcut;
        private set
        {
            if (string.Equals(_settings.Current.CircleToActShortcut, value, StringComparison.Ordinal))
            {
                return;
            }

            _settings.Current.CircleToActShortcut = value;
            _settings.Save();
            OnPropertyChanged();
        }
    }

    public string ShortcutStatus
    {
        get => _shortcutStatus;
        private set => SetProperty(ref _shortcutStatus, value);
    }

    public bool TextSelectionToolbarEnabled
    {
        get => _settings.Current.TextSelectionToolbarEnabled;
        set
        {
            if (_settings.Current.TextSelectionToolbarEnabled == value)
            {
                return;
            }

            _settings.Current.TextSelectionToolbarEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Text selection toolbar enabled. It will appear when the selection toolbar surface is active."
                : "Text selection toolbar disabled.";
        }
    }

    public bool IsToolsSettingsOpen
    {
        get => _toolsSettingsOpen;
        set => SetProperty(ref _toolsSettingsOpen, value);
    }

    public bool IsToolbarEditorOpen
    {
        get => _toolbarEditorOpen;
        set => SetProperty(ref _toolbarEditorOpen, value);
    }

    public string SelectedCategory
    {
        get => _selectedCategory;
        private set => SetProperty(ref _selectedCategory, value);
    }

    public int ToolColumns
    {
        get => _toolColumns;
        private set => SetProperty(ref _toolColumns, value);
    }

    public void UpdateColumns(double contentWidth)
    {
        ToolColumns = contentWidth < 520 ? 2 : contentWidth < 760 ? 3 : contentWidth < 980 ? 4 : contentWidth < 1200 ? 5 : 6;
    }

    private void RefreshLayout()
    {
        LayoutItems.Clear();
        foreach (ToolboxLayoutEntry entry in _layout.Layout)
        {
            LayoutItems.Add(entry);
        }
        ToolbarPreviewText = ToolbarLayoutRules.BuildPreview(_layout.Layout);
        OnPropertyChanged(nameof(ToolbarPreviewText));
    }

    private void SelectCategory(string? category)
    {
        if (string.IsNullOrWhiteSpace(category))
        {
            return;
        }

        SelectedCategory = category;
        RefreshVisibleTools();
    }

    private void RefreshVisibleTools()
    {
        VisibleTools.Clear();
        foreach (ToolboxTool tool in AiToolFilter.Filter(
                     Tools,
                     SelectedCategory,
                     _settings.Current.HiddenAiToolIds))
        {
            VisibleTools.Add(tool);
        }
    }

    private void PinTool(ToolboxTool? tool)
    {
        if (tool is null)
        {
            return;
        }

        if (_settings.Current.PinnedAiToolIds.RemoveAll(id =>
                string.Equals(id, tool.Id, StringComparison.OrdinalIgnoreCase)) > 0)
        {
            StatusMessage = $"{tool.Title} unpinned from the desktop toolbar.";
        }
        else
        {
            _settings.Current.PinnedAiToolIds.Add(tool.Id);
            StatusMessage = $"{tool.Title} pinned. It appears in the toolbar's pinned-tool strip.";
        }

        _settings.Save();
        _toolbox.NotifyChanged();
    }

    private void HideTool(ToolboxTool? tool)
    {
        if (tool is null)
        {
            return;
        }

        if (!_settings.Current.HiddenAiToolIds.Contains(tool.Id, StringComparer.OrdinalIgnoreCase))
        {
            _settings.Current.HiddenAiToolIds.Add(tool.Id);
            _settings.Save();
            _toolbox.NotifyChanged();
        }

        RefreshVisibleTools();
        StatusMessage = $"{tool.Title} hidden. Use Restore hidden tools to bring it back.";
    }

    private void RestoreHiddenTools()
    {
        _settings.Current.HiddenAiToolIds.Clear();
        _settings.Save();
        _toolbox.NotifyChanged();
        RefreshVisibleTools();
        StatusMessage = "All hidden tools restored.";
    }

    private void ClearShortcut()
    {
        CircleToActShortcut = string.Empty;
        ShortcutStatus = "Shortcut cleared. Capture & Act still works from its tile and the Home strip.";
    }

    private async Task ExportLayoutAsync()
    {
        string path = Path.Combine(AppInfo.DataFolder, "toolbox.layout.export.json");
        try
        {
            await _layout.ExportAsync(path);
            StatusMessage = "Toolbox layout exported to " + path;
        }
        catch (Exception ex)
        {
            StatusMessage = "Layout export failed: " + ex.Message;
            _logger.Error("Toolbox layout export failed.", ex);
        }
    }

    private async Task ImportLayoutAsync()
    {
        string path = Path.Combine(AppInfo.DataFolder, "toolbox.layout.export.json");
        try
        {
            bool imported = await _layout.ImportAsync(path);
            StatusMessage = imported
                ? "Toolbox layout imported."
                : "Layout import unavailable: choose a valid exported layout.";
        }
        catch (Exception ex)
        {
            StatusMessage = "Layout import failed: " + ex.Message;
            _logger.Error("Toolbox layout import failed.", ex);
        }
    }

    public override Task LoadAsync()
    {
        // Reflect the saved state without re-triggering the setter.
        if (_settings.Current.ShowFloatingToolbar && !_toolbarHost.IsVisible)
        {
            _toolbarHost.Show();
        }

        return Task.CompletedTask;
    }

    protected override void OnBusyChanged() => LaunchToolCommand.NotifyCanExecuteChanged();

    private async Task LaunchAsync(string? toolId)
    {
        if (string.IsNullOrWhiteSpace(toolId))
        {
            return;
        }

        IsBusy = true;

        try
        {
            ToolboxTool? tool = Tools.FirstOrDefault(item => item.Id == toolId);
            if (tool is not null && tool.LaunchKind is AiToolLaunchKind.LocalWindow or AiToolLaunchKind.CircleToAct)
            {
                _aiTools.Open(tool.Id);
                StatusMessage = $"{tool.Title} opened.";
                return;
            }

            OperationResult result = await _toolbox.LaunchAsync(toolId);
            StatusMessage = result.Message;
        }
        catch (Exception ex)
        {
            StatusMessage = ex.Message;
            _logger.Error($"Tool '{toolId}' failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }
}
