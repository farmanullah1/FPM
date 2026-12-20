// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Debloat;
using PCManager.Core.Layout;
using PCManager.Core.Models;
using PCManager.Core.Navigation;
using PCManager.Services.Abstractions;
using PCManager.Core.Windows;

namespace PCManager.ViewModels;

/// <summary>
/// Shell: the six-entry navigation rail (Settings pinned at the bottom), the hosted page
/// and the theme. Navigation from a page goes through <see cref="NavigationService"/> so
/// the quick-action cards never reference the shell.
/// </summary>
public sealed partial class MainViewModel : ObservableObject
{
    private readonly IThemeService _themeService;
    private readonly HomeViewModel _home;
    private readonly ProtectionViewModel _protection;
    private readonly StorageViewModel _storage;
    private readonly AppsViewModel _apps;
    private readonly MemoryViewModel _memory;
    private readonly ProcessViewModel _process;
    private readonly StartupPageViewModel _startup;
    private readonly FilesPageViewModel _files;
    private readonly DeepUninstallViewModel _deepUninstall;
    private readonly AppUpdatesViewModel _appUpdates;
    private readonly TroubleshootViewModel _troubleshoot;
    private readonly RestoreViewModel _restore;
    private readonly AgentsViewModel _agents;
    private readonly DebloatViewModel _debloat;
    private readonly DownloadsViewModel _downloads;
    private readonly NavigationItem _debloatNav;
    private readonly NavigationItem _audioGuardNav;
    private readonly SettingsViewModel _settingsPage;
    private readonly ISettingsService _settings;

    public MainViewModel(
        HomeViewModel home,
        ProtectionViewModel protection,
        StorageViewModel storage,
        AppsViewModel apps,
        ToolboxViewModel toolbox,
        MemoryViewModel memory,
        ProcessViewModel process,
        StartupPageViewModel startup,
        FilesPageViewModel files,
        DownloadsViewModel downloads,
        DeepUninstallViewModel deepUninstall,
        AppUpdatesViewModel appUpdates,
        TroubleshootViewModel troubleshoot,
        RestoreViewModel restore,
        AgentsViewModel agents,
        DebloatViewModel debloat,
        AudioGuardViewModel audioGuard,
        FeedbackViewModel feedback,
        SettingsViewModel settingsPage,
        NavigationService navigation,
        ISettingsService settings,
        IThemeService themeService,
        NotificationCenterViewModel notificationCenter,
        UndoToastViewModel undoToast)
    {
        NotificationCenter = notificationCenter;
        UndoToast = undoToast;
        _themeService = themeService;
        _home = home;
        _protection = protection;
        _storage = storage;
        _apps = apps;
        _memory = memory;
        _process = process;
        _startup = startup;
        _files = files;
        _deepUninstall = deepUninstall;
        _appUpdates = appUpdates;
        _troubleshoot = troubleshoot;
        _restore = restore;
        _agents = agents;
        _debloat = debloat;
        _downloads = downloads;
        _settingsPage = settingsPage;
        _settings = settings;

        var debloatItem = new NavigationItem(PageKeys.Debloat, "Debloat", "Windows tweaks and apps", "Debloat", debloat);
        _debloatNav = debloatItem;
        _debloatNav.IsVisible = DebloatFeatureGate.IsAnyEnabled(settings.Current);

        // V9-12: Audio Guard is off and hidden until enabled in Settings → Features (L13).
        var audioGuardItem = new NavigationItem(
            PageKeys.AudioGuard,
            "Audio Guard",
            "Earphone guard, battery and rules",
            "Protection",
            audioGuard);
        _audioGuardNav = audioGuardItem;
        _audioGuardNav.IsVisible = settings.Current.AudioGuardEnabled;

        Pages = new ObservableCollection<NavigationItem>
        {
            new(PageKeys.Home, "Home", "Boost and health", "Home", home),
            // §7.4/M4: one Process page owns the Apps, Background and Memory tabs; the old Memory
            // key still resolves there (L11) instead of disappearing.
            new(PageKeys.Process, "Process", "Apps, background and memory", "ProcessList", process),
            new(PageKeys.Protection, "Protection", "Security and updates", "Protection", protection),
            new(PageKeys.Troubleshoot, "Troubleshoot", "Diagnose and repair", "Shield", troubleshoot),
            new(PageKeys.Storage, "Storage", "Cleanup and disks", "Storage", storage),
            new(PageKeys.Apps, "Apps", "Processes and startup", "Apps", apps),
            debloatItem,
            new(PageKeys.DeepUninstall, "Deep uninstall", "Uninstall and review leftovers", "DeepUninstall", deepUninstall),
            new(PageKeys.Startup, "Startup", "Apps that start with Windows", "StartupApps", startup),
            new(PageKeys.Files, "Files", "Downloads, large files and duplicates", "Storage", files),
            // V9-82: the engine's own queue, next to Files so the two are found together.
            new(PageKeys.Downloads, "Downloads", "Queue and finished files", "Storage", downloads),
            new(PageKeys.AppUpdates, "App updates", "winget upgrade check", "WindowsUpdate", appUpdates),
            new(PageKeys.Restore, "Restore", "Defaults, undo and recovery", "Restore", restore),
            new(PageKeys.Agents, "Agents", "Sandbox, agents and footprint", "Agents", agents),
            new(PageKeys.Toolbox, "Toolbox", "Everyday utilities", "Toolbar", toolbox),
            audioGuardItem
        };

        // Settings and Feedback are pinned under the rail separator (v8.2 §4/O1).
        SettingsItems = new ObservableCollection<NavigationItem>
        {
            new(PageKeys.Settings, "Settings", "Preferences and about", "Settings", settingsPage),
            new(PageKeys.Feedback, "Feedback", "Report a problem", "Feedback", feedback),
        };

        // Compact bottom bar order (v8.2 §4): Home · Protection · Storage · Apps · More.
        CompactPages = new[]
        {
            Pages.First(p => p.Key == PageKeys.Home),
            Pages.First(p => p.Key == PageKeys.Protection),
            Pages.First(p => p.Key == PageKeys.Storage),
            Pages.First(p => p.Key == PageKeys.Apps)
        };

        navigation.Handler = SelectPage;
        _themeService.Apply(settings.Current.Theme);
        _themeService.ApplyDensity(settings.Current.Density);

        // SH-07: reopen the remembered page, but only while the key still exists.
        string? lastKey = LastPage.Resolve(
            settings.Current.RememberLastPage,
            settings.Current.LastPageKey,
            Pages.Where(p => p.IsVisible).Concat(SettingsItems).Select(p => p.Key));

        // A session that ended on the old Memory page reopens the Process page (L11).
        if (lastKey is null && string.Equals(settings.Current.LastPageKey, PageKeys.Memory, StringComparison.Ordinal))
        {
            lastKey = PageKeys.Process;
        }
        NavigationItem start = lastKey is null
            ? Pages[0]
            : Pages.Concat(SettingsItems).First(p => p.Key == lastKey);

        _currentPage = start.Page;
        _selectedPage = start;

        ToggleCommandPaletteCommand = new RelayCommand(ToggleCommandPalette);
        NavigateToPageCommand = new RelayCommand<NavigationItem>(item =>
        {
            if (item is not null)
            {
                SelectedPage = item;
            }
        });
        CloseCommandPaletteCommand = new RelayCommand(() => IsCommandPaletteOpen = false);
        ExecutePaletteCommand = new RelayCommand<CommandPaletteEntry>(ExecuteCommand);
        GoBackCommand = new RelayCommand(GoBack, () => _navigationHistory.CanGoBack);
        BackToHomeCommand = new RelayCommand(BackToHome);
        GoForwardCommand = new RelayCommand(GoForward, () => _navigationHistory.CanGoForward);
        RefreshCurrentCommand = new AsyncRelayCommand(RefreshCurrentAsync);

        BuildCommandPalette();
        _settingsPage.DebloatFeaturesChanged += (_, _) => ApplyDebloatFeatureVisibility();
        _settingsPage.AudioGuardFeatureChanged += (_, _) => ApplyAudioGuardFeatureVisibility();
    }

    public ObservableCollection<NavigationItem> Pages { get; }

    public ObservableCollection<NavigationItem> SettingsItems { get; }

    /// <summary>V8-21b: refresh the display title of every rail item after a language switch.</summary>
    public void RefreshNavigationLocalization()
    {
        foreach (NavigationItem item in Pages.Concat(SettingsItems))
        {
            item.RefreshTitle();
        }
    }

    public ObservableCollection<CommandPaletteEntry> FilteredCommands { get; } = new();
    private readonly List<CommandPaletteEntry> _allCommands = new();

    public NotificationCenterViewModel NotificationCenter { get; }

    public UndoToastViewModel UndoToast { get; }

    public event EventHandler? ShortcutsRequested;

    public IRelayCommand ToggleCommandPaletteCommand { get; }
    public IRelayCommand CloseCommandPaletteCommand { get; }
    public IRelayCommand<CommandPaletteEntry> ExecutePaletteCommand { get; }
    public IRelayCommand GoBackCommand { get; }

    /// <summary>O10: the title-bar arrow returns to Home when there is no history to pop.</summary>
    public IRelayCommand BackToHomeCommand { get; }
    public IRelayCommand GoForwardCommand { get; }
    public IRelayCommand RefreshCurrentCommand { get; }

    private readonly NavigationHistory<NavigationItem> _navigationHistory = new();
    private bool _isApplyingHistory;

    [ObservableProperty]
    private bool _isCommandPaletteOpen;

    [ObservableProperty]
    private string _commandPaletteQuery = string.Empty;

    partial void OnCommandPaletteQueryChanged(string value)
    {
        FilterCommands();
    }

    private void ToggleCommandPalette()
    {
        IsCommandPaletteOpen = !IsCommandPaletteOpen;
        if (IsCommandPaletteOpen)
        {
            CommandPaletteQuery = string.Empty;
            FilterCommands();
        }
    }

    private void ExecuteCommand(CommandPaletteEntry? entry)
    {
        if (entry is null) return;
        IsCommandPaletteOpen = false;
        entry.Action.Invoke();
    }

    public bool HasCommandPaletteResults => FilteredCommands.Count > 0;

    private void FilterCommands()
    {
        FilteredCommands.Clear();
        foreach (CommandPaletteEntry item in FilterPalette(_allCommands, CommandPaletteQuery))
        {
            FilteredCommands.Add(item);
        }

        OnPropertyChanged(nameof(HasCommandPaletteResults));
    }

    /// <summary>
    /// Search is case-insensitive and stable. A title prefix wins over a title substring, which
    /// wins over a category match, so "mem" finds Memory before a category-only result.
    /// </summary>
    public static IReadOnlyList<CommandPaletteEntry> FilterPalette(
        IEnumerable<CommandPaletteEntry> entries,
        string? query)
    {
        string text = query?.Trim() ?? string.Empty;
        if (text.Length == 0)
        {
            return entries.ToArray();
        }

        return entries
            .Select(entry => (Entry: entry, Rank: Rank(entry, text)))
            .Where(match => match.Rank >= 0)
            .OrderBy(match => match.Rank)
            .Select(match => match.Entry)
            .ToArray();
    }

    private static int Rank(CommandPaletteEntry entry, string query)
    {
        if (entry.Title.StartsWith(query, StringComparison.OrdinalIgnoreCase))
        {
            return 0;
        }
        if (entry.Title.Contains(query, StringComparison.OrdinalIgnoreCase))
        {
            return 1;
        }
        if (entry.Category.StartsWith(query, StringComparison.OrdinalIgnoreCase))
        {
            return 2;
        }
        if (entry.Category.Contains(query, StringComparison.OrdinalIgnoreCase))
        {
            return 3;
        }
        return -1;
    }

    private void BuildCommandPalette()
    {
        _allCommands.Clear();

        _allCommands.Add(new CommandPaletteEntry("Navigate to Home", "Navigation", "Ctrl+1", () => SelectPage(PageKeys.Home)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Process", "Navigation", "Ctrl+2", () => SelectPage(PageKeys.Process)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Memory", "Navigation", string.Empty, () => SelectPage(PageKeys.Memory)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Protection", "Navigation", "Ctrl+3", () => SelectPage(PageKeys.Protection)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Troubleshoot", "Navigation", string.Empty, () => SelectPage(PageKeys.Troubleshoot)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Storage", "Navigation", "Ctrl+4", () => SelectPage(PageKeys.Storage)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Apps", "Navigation", "Ctrl+5", () => SelectPage(PageKeys.Apps)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Deep uninstall", "Navigation", string.Empty, () => SelectPage(PageKeys.DeepUninstall)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Startup", "Navigation", string.Empty, () => SelectPage(PageKeys.Startup)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Files", "Navigation", string.Empty, () => SelectPage(PageKeys.Files)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Downloads", "Navigation", string.Empty, () => SelectPage(PageKeys.Downloads)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to App updates", "Navigation", string.Empty, () => SelectPage(PageKeys.AppUpdates)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Restore", "Navigation", string.Empty, () => SelectPage(PageKeys.Restore)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Agents", "Navigation", string.Empty, () => SelectPage(PageKeys.Agents)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Toolbox", "Navigation", "Ctrl+6", () => SelectPage(PageKeys.Toolbox)));
        if (DebloatFeatureGate.IsAnyEnabled(_settings.Current))
        {
            _allCommands.Add(new CommandPaletteEntry("Navigate to Debloat", "Navigation", "Ctrl+7", () => SelectPage(PageKeys.Debloat)));
        }
        if (_settings.Current.AudioGuardEnabled)
        {
            _allCommands.Add(new CommandPaletteEntry("Navigate to Audio Guard", "Navigation", string.Empty, () => SelectPage(PageKeys.AudioGuard)));
            _allCommands.Add(new CommandPaletteEntry("Open Audio Guard window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.AudioGuard)));
        }
        _allCommands.Add(new CommandPaletteEntry("Navigate to Settings", "Navigation", "Ctrl+,", () => SelectPage(PageKeys.Settings)));
        _allCommands.Add(new CommandPaletteEntry("Navigate to Feedback", "Navigation", string.Empty, () => SelectPage(PageKeys.Feedback)));

        // §7.6: the same surface, in its own window.
        _allCommands.Add(new CommandPaletteEntry("Open health check window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.HealthCheck)));
        _allCommands.Add(new CommandPaletteEntry("Open Deep cleanup window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.DeepCleanup)));
        _allCommands.Add(new CommandPaletteEntry("Open Health score window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.HealthScore)));
        _allCommands.Add(new CommandPaletteEntry("Open Tips window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Tips)));
        _allCommands.Add(new CommandPaletteEntry("Open Growth watch window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.GrowthWatch)));
        _allCommands.Add(new CommandPaletteEntry("Open Disk analysis window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.DiskAnalysis)));
        _allCommands.Add(new CommandPaletteEntry("Open Process window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Process)));
        _allCommands.Add(new CommandPaletteEntry("Open Startup window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Startup)));
        _allCommands.Add(new CommandPaletteEntry("Open Troubleshoot window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Troubleshoot)));
        _allCommands.Add(new CommandPaletteEntry("Open Files window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Files)));
        _allCommands.Add(new CommandPaletteEntry("Open Downloads window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.Downloads)));
        _allCommands.Add(new CommandPaletteEntry("Open Deep uninstall window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.DeepUninstall)));
        _allCommands.Add(new CommandPaletteEntry("Open App updates window", "Window", string.Empty, () => FeatureWindows.Show(FeatureSurfaces.AppUpdates)));

        // Actions execute the same command the page's button runs; page-bound commands also
        // navigate first so their progress and result are visible.
        _allCommands.Add(new CommandPaletteEntry("Boost memory now", "Action", string.Empty, () => Invoke(_home.BoostCommand)));
        _allCommands.Add(new CommandPaletteEntry("Toggle compact density", "Action", string.Empty, () => _settingsPage.CompactDensity = !_settingsPage.CompactDensity));
        _allCommands.Add(new CommandPaletteEntry("Keyboard shortcuts", "Action", "Ctrl+/", () => ShortcutsRequested?.Invoke(this, EventArgs.Empty)));
        _allCommands.Add(new CommandPaletteEntry("Capture & Act", "Action", string.Empty, () => Invoke(_home.CaptureCommand)));
        _allCommands.Add(new CommandPaletteEntry("One-Click Cleanup scan", "Action", string.Empty, () => RunOn(PageKeys.Storage, _storage.ScanCleanupCommand)));
        _allCommands.Add(new CommandPaletteEntry("Analyze Component Store (DISM)", "Action", string.Empty, () => RunOn(PageKeys.Storage, _storage.AnalyzeDismCommand)));
        _allCommands.Add(new CommandPaletteEntry("Scan Downloads folder", "Action", string.Empty, () =>
        {
            _files.OpenTab(FilesTab.Downloads);
            RunOn(PageKeys.Files, _files.ScanActiveCommand);
        }));
        _allCommands.Add(new CommandPaletteEntry("Find duplicate files", "Action", string.Empty, () =>
        {
            _files.OpenTab(FilesTab.Duplicates);
            RunOn(PageKeys.Files, _files.ScanActiveCommand);
        }));
        _allCommands.Add(new CommandPaletteEntry("Windows Defender quick scan", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.StartQuickScanCommand)));
        _allCommands.Add(new CommandPaletteEntry("Flush DNS resolver cache", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.FlushDnsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Network diagnostics and latency test", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.RunNetworkDiagnosticsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Check for Windows updates", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.CheckUpdatesCommand)));
        _allCommands.Add(new CommandPaletteEntry("Scan open windows (pop-ups)", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.ScanPopupsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Remove FPM hosts block", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.RemoveHostsBlockCommand)));
        _allCommands.Add(new CommandPaletteEntry("Refresh process list", "Action", string.Empty, () => RunOn(PageKeys.Process, _process.RefreshCommand)));
        _allCommands.Add(new CommandPaletteEntry("Scan app leftovers", "Action", string.Empty, () => RunOn(PageKeys.DeepUninstall, _deepUninstall.ScanLeftoversCommand)));
        _allCommands.Add(new CommandPaletteEntry("Refresh memory diagnostics", "Action", string.Empty, () => RunOn(PageKeys.Memory, _memory.RefreshCommand)));
        _allCommands.Add(new CommandPaletteEntry("Run readiness check", "Action", string.Empty, () => RunOn(PageKeys.Settings, _settingsPage.RunReadinessCheckCommand)));
        if (_settings.Current.WindowsDebloatEnabled)
        {
            _allCommands.Add(new CommandPaletteEntry("Review selected Windows debloat tweaks", "Action", string.Empty, () => RunOn(PageKeys.Debloat, _debloat.ReviewCommand)));
        }

        if (_settings.Current.AndroidDebloatEnabled)
        {
            _allCommands.Add(new CommandPaletteEntry("Open Android package manager", "Navigation", string.Empty, () => RunOn(PageKeys.Debloat, _debloat.ShowAndroidCommand)));
        }
        _allCommands.Add(new CommandPaletteEntry("Open whitelist folder", "Action", string.Empty, () => RunOn(PageKeys.Settings, _settingsPage.OpenWhitelistFolderCommand)));
        _allCommands.Add(new CommandPaletteEntry("Export settings", "Action", string.Empty, () => RunOn(PageKeys.Settings, _settingsPage.ExportSettingsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Import settings", "Action", string.Empty, () => RunOn(PageKeys.Settings, _settingsPage.ImportSettingsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Open quarantine folder", "Action", string.Empty, () => RunOn(PageKeys.Storage, _storage.OpenQuarantineFolderCommand)));
        _allCommands.Add(new CommandPaletteEntry("Open cleanup reports folder", "Action", string.Empty, () => RunOn(PageKeys.Storage, _storage.OpenReportsCommand)));
        _allCommands.Add(new CommandPaletteEntry("Open cleanup log folder", "Action", string.Empty, () => RunOn(PageKeys.Storage, _storage.OpenCleanupLogCommand)));
        _allCommands.Add(new CommandPaletteEntry("Refresh protection status", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.RefreshCommand)));
        _allCommands.Add(new CommandPaletteEntry("Refresh agent footprint", "Action", string.Empty, () => RunOn(PageKeys.Agents, _agents.RefreshCommand)));
        _allCommands.Add(new CommandPaletteEntry("Run download speed test", "Action", string.Empty, () => RunOn(PageKeys.Protection, _protection.RunSpeedTestCommand)));
        _allCommands.Add(new CommandPaletteEntry("Relieve selected memory apps", "Action", string.Empty, () => RunOn(PageKeys.Memory, _memory.RelieveSelectedCommand)));

        FilterCommands();
    }

    /// <summary>V8-17: the feature toggles update the rail and palette without a restart.</summary>
    private void ApplyDebloatFeatureVisibility()
    {
        bool enabled = DebloatFeatureGate.IsAnyEnabled(_settings.Current);
        _debloatNav.IsVisible = enabled;

        if (!enabled && SelectedPage?.Key == PageKeys.Debloat)
        {
            SelectPage(PageKeys.Home);
        }

        BuildCommandPalette();
    }

    /// <summary>V9-12: the Settings → Features toggle updates the rail and palette without a restart.</summary>
    private void ApplyAudioGuardFeatureVisibility()
    {
        bool enabled = _settings.Current.AudioGuardEnabled;
        _audioGuardNav.IsVisible = enabled;

        if (!enabled && SelectedPage?.Key == PageKeys.AudioGuard)
        {
            SelectPage(PageKeys.Home);
        }

        BuildCommandPalette();
    }

    private static void Invoke(IRelayCommand command)
    {
        if (command.CanExecute(null))
        {
            command.Execute(null);
        }
    }

    /// <summary>
    /// Navigates to a page and then runs its command. Navigation kicks off the page's refresh,
    /// and most page commands are gated on "not busy", so wait for the guard instead of
    /// silently dropping the action.
    /// </summary>
    private async void RunOn(string pageKey, IRelayCommand command)
    {
        try
        {
            SelectPage(pageKey);

            for (int attempt = 0; attempt < 20 && !command.CanExecute(null); attempt++)
            {
                await Task.Delay(150);
            }

            Invoke(command);
        }
        catch (Exception)
        {
            // A palette action must never take the shell down; the page reports its own errors.
        }
    }

    public string ProductName => AppInfo.ProductName;

    /// <summary>v8.2 V8-00b: shows the DEV badge only in a <c>--dev</c> instance.</summary>
    public bool IsDevInstance => AppInfo.IsDevInstance;

    public string VersionText => $"Version {AppInfo.Version}";

    [ObservableProperty]
    private bool _isExpandedSidebar;

    [ObservableProperty]
    private bool _isCompact;

    [ObservableProperty]
    private double _currentWindowWidth = ResponsiveLayout.DefaultWidth;

    public LayoutMode LayoutMode { get; private set; } = LayoutMode.Standard;

    /// <summary>The four items that fit the compact bottom bar; everything else is under More.</summary>
    public IReadOnlyList<NavigationItem> CompactPages { get; }

    public IRelayCommand<NavigationItem> NavigateToPageCommand { get; }

    public void UpdateResponsiveLayout(double width)
    {
        CurrentWindowWidth = width;
        LayoutMode = ResponsiveLayout.ModeFor(width);
        IsExpandedSidebar = LayoutMode == LayoutMode.Expanded;
        IsCompact = ResponsiveLayout.UsesBottomBar(LayoutMode);
    }

    private ViewModelBase _currentPage;
    public ViewModelBase CurrentPage
    {
        get => _currentPage;
        private set => SetProperty(ref _currentPage, value);
    }

    /// <summary>O10: the back arrow only shows away from Home.</summary>
    public bool IsSubPage => SelectedPage is not null && !string.Equals(SelectedPage.Key, PageKeys.Home, StringComparison.Ordinal);

    private NavigationItem _selectedPage;
    public NavigationItem SelectedPage
    {
        get => _selectedPage;
        set
        {
            if (value is null || ReferenceEquals(value, _selectedPage))
            {
                return;
            }

            if (!_isApplyingHistory)
            {
                _navigationHistory.Push(_selectedPage);
                GoBackCommand.NotifyCanExecuteChanged();
                GoForwardCommand.NotifyCanExecuteChanged();
            }

            SetProperty(ref _selectedPage, value);
            OnPropertyChanged(nameof(IsSubPage));
            CurrentPage = value.Page;

            if (_settings.Current.RememberLastPage)
            {
                _settings.Current.LastPageKey = value.Key;
                _settings.Save();
            }

            // First visit loads immediately; revisits refresh after the 260 ms transition so
            // data work never lands inside the incoming animation (U6).
            _ = value.Page.HasLoadedOnce
                ? ReloadAfterTransitionAsync(value.Page)
                : value.Page.EnsureLoadedAsync();
        }
    }

    public void GoBack()
    {
        if (!_navigationHistory.TryBack(_selectedPage, out NavigationItem? previous) ||
            previous is null)
        {
            return;
        }
        _isApplyingHistory = true;
        try
        {
            SelectedPage = previous;
        }
        finally
        {
            _isApplyingHistory = false;
        }

        GoBackCommand.NotifyCanExecuteChanged();
        GoForwardCommand.NotifyCanExecuteChanged();
    }

    private void BackToHome()
    {
        if (_navigationHistory.CanGoBack)
        {
            GoBack();
            return;
        }

        SelectPage(PageKeys.Home);
    }

    public void GoForward()
    {
        if (!_navigationHistory.TryForward(_selectedPage, out NavigationItem? next) ||
            next is null)
        {
            return;
        }
        _isApplyingHistory = true;
        try
        {
            SelectedPage = next;
        }
        finally
        {
            _isApplyingHistory = false;
        }

        GoBackCommand.NotifyCanExecuteChanged();
        GoForwardCommand.NotifyCanExecuteChanged();
    }

    private async Task RefreshCurrentAsync()
    {
        await CurrentPage.LoadAsync();
    }

    /// <summary>Called by the window once it is on screen.</summary>
    public Task LoadAsync() => CurrentPage.EnsureLoadedAsync();

    private static async Task ReloadAfterTransitionAsync(ViewModelBase page)
    {
        await Task.Delay(260);
        await page.LoadAsync();
    }

    /// <summary>W5/§4: show Home so the toolbar's Boost consent question can be answered.</summary>
    public void ShowHomeForBoostConsent() => SelectPage(PageKeys.Home);

    /// <summary>V8-20: the tray uses the same route resolver as the palette, including Memory.</summary>
    public void NavigateFromTray(string pageKey) => SelectPage(pageKey);

    private void SelectPage(string pageKey)
    {
        // Every old Memory route lands on the Process page's Memory tab.
        if (string.Equals(pageKey, PageKeys.Memory, StringComparison.Ordinal))
        {
            _process.ShowMemoryTab();
            pageKey = PageKeys.Process;
        }

        NavigationItem? target = Pages.Concat(SettingsItems).FirstOrDefault(i => i.Key == pageKey);

        if (target is not null)
        {
            SelectedPage = target;
        }
    }
}
