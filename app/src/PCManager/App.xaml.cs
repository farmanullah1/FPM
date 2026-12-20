// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Microsoft.Extensions.DependencyInjection;
using PCManager.Cli;
using PCManager.Core;
using PCManager.Core.Debloat;
using PCManager.Core.Diagnostics;
using PCManager.Core.Downloads;
using PCManager.Core.Models;
using PCManager.Core.Windows;
using PCManager.Motion;
using PCManager.Services;
using PCManager.Services.Diagnostics;
using PCManager.Services.Windows;
using MotionKit = PCManager.Motion.Motion;
using PCManager.Services.Abstractions;
using PCManager.Services.DependencyInjection;
using PCManager.Services.Feedback;
using PCManager.Services.Install;
using PCManager.Services.Notifications;
using PCManager.ViewModels;
using PCManager.Views;

namespace PCManager;

/// <summary>
/// Composition root.
///
/// Identity rules enforced here:
///   - AppUserModelID "FarmanullahPCManager.Desktop.8A4F2C1E" (separate taskbar identity),
///   - single-instance mutex "Global\FarmanullahPCManager_SingleInstance_8A4F2C1E",
///   - tray tooltip "Farmanullah PC Manager",
///   - all state under %LOCALAPPDATA%\FarmanullahPCManager.
/// No URI protocol is registered anywhere in the app.
/// </summary>
public partial class App : Application
{
    private ServiceProvider? _services;
    private Mutex? _singleInstance;
    private SingleInstanceChannel? _channel;
    private System.Windows.Forms.NotifyIcon? _tray;
    private System.Windows.Forms.ContextMenuStrip? _trayMenu;
    private bool _traySmoke;
    private bool _healthSmoke;
    private string? _healthShotDirectory;
    private string? _cleanupShotDirectory;
    private string? _processShotDirectory;
    private bool _cleanupSmoke;
    private bool _exitSmoke;
    private string _healthShotTheme = "light";
    private bool _toolbarOnly;
    private bool _background;
    private bool _isExiting;
    private bool _isDevMode;
    private bool _showingCrashDialog;

    /// <summary>V9-83: a download asked for on this process's command line, queued once the shell is up.</summary>
    private DownloadCliRequest? _cliDownload;
    private string _crashLogsFolder = Path.Combine(AppInfo.DefaultDataFolder, "logs");
    private UiThreadWatchdog? _watchdog;

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        // V8-21b: top-level windows do not inherit the shell's FlowDirection. Apply the current
        // language to every window as it loads, including dialogs and feature windows.
        EventManager.RegisterClassHandler(
            typeof(Window),
            FrameworkElement.LoadedEvent,
            new RoutedEventHandler((sender, _) =>
            {
                if (sender is Window window)
                {
                    PCManager.Localization.AppLocalization.ApplyFlowDirection(window);
                }
            }));

        // V8-21b: English copy is the neutral fallback in the Urdu build. RTL layout stays
        // mirrored, but paragraph direction for the fallback copy must stay LTR so words,
        // numbers and punctuation are not reordered by bidi.
        EventManager.RegisterClassHandler(
            typeof(System.Windows.Controls.TextBlock),
            FrameworkElement.LoadedEvent,
            new RoutedEventHandler((sender, _) =>
            {
                if (sender is System.Windows.Controls.TextBlock text)
                {
                    PCManager.Localization.AppLocalization.ApplyTextDirection(text);
                }
            }));

        EventManager.RegisterClassHandler(
            typeof(System.Windows.Controls.TextBox),
            FrameworkElement.LoadedEvent,
            new RoutedEventHandler((sender, _) =>
            {
                if (sender is System.Windows.Controls.TextBox text)
                {
                    PCManager.Localization.AppLocalization.ApplyTextDirection(text);
                }
            }));

        // V8-21b: controls created by templates or virtualization get a last-resort name.
        EventManager.RegisterClassHandler(
            typeof(FrameworkElement),
            FrameworkElement.LoadedEvent,
            new RoutedEventHandler((sender, _) =>
            {
                if (sender is FrameworkElement element)
                {
                    PCManager.Accessibility.AccessibilityNameBehavior.Apply(element);
                }
            }));

        EventManager.RegisterClassHandler(
            typeof(System.Windows.Controls.Primitives.Popup),
            FrameworkElement.LoadedEvent,
            new RoutedEventHandler((sender, _) =>
            {
                if (sender is FrameworkElement element)
                {
                    PCManager.Accessibility.AccessibilityNameBehavior.Apply(element);
                }
            }));

        // v8.2 V8-00b: --dev gets its own data root, mutex, pipe, AUMID and label. Without the
        // switch every value below is the production one, so nothing changes for the owner.
        DevInstanceOptions devInstance = DevInstanceOptions.Parse(
            e.Args, AppInfo.DefaultDataFolder);
        _isDevMode = devInstance.IsDev;
        AppInfo.UseDevIdentity(devInstance.IsDev);
        _crashLogsFolder = Path.Combine(AppInfo.DefaultDataFolder, "logs");
        ThemeService.Override = devInstance.ThemeOverride;
        ThemeService.HighContrastOverride = devInstance.IsDev && e.Args.Any(argument =>
            string.Equals(argument, "--high-contrast", StringComparison.OrdinalIgnoreCase));

        // Dev diagnostic: prove the tray menu routes without driving the user's mouse.
        _traySmoke = devInstance.IsDev && e.Args.Any(argument =>
            string.Equals(argument, "--tray-smoke", StringComparison.OrdinalIgnoreCase));

        // Dev diagnostic: open the health check window directly so its running and cancelled
        // states can be captured without driving the owner's mouse.
        _healthSmoke = devInstance.IsDev && e.Args.Any(argument =>
            string.Equals(argument, "--health-smoke", StringComparison.OrdinalIgnoreCase));

        // Dev diagnostic: open the Deep cleanup window and leave it up, so its UIA tree can be read.
        _cleanupSmoke = devInstance.IsDev && e.Args.Any(argument =>
            string.Equals(argument, "--cleanup-smoke", StringComparison.OrdinalIgnoreCase));
        // Dev diagnostic: show the exit question so its UIA tree can be measured, then cancel it.
        _exitSmoke = devInstance.IsDev && e.Args.Any(argument =>
            string.Equals(argument, "--exit-smoke", StringComparison.OrdinalIgnoreCase));

        // Dev diagnostic: render the live window to PNG offscreen, which also works while the
        // desktop is locked and hardware screen capture cannot read the display.
        _healthShotTheme = devInstance.ThemeOverride?.ToString().ToLowerInvariant() ?? "light";
        for (int index = 0; index + 1 < e.Args.Length; index++)
        {
            if (devInstance.IsDev && string.Equals(e.Args[index], "--health-shot", StringComparison.OrdinalIgnoreCase))
            {
                _healthShotDirectory = e.Args[index + 1];
            }

            if (devInstance.IsDev && string.Equals(e.Args[index], "--cleanup-shots", StringComparison.OrdinalIgnoreCase))
            {
                _cleanupShotDirectory = e.Args[index + 1];
            }

            if (devInstance.IsDev && string.Equals(e.Args[index], "--process-shots", StringComparison.OrdinalIgnoreCase))
            {
                _processShotDirectory = e.Args[index + 1];
            }
        }

        if (e.Args.Any(argument =>
                string.Equals(argument, "--exit", StringComparison.OrdinalIgnoreCase)))
        {
            SingleInstanceChannel.TrySendExit(
                SingleInstanceChannel.BuildPipeName(devInstance.PipeSuffix),
                TimeSpan.FromSeconds(3));
            Shutdown(0);
            return;
        }

        // V9-83: the IDM-style switches. A line without --download parses to nothing, so every other
        // switch keeps working exactly as before; a --download that cannot be honoured says why and
        // starts nothing rather than opening a window that silently dropped the link.
        if (DownloadCli.TryParse(e.Args, out DownloadCliRequest? cliDownload, out string? cliProblem))
        {
            _cliDownload = cliDownload;
        }
        else if (cliProblem is not null)
        {
            MessageBox.Show(
                cliProblem,
                AppInfo.ProductName,
                MessageBoxButton.OK,
                MessageBoxImage.Warning);
            Shutdown(1);
            return;
        }

        // Own taskbar group / notification identity.
        AppIdentity.ApplyAppUserModelId(AppInfo.AppUserModelId);

        // v7 §19: portable.flag or --portable puts every write under .\Data; nothing is moved or deleted.
        // A dev instance always uses its own root and never reads the owner's settings.
        PortableModeStatus portableMode = devInstance.IsDev
            ? new PortableModeStatus(
                false,
                devInstance.DataRoot,
                $"Dev instance: every write goes to {devInstance.DataRoot}.",
                "dev")
            : PortableModeResolver.Resolve(
                AppContext.BaseDirectory,
                AppInfo.DefaultDataFolder,
                e.Args,
                PortableModeResolver.ProbeWritable);
        AppInfo.UseDataFolder(portableMode.DataRoot);

        if (!TryAcquireSingleInstance())
        {
            // Another FPM owns the mutex (full UI or toolbar-only). Ask it to show itself (and
            // any Jump List surface requested on the command line), then leave. A command-line
            // download goes the same way, so the running instance queues it (V9-83).
            string? requestedSurface = PCManager.Core.Navigation.JumpListCatalog.ResolveStartupSurface(e.Args);
            string pipeName = SingleInstanceChannel.BuildPipeName(devInstance.PipeSuffix);
            TimeSpan handoffTimeout = TimeSpan.FromSeconds(3);
            bool forwarded = _cliDownload is { } pendingDownload
                ? SingleInstanceChannel.TrySendDownload(pipeName, handoffTimeout, pendingDownload)
                : SingleInstanceChannel.TrySendShow(pipeName, handoffTimeout, requestedSurface);
            Shutdown(forwarded ? 0 : 1);
            return;
        }

        // Explicit during startup so closing the splash cannot terminate the app; the shell
        // switches this back to OnMainWindowClose once it is visible.
        ShutdownMode = ShutdownMode.OnExplicitShutdown;

        var collection = new ServiceCollection();

        bool devFlag(string name) => AppInfo.IsDevInstance && e.Args.Any(argument =>
            string.Equals(argument, name, StringComparison.OrdinalIgnoreCase));

        collection.AddPCManagerServices(
            failBoostForDiagnostics: devFlag("--boost-fail"),
            slowBoostForDiagnostics: devFlag("--boost-slow"));

        // The data root was already applied above; services read the decision from here.
        collection.AddSingleton(portableMode);

        // WPF-only services.
        collection.AddSingleton<IThemeService, ThemeService>();
        collection.AddSingleton<ILanguageSwitchService, PCManager.Localization.LanguageSwitchService>();
        collection.AddSingleton<IMotionPolicy, AppMotionPolicy>();
        collection.AddSingleton<IFloatingToolbarHost, FloatingToolbarHost>();
        collection.AddSingleton<TourLauncher>();
        collection.AddSingleton<ITourLauncher>(sp => sp.GetRequiredService<TourLauncher>());
        collection.AddSingleton<TourViewModel>();
        collection.AddSingleton<HelpSheetViewModel>();
        collection.AddSingleton<IAiToolWindowService>(sp => new AiToolWindowService(
            () => sp.GetRequiredService<AiToolWindowViewModel>()));
        collection.AddSingleton<IUserConfirmationService, MessageBoxConfirmationService>();
        collection.AddSingleton<IFeedbackBundleService>(_ => new FeedbackBundleService());
        collection.AddSingleton<IImagePickerService, ImagePickerService>();
        collection.AddSingleton<PCManager.Services.Notifications.TrayNotificationService>();
        collection.AddSingleton<ITrayNotificationService>(sp =>
            sp.GetRequiredService<PCManager.Services.Notifications.TrayNotificationService>());
        collection.AddSingleton<PCManager.Services.Notifications.NotificationCenterService>();
        collection.AddSingleton<INotificationCenterService>(sp =>
            sp.GetRequiredService<PCManager.Services.Notifications.NotificationCenterService>());
        collection.AddSingleton<NotificationCenterViewModel>();
        collection.AddSingleton<UndoToastViewModel>();

        // V8-21c9c: low-battery and high-memory tray alerts; the tray applies the switch and quiet mode.
        collection.AddSingleton<IResourceAlertMonitor, PCManager.Services.Notifications.ResourceAlertMonitor>();

        // §7.6: one feature window per key, opened from the palette, the tray or a page's Pop-out.
        collection.AddSingleton<IFeatureWindowService>(sp => new FeatureWindowService(
            sp.GetRequiredService<ISettingsService>(),
            sp.GetRequiredService<IAppLogger>(),
            () => sp.GetRequiredService<HomeViewModel>(),
            () => sp.GetRequiredService<StorageViewModel>(),
            () => sp.GetRequiredService<HealthCheckViewModel>(),
            () => sp.GetRequiredService<DeepCleanupViewModel>(),
            () => sp.GetRequiredService<ProcessViewModel>(),
            () => sp.GetRequiredService<StartupPageViewModel>(),
            () => sp.GetRequiredService<DiskAnalysisViewModel>(),
            () => sp.GetRequiredService<FilesPageViewModel>(),
            () => sp.GetRequiredService<DeepUninstallViewModel>(),
            () => sp.GetRequiredService<AppUpdatesViewModel>(),
            () => sp.GetRequiredService<TroubleshootViewModel>(),
            () => sp.GetRequiredService<DownloadsViewModel>(),
            () => sp.GetRequiredService<AudioGuardViewModel>()));

        // V8-21c9: One system-wide shortcut (Ctrl+Alt+Shift+H) owned by the shell window.
        collection.AddSingleton<IGlobalHotkeyService>(sp => new GlobalHotkeyService(
            sp.GetRequiredService<IAppLogger>()));

        // V9-12: the rebindable Audio Guard mute chord (default Ctrl+Alt+M).
        collection.AddSingleton(sp => new PCManager.Services.Windows.AudioGuardHotkeyService(
            sp.GetRequiredService<IAppLogger>()));

        // One Boost run shared by Home and the floating toolbar (U7/W5).
        collection.AddSingleton<PCManager.Services.Boost.BoostCoordinator>();

        // One battery presenter shared by Home, the toolbar and Settings (T1).
        collection.AddSingleton<BatteryStatusViewModel>();
        collection.AddSingleton<TemperatureStatusViewModel>();
        collection.AddSingleton<PackageListViewModel>();
        collection.AddSingleton<AndroidPackageViewModel>();
        collection.AddSingleton<AndroidDebloatViewModel>();
        collection.AddSingleton<DebloatViewModel>();

        // Navigation is a broker so pages never reference the shell.
        collection.AddSingleton<NavigationService>();
        collection.AddSingleton<INavigationService>(sp => sp.GetRequiredService<NavigationService>());

        // §7.1: transient, because a new window runs its own check from the start.
        collection.AddTransient<HealthCheckViewModel>(sp => new HealthCheckViewModel(
            sp.GetRequiredService<IHealthCheckService>(),
            sp.GetRequiredService<IHealthScoreService>(),
            sp.GetRequiredService<ISettingsService>(),
            sp.GetRequiredService<IAppLogger>(),
            sp.GetService<ITrayNotificationService>(),
            () => MotionKit.Policy.AllowsTransforms));

        // §7.3: transient too, so every Deep cleanup window owns its scan and selection.
        collection.AddTransient<DeepCleanupViewModel>();

        // Page view models.
        collection.AddSingleton<HealthScoreViewModel>();
        collection.AddSingleton<BootTimeViewModel>();
        collection.AddSingleton<HomeViewModel>();
        collection.AddSingleton<ProtectionViewModel>();
        collection.AddSingleton<StorageMapViewModel>();
        collection.AddSingleton<GrowthWatchViewModel>();
        collection.AddSingleton<PrivacyViewModel>();
        collection.AddSingleton<StorageViewModel>();
        collection.AddSingleton<AppsViewModel>();
        collection.AddSingleton<DeepUninstallViewModel>();
        collection.AddSingleton<AppUpdatesViewModel>();
        collection.AddSingleton<ToolboxViewModel>();
        collection.AddTransient<AiToolWindowViewModel>();
        collection.AddSingleton<MemoryViewModel>();
        collection.AddSingleton<ProcessViewModel>();
        collection.AddSingleton<StartupPageViewModel>();
        collection.AddSingleton<TroubleshootViewModel>();
        collection.AddSingleton<RestoreViewModel>();
        collection.AddSingleton<AgentsViewModel>();
        collection.AddSingleton<FeedbackViewModel>();
        collection.AddSingleton<DiskAnalysisViewModel>();
        collection.AddSingleton<FilesPageViewModel>();
        collection.AddSingleton<DownloadsViewModel>();
        collection.AddSingleton<UndoCenterViewModel>();
        collection.AddSingleton<RulesViewModel>();
        collection.AddSingleton<SettingsViewModel>();
        collection.AddSingleton<AudioGuardViewModel>();

        collection.AddSingleton<MainViewModel>();
        collection.AddSingleton<MainWindow>();
        collection.AddTransient<OnboardingViewModel>();
        collection.AddTransient<OnboardingWindow>();

        // Floating toolbar window + its view model.
        collection.AddSingleton<FloatingToolbarViewModel>();
        collection.AddSingleton<FloatingToolbarWindow>();

        _services = collection.BuildServiceProvider();
        FeatureWindows.Current = _services.GetRequiredService<IFeatureWindowService>();

        // v8.2 §17.4: the setup only records the Start-menu choices; the first launch applies them
        // for the signed-in user, once, through the same services Settings uses.
        _ = InstallChoices.ApplyOnce(
            AppContext.BaseDirectory,
            _services.GetRequiredService<ISettingsService>(),
            _services.GetRequiredService<IAppStartupService>());

        // SH-03: follow the Windows app mode live. The watcher is process-wide; the service
        // decides whether the current choice is System before swapping anything.
        if (_services.GetService<IThemeService>() is ThemeService themeService)
        {
            IAppLogger? themeLog = _services.GetService<IAppLogger>();
            ThemeService.StartWatchingSystemPreference();
            ThemeService.SystemThemeChanged += () =>
            {
                themeLog?.Info("Windows app-mode change received; re-resolving the System theme.");
                themeService.RefreshFromSystem();
            };
        }

        // Hand-off channel: a second launch asks this process to show its window.
        _channel = new SingleInstanceChannel(
            SingleInstanceChannel.BuildPipeName(devInstance.PipeSuffix));
        _channel.ShowSurfaceRequested += OnShowSurfaceRequested;
        _channel.ExitRequested += OnExitRequested;
        _channel.DownloadRequested += OnDownloadRequested;
        _channel.Start();

        // One motion policy for the whole shell: system settings, app settings, power and RDP.
        MotionKit.UsePolicy(_services.GetRequiredService<IMotionPolicy>());

        // Debloat CLI shares the exact planner, engine and journal as the page.
        if (DebloatCommandLine.IsDebloatCommand(e.Args))
        {
            int exitCode = Task.Run(() => DebloatCli.RunAsync(
                    e.Args,
                    _services.GetRequiredService<PCManager.Services.Debloat.DebloatEngine>(),
                    _services.GetRequiredService<PCManager.Services.Debloat.IDebloatProfileService>(),
                    _services.GetRequiredService<ISettingsService>().Current.WindowsDebloatEnabled))
                .GetAwaiter()
                .GetResult();

            Environment.Exit(exitCode);
            return;
        }

        // Cleanup CLI shares the exact same engine as the UI. --scan deletes nothing;
        // --clean requires an explicit --ids list.
        if (CleanupCli.IsCleanupCommand(e.Args))
        {
            // Run on the thread pool: awaiting on the UI thread would capture the WPF
            // dispatcher context and deadlock before the first continuation.
            int exitCode = Task.Run(() => CleanupCli.RunAsync(
                    e.Args,
                    _services.GetRequiredService<ICleanupScanner>(),
                    _services.GetRequiredService<ICleanupCommandParser>(),
                    _services.GetRequiredService<ICleanupExecutor>(),
                    _services.GetRequiredService<ICleanupLog>(),
                    _services.GetRequiredService<IRestorePointService>()))
                .GetAwaiter()
                .GetResult();

            try
            {
                Console.Out.Flush();
            }
            catch
            {
                // No console attached.
            }

            Environment.Exit(exitCode);
            return;
        }

        // V9-12: --background starts the shell hidden so Audio Guard and its tray icon run with
        // no window on screen. It is the command the opt-in HKCU Run entry launches.
        _background = _cliDownload is null
            && e.Args.Any(argument =>
                string.Equals(argument, "--background", StringComparison.OrdinalIgnoreCase));

        // W3: lightweight mode — toolbar + tray only, no main window, no splash. A command-line
        // download needs the page that shows it, so that one case gets the full shell (V9-83).
        if (!_background
            && _cliDownload is null
            && e.Args.Any(argument =>
                string.Equals(argument, "--toolbar-only", StringComparison.OrdinalIgnoreCase)))
        {
            StartToolbarOnly("requested on the command line");
            return;
        }

        // Dev-only inventory review surface. Never shown in normal use.
        if (e.Args.Any(argument => string.Equals(argument, "--icon-gallery", StringComparison.OrdinalIgnoreCase)))
        {
            var gallery = new IconGalleryWindow(_services.GetRequiredService<IThemeService>());
            MainWindow = gallery;
            gallery.Show();
            return;
        }

        // Splash first, then the staged startup (settings -> services -> theme -> shell).
        _ = StartShellAsync(e.Args);
    }

    /// <summary>
    /// Global\... mutex: a machine-wide single-instance guard, entirely distinct from
    /// Microsoft PC Manager's, so the two utilities can run at the same time.
    /// </summary>
    private bool TryAcquireSingleInstance()
    {
        try
        {
            _singleInstance = new Mutex(initiallyOwned: true, AppInfo.SingleInstanceMutexName, out bool created);

            if (created)
            {
                return true;
            }

            _singleInstance.Dispose();
            _singleInstance = null;
            return false;
        }
        catch (UnauthorizedAccessException)
        {
            // A locked-down token cannot create a Global object; fall back to a session name.
            _singleInstance = new Mutex(initiallyOwned: true, "FarmanullahPCManager_SingleInstance_8A4F2C1E", out bool created);
            return created;
        }
    }

    /// <summary>V8-20: every tray page route shows the shell and lands on the named page.</summary>
    private void OpenPageFromTray(string pageKey)
    {
        RequestShow();

        if (MainWindow?.DataContext is not MainViewModel shell)
        {
            return;
        }

        shell.NavigateFromTray(pageKey);
    }

    private void AddTrayPageRoutes(System.Windows.Forms.ToolStripItemCollection items)
    {
        ISettingsService? settings = _services?.GetService<ISettingsService>();
        bool debloatEnabled = settings is not null &&
            DebloatFeatureGate.IsAnyEnabled(settings.Current);

        bool audioGuardEnabled = settings is not null && settings.Current.AudioGuardEnabled;

        foreach (TrayRoute route in TrayRoutes.Pages)
        {
            if (string.Equals(route.Key, PageKeys.Debloat, StringComparison.Ordinal) &&
                !debloatEnabled)
            {
                continue;
            }

            if (string.Equals(route.Key, PageKeys.AudioGuard, StringComparison.Ordinal) &&
                !audioGuardEnabled)
            {
                continue;
            }

            items.Add(
                route.Label,
                IconRasterizer.ToBitmap(route.IconKey, 16),
                (_, _) => OpenPageFromTray(route.Key));
        }
    }

    private static void AddTrayWindowRoutes(System.Windows.Forms.ToolStripItemCollection items)
    {
        foreach (TrayRoute route in TrayRoutes.Windows)
        {
            items.Add(
                route.Label,
                IconRasterizer.ToBitmap(route.IconKey, 16),
                (_, _) => FeatureWindows.Show(route.Key));
        }
    }

    private void CreateTrayIcon(bool toolbarOnly = false)
    {
        try
        {
            _tray = new System.Windows.Forms.NotifyIcon
            {
                Icon = LoadTrayIcon() ?? System.Drawing.SystemIcons.Shield,
                Text = AppInfo.ProductName, // shell tooltip, max 63 characters
                Visible = true
            };

            var menu = new System.Windows.Forms.ContextMenuStrip();
            menu.Items.Add("Open FPM", IconRasterizer.ToBitmap("Logo", 16), (_, _) => RequestShow());

            if (!toolbarOnly)
            {
                menu.Items.Add("Boost now", IconRasterizer.ToBitmap("Memory", 16),
                    async (_, _) => await TrayBoostAsync());

                var pages = new System.Windows.Forms.ToolStripMenuItem("Pages");
                AddTrayPageRoutes(pages.DropDownItems);
                menu.Items.Add(pages);
            }

            // §7.6: feature windows survive the hidden main window, so they stay on the tray in
            // both full and toolbar-only runs.
            var windows = new System.Windows.Forms.ToolStripMenuItem("Windows");
            AddTrayWindowRoutes(windows.DropDownItems);
            menu.Items.Add(windows);

            if (toolbarOnly)
            {
                menu.Items.Add("Hide toolbar", IconRasterizer.ToBitmap("Toolbox", 16), (_, _) => HideToolbarFromTray());
            }

            menu.Items.Add(new System.Windows.Forms.ToolStripSeparator());
            menu.Items.Add("Exit", null, (_, _) => RequestExit());
            _trayMenu = menu;
            _tray.ContextMenuStrip = menu;
            _tray.DoubleClick += (_, _) => RequestShow();
            if (_services?.GetService<PCManager.Services.Notifications.TrayNotificationService>() is { } notifications)
            {
                notifications.BalloonClicked -= OnTrayBalloonClicked;
                notifications.BalloonClicked += OnTrayBalloonClicked;
                notifications.Attach(_tray);
            }
            ThemeService.ThemeApplied += UpdateTrayIcon;
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Tray icon creation failed.", ex);
        }
    }

    /// <summary>
    /// Dev-only smoke check for §7.1: hides the shell and opens the health check window, so the
    /// running, cancelled and completed states can be observed on their real surface.
    /// </summary>
    private void RunHealthSmoke()
    {
        try
        {
            MainWindow?.Hide();
            FeatureWindows.Show(FeatureSurfaces.HealthCheck);
            _services?.GetService<IAppLogger>()?.Info("Health smoke: shell hidden; health check opened.");

            if (_healthShotDirectory is not null)
            {
                _ = CaptureHealthStatesAsync(_healthShotDirectory);
            }
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Health smoke failed.", ex);
        }
    }

    /// <summary>
    /// Dev-only §7.1 evidence: renders the live view at running, cancelled and minimum size. The
    /// render comes from the arranged visual tree, so it does not depend on desktop composition.
    /// </summary>
    private async Task CaptureHealthStatesAsync(string directory)
    {
        try
        {
            Directory.CreateDirectory(directory);
            await Task.Delay(1200);

            FeatureWindow? window = Windows.OfType<FeatureWindow>()
                .FirstOrDefault(candidate => candidate.Surface.Key == FeatureSurfaces.HealthCheck);
            HealthCheckView? view = window is null ? null : FindChild<HealthCheckView>(window);

            if (window is null || view is null)
            {
                _services?.GetService<IAppLogger>()?.Info("Health shot: window or view not found.");
                return;
            }

            // The saved placement may have been left at the minimum size by an earlier run;
            // the card's default is 940x560, so capture the primary state at that size.
            window.Width = 940;
            window.Height = 560;
            await Task.Delay(350);

            SaveVisual(view, Path.Combine(directory, $"v806b-{_healthShotTheme}-running.png"));
            _services?.GetService<IAppLogger>()?.Info(
                $"Health shot: running {view.ActualWidth}x{view.ActualHeight} in {directory}.");

            if (view.DataContext is HealthCheckViewModel viewModel)
            {
                viewModel.Cancel();

                // Space cleanup can take a moment to stop; capture only once the partial report
                // has actually been applied, so the shot shows Incomplete and not Stopping.
                for (int wait = 0; wait < 40 && !viewModel.HasFinished; wait++)
                {
                    await Task.Delay(150);
                }
            }

            await Task.Delay(350);
            SaveVisual(view, Path.Combine(directory, $"v806b-{_healthShotTheme}-cancelled.png"));

            window.Width = 640;
            window.Height = 480;
            await Task.Delay(450);
            SaveVisual(view, Path.Combine(directory, $"v806b-{_healthShotTheme}-min.png"));

            // V8-06c: re-run to completion, then capture the result cards and the Report tab.
            window.Width = 940;
            window.Height = 560;

            if (view.DataContext is HealthCheckViewModel resultViewModel)
            {
                // Let the cancelled run finish unwinding first, or the guard in StartAsync drops
                // the re-run and the shot keeps showing the incomplete result.
                for (int wait = 0; wait < 40 && resultViewModel.IsRunning; wait++)
                {
                    await Task.Delay(150);
                }

                resultViewModel.CheckAgainCommand.Execute(null);

                for (int wait = 0; wait < 260; wait++)
                {
                    await Task.Delay(150);
                    if (resultViewModel.HasFinished)
                    {
                        break;
                    }
                }

                await Task.Delay(800);
                SaveVisual(view, Path.Combine(directory, $"v806c-{_healthShotTheme}-result.png"));
                SaveVisual(view, Path.Combine(directory, $"v806c2-{_healthShotTheme}-result.png"));

                // V8-06c2: the ticked cards open the Deep cleanup window in From Health check mode.
                resultViewModel.OptimizeCommand.Execute(null);
                await Task.Delay(900);

                FeatureWindow? cleanupWindow = null;
                Views.Cleanup.DeepCleanupView? cleanupView = null;

                for (int wait = 0; wait < 40; wait++)
                {
                    cleanupWindow = Windows.OfType<FeatureWindow>()
                        .FirstOrDefault(candidate => candidate.Surface.Key == FeatureSurfaces.DeepCleanup);
                    cleanupView = cleanupWindow is null
                        ? null
                        : FindChild<Views.Cleanup.DeepCleanupView>(cleanupWindow);

                    if (cleanupView?.DataContext is DeepCleanupViewModel { HasGroups: true })
                    {
                        break;
                    }

                    await Task.Delay(150);
                }

                if (cleanupWindow is not null && cleanupView is not null)
                {
                    cleanupWindow.Width = 560;
                    cleanupWindow.Height = 760;
                    await Task.Delay(450);
                    SaveVisual(cleanupView, Path.Combine(directory, $"v806c2-{_healthShotTheme}-handoff.png"));
                    cleanupWindow.Close();
                    await Task.Delay(300);
                }

                resultViewModel.ShowReportCommand.Execute(null);
                await Task.Delay(450);
                SaveVisual(view, Path.Combine(directory, $"v806c-{_healthShotTheme}-report.png"));

                resultViewModel.ShowSummaryCommand.Execute(null);
                window.Width = 640;
                window.Height = 480;
                await Task.Delay(450);
                SaveVisual(view, Path.Combine(directory, $"v806c-{_healthShotTheme}-result-min.png"));
            }

            // The Home tile reads the last-check record the run just saved.
            window.Close();
            if (MainWindow is { } shell)
            {
                shell.Show();
                await Task.Delay(900);
                SaveVisual(shell, Path.Combine(directory, $"v806c-{_healthShotTheme}-home.png"));
            }

            _services?.GetService<IAppLogger>()?.Info(
                "Health shot: running, cancelled, min, result, report and Home rendered.");
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Health shot failed.", ex);
        }
    }

    private static void SaveVisual(FrameworkElement element, string path)
    {
        element.UpdateLayout();

        if (element.ActualWidth <= 0 || element.ActualHeight <= 0)
        {
            return;
        }


        DpiScale dpi = VisualTreeHelper.GetDpi(element);
        var bitmap = new RenderTargetBitmap(
            (int)Math.Ceiling(element.ActualWidth * dpi.DpiScaleX),
            (int)Math.Ceiling(element.ActualHeight * dpi.DpiScaleY),
            96 * dpi.DpiScaleX,
            96 * dpi.DpiScaleY,
            PixelFormats.Pbgra32);

        bitmap.Render(element);

        var encoder = new PngBitmapEncoder();
        encoder.Frames.Add(BitmapFrame.Create(bitmap));

        using FileStream stream = File.Create(path);
        encoder.Save(stream);
    }

    /// <summary>Dev-only §7.4 evidence: opens the Process page without driving the owner's mouse.</summary>
    private void RunProcessShots()
    {
        try
        {
            if (_services?.GetService<MainViewModel>() is not { } shell
                || _processShotDirectory is null)
            {
                return;
            }

            MainWindow?.Show();
            NavigationItem? page = shell.Pages.FirstOrDefault(item => item.Key == PageKeys.Process);

            if (page is not null)
            {
                shell.NavigateToPageCommand.Execute(page);
            }

            _ = CaptureProcessStatesAsync(_processShotDirectory);
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Process shot failed to open.", ex);
        }
    }

    /// <summary>Renders the Apps, Background and Memory tabs from the live tree at two widths.</summary>
    private async Task CaptureProcessStatesAsync(string directory)
    {
        try
        {
            Directory.CreateDirectory(directory);
            await Task.Delay(1200);

            if (MainWindow is not { } window
                || window.DataContext is not MainViewModel
                || _services?.GetService<ProcessViewModel>() is not { } process)
            {
                _services?.GetService<IAppLogger>()?.Info("Process shot: window or view model not found.");
                return;
            }

            // A saved maximized state would ignore Width/Height; the shots need both widths.
            window.WindowState = WindowState.Normal;
            window.Width = 1280;
            window.Height = 800;
            await Task.Delay(500);
            SaveVisual(window, Path.Combine(directory, $"v807-{_healthShotTheme}-apps.png"));

            process.SelectTabCommand.Execute(ProcessViewModel.BackgroundTab);
            await Task.Delay(400);
            SaveVisual(window, Path.Combine(directory, $"v807-{_healthShotTheme}-background.png"));

            process.ShowMemoryTab();
            await Task.Delay(900);
            SaveVisual(window, Path.Combine(directory, $"v807-{_healthShotTheme}-memory.png"));

            process.SelectTabCommand.Execute(ProcessViewModel.AppsTab);
            window.Width = 640;
            window.Height = 680;
            await Task.Delay(500);
            SaveVisual(window, Path.Combine(directory, $"v807-{_healthShotTheme}-apps-640.png"));

            _services?.GetService<IAppLogger>()?.Info("Process shot: apps, background, memory and 640 px rendered.");
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Process shot failed.", ex);
        }
    }

    /// <summary>Dev-only §7.3 evidence: opens the Deep cleanup window without driving the owner's mouse.</summary>
    private void RunCleanupShots()
    {
        try
        {
            MainWindow?.Hide();
            FeatureWindows.Show(FeatureSurfaces.DeepCleanup);

            if (_cleanupShotDirectory is not null)
            {
                _ = CaptureCleanupStatesAsync(_cleanupShotDirectory);
            }
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Deep cleanup shot failed to open.", ex);
        }
    }

    /// <summary>
    /// Renders the measured results, the review sheet and the minimum size from the arranged visual
    /// tree, so the evidence does not depend on desktop composition.
    /// </summary>
    private async Task CaptureCleanupStatesAsync(string directory)
    {
        try
        {
            Directory.CreateDirectory(directory);
            await Task.Delay(600);

            FeatureWindow? window = Windows.OfType<FeatureWindow>()
                .FirstOrDefault(candidate => candidate.Surface.Key == FeatureSurfaces.DeepCleanup);
            Views.Cleanup.DeepCleanupView? view = window is null
                ? null
                : FindChild<Views.Cleanup.DeepCleanupView>(window);

            if (window is null || view is null || view.DataContext is not DeepCleanupViewModel viewModel)
            {
                _services?.GetService<IAppLogger>()?.Info("Deep cleanup shot: window or view not found.");
                return;
            }

            window.Width = 560;
            window.Height = 760;

            for (int wait = 0; wait < 200 && viewModel.IsScanning; wait++)
            {
                await Task.Delay(150);
            }

            await Task.Delay(500);
            SaveVisual(view, Path.Combine(directory, $"v808a-{_healthShotTheme}-results.png"));

            viewModel.ReviewCommand.Execute(null);
            await Task.Delay(400);
            SaveVisual(view, Path.Combine(directory, $"v808a-{_healthShotTheme}-review.png"));
            viewModel.BackCommand.Execute(null);

            window.Width = 460;
            window.Height = 640;
            await Task.Delay(600);
            SaveVisual(view, Path.Combine(directory, $"v808a-{_healthShotTheme}-min.png"));

            // V8-08b: the polished review sheet and the Advanced tab, maximized to 1280x800 first.
            window.Width = 1280;
            window.Height = 800;
            await Task.Delay(600);
            viewModel.ReviewCommand.Execute(null);
            await Task.Delay(400);
            SaveVisual(view, Path.Combine(directory, $"v808b-{_healthShotTheme}-sheet.png"));
            viewModel.BackCommand.Execute(null);

            viewModel.ShowSection(Core.Cleanup.CleanupWindowSection.Advanced);
            await Task.Delay(700);
            SaveVisual(view, Path.Combine(directory, $"v808b-{_healthShotTheme}-advanced.png"));
            viewModel.ShowSection(Core.Cleanup.CleanupWindowSection.Cleanup);

            string groups = string.Join(" | ", viewModel.Groups.Select(group => $"{group.Title} {group.SizeText}"));
            _services?.GetService<IAppLogger>()?.Info(
                $"Deep cleanup shot: {viewModel.SelectedCount} selected, {viewModel.Groups.Count} group(s): {groups}.");

            window.Close();
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Deep cleanup shot failed.", ex);
        }
    }

    private static T? FindChild<T>(DependencyObject parent)
        where T : DependencyObject
    {
        for (int index = 0; index < VisualTreeHelper.GetChildrenCount(parent); index++)
        {
            DependencyObject child = VisualTreeHelper.GetChild(parent, index);

            if (child is T match)
            {
                return match;
            }

            T? nested = FindChild<T>(child);
            if (nested is not null)
            {
                return nested;
            }
        }

        return null;
    }

    /// <summary>Dev-only: show the exit question without exiting, so UIA can measure it.</summary>
    private void RunExitSmoke()
    {
        if (!_exitSmoke || MainWindow is not { } window)
        {
            return;
        }

        var dialog = new ExitDialog { Owner = window };
        dialog.Show();
        _services?.GetService<IAppLogger>()?.Info("Exit smoke: exit dialog shown.");
    }

    /// <summary>
    /// Dev-only smoke check for the tray routes: hides the main window and performs the tray menu
    /// items for the feature windows, so the run proves the tray path while the shell is hidden.
    /// </summary>
    private void RunTraySmoke()
    {
        if (!_traySmoke || _trayMenu is null || MainWindow is not { } window)
        {
            return;
        }

        IAppLogger? logger = _services?.GetService<IAppLogger>();
        MainViewModel? shell = window.DataContext as MainViewModel;
        window.Hide();
        logger?.Info("Tray smoke: main window hidden.");

        System.Windows.Forms.ToolStripMenuItem? pages = _trayMenu.Items
            .OfType<System.Windows.Forms.ToolStripMenuItem>()
            .FirstOrDefault(candidate => candidate.Text == "Pages");
        System.Windows.Forms.ToolStripMenuItem? windows = _trayMenu.Items
            .OfType<System.Windows.Forms.ToolStripMenuItem>()
            .FirstOrDefault(candidate => candidate.Text == "Windows");

        if (pages is null || windows is null || shell is null)
        {
            logger?.Info("Tray smoke: Pages, Windows or the shell was not available.");
            return;
        }

        foreach (TrayRoute route in TrayRoutes.Pages)
        {
            System.Windows.Forms.ToolStripItem? item = pages.DropDownItems
                .OfType<System.Windows.Forms.ToolStripItem>()
                .FirstOrDefault(candidate => candidate.Text == route.Label);

            if (item is null)
            {
                logger?.Info($"Tray smoke: page route '{route.Label}' is absent (feature off or unsupported).");
                continue;
            }

            item.PerformClick();
            string expected = string.Equals(route.Key, PageKeys.Memory, StringComparison.Ordinal)
                ? PageKeys.Process
                : route.Key;
            bool matched = string.Equals(shell.SelectedPage?.Key, expected, StringComparison.Ordinal);
            logger?.Info(
                $"Tray smoke: page '{route.Label}' -> {shell.SelectedPage?.Key ?? "none"} " +
                (matched ? "OK" : "MISMATCH") + ".");
            window.Hide();
        }

        foreach (TrayRoute route in TrayRoutes.Windows)
        {
            System.Windows.Forms.ToolStripItem? item = windows.DropDownItems
                .OfType<System.Windows.Forms.ToolStripItem>()
                .FirstOrDefault(candidate => candidate.Text == route.Label);

            if (item is null)
            {
                logger?.Info($"Tray smoke: window route '{route.Label}' is missing.");
                continue;
            }

            item.PerformClick();
            bool open = FeatureWindows.Current?.IsOpen(route.Key) == true;
            logger?.Info($"Tray smoke: window '{route.Label}' open={open}.");
            FeatureWindows.Current?.CloseAll();
        }

        logger?.Info("Tray smoke: route audit complete.");
    }

    internal void RequestShow()
    {
        if (_toolbarOnly)
        {
            HandOffToFullUi();
            return;
        }

        ShowMainWindow();
    }

    /// <summary>Tray Exit (W3): ask or remember, then exit all, or exit and leave the toolbar running.</summary>
    private void RequestExit()
    {
        IAppLogger? logger = _services?.GetService<IAppLogger>();
        ISettingsService? settings = _services?.GetService<ISettingsService>();

        if (settings is null)
        {
            ExitNow();
            return;
        }

        bool toolbarEnabled = settings.Current.ShowFloatingToolbar;
        ExitAction action = AppLifetimePolicy.DecideExit(
            settings.Current.ExitPreference, toolbarEnabled, _toolbarOnly);

        if (action == ExitAction.Prompt)
        {
            var dialog = new ExitDialog();
            dialog.ShowDialog();

            if (dialog.Choice is null)
            {
                return;
            }

            action = dialog.Choice.Value;

            if (dialog.Remember)
            {
                settings.Current.ExitPreference = action == ExitAction.ExitAll
                    ? ExitPreference.ExitAll
                    : ExitPreference.ExitKeepToolbar;
                settings.Save();
            }
        }

        if (action == ExitAction.ExitKeepToolbar && !_toolbarOnly)
        {
            settings.Current.ShowFloatingToolbar = true;
            settings.Save();
            logger?.Info("Exit requested: keeping the toolbar in a separate toolbar-only process.");
            ReleaseInstanceResources();
            StartToolbarOnlyProcess();
            _isExiting = true;
            Shutdown();
            return;
        }

        if (_toolbarOnly)
        {
            // Exiting toolbar-only mode turns the toolbar setting off so it does not reappear silently.
            settings.Current.ShowFloatingToolbar = false;
            settings.Save();
        }

        ExitNow();
    }

    private void ExitNow()
    {
        _isExiting = true;
        Shutdown();
    }

    private static void StartToolbarOnlyProcess()
    {
        string? executable = Environment.ProcessPath;

        if (string.IsNullOrWhiteSpace(executable))
        {
            return;
        }

        Process.Start(new ProcessStartInfo(executable, "--toolbar-only")
        {
            UseShellExecute = true,
        });
    }

    /// <summary>Toolbar-only (or a hidden window) asked to open the full UI: hand over and leave.</summary>
    private void HandOffToFullUi(string? surfaceKey = null)
    {
        _services?.GetService<IAppLogger>()?.Info("Hand-off: starting the full UI and ending toolbar-only mode.");
        ReleaseInstanceResources();

        string? executable = Environment.ProcessPath;

        if (!string.IsNullOrWhiteSpace(executable))
        {
            string? cliFlag = PCManager.Core.Navigation.JumpListCatalog.ResolveCliFlag(surfaceKey);
            string launchArgs = cliFlag is null ? "--no-splash" : $"--no-splash {cliFlag}";
            if (AppInfo.IsDevInstance)
            {
                launchArgs = "--dev " + launchArgs;
            }
            Process.Start(new ProcessStartInfo(executable, launchArgs)
            {
                UseShellExecute = true,
            });
        }

        _isExiting = true;
        Shutdown();
    }

    /// <summary>Builds the command line a new process needs to reopen with this download waiting.</summary>
    private void HandOffToFullUi(DownloadCliRequest download)
    {
        _services?.GetService<IAppLogger>()?.Info(
            "Hand-off: starting the full UI for a command-line download and ending toolbar-only mode.");
        ReleaseInstanceResources();

        string? executable = Environment.ProcessPath;

        if (!string.IsNullOrWhiteSpace(executable))
        {
            Process.Start(new ProcessStartInfo(executable, $"--no-splash {DownloadCli.BuildArguments(download)}")
            {
                UseShellExecute = true,
            });
        }

        _isExiting = true;
        Shutdown();
    }

    private void HideToolbarFromTray()
    {
        if (_services?.GetService<ISettingsService>() is { } settings)
        {
            settings.Current.ShowFloatingToolbar = false;
            settings.Save();
        }

        _services?.GetService<IFloatingToolbarHost>()?.Hide();
        _services?.GetService<IAppLogger>()?.Info("Toolbar hidden from the tray; the icon stays for Open FPM and Exit.");
    }

    private void ReleaseInstanceResources()
    {
        _channel?.Dispose();
        _channel = null;

        if (_singleInstance is not null)
        {
            try { _singleInstance.ReleaseMutex(); } catch { /* not owned */ }
            _singleInstance.Dispose();
            _singleInstance = null;
        }
    }

    private void OnTrayBalloonClicked(NotificationKind kind)
    {
        NotificationBalloonTarget target = NotificationBalloonRoute.Resolve(kind);
        Dispatcher.BeginInvoke(new Action(() =>
        {
            if (!string.IsNullOrWhiteSpace(target.FeatureSurfaceKey))
            {
                if (_toolbarOnly)
                {
                    HandOffToFullUi(target.FeatureSurfaceKey);
                    return;
                }

                FeatureWindows.Show(target.FeatureSurfaceKey);
                return;
            }

            if (!string.IsNullOrWhiteSpace(target.PageKey))
            {
                OpenPageFromTray(target.PageKey);
            }
        }));
    }

    private void OnShowSurfaceRequested(string? surfaceKey)
    {
        _services?.GetService<IAppLogger>()?.Info(
            "Single-instance hand-off received; showing FPM instead of starting a second process.");

        Dispatcher.BeginInvoke(new Action(() =>
        {
            if (_toolbarOnly)
            {
                HandOffToFullUi(surfaceKey);
                return;
            }

            ShowMainWindow();
            if (!string.IsNullOrWhiteSpace(surfaceKey))
            {
                FeatureWindows.Show(surfaceKey);
            }
        }));
    }

    private void OnExitRequested()
    {
        _services?.GetService<IAppLogger>()?.Info(
            "Installer or uninstaller requested a graceful FPM shutdown.");
        Dispatcher.BeginInvoke(new Action(ExitNow));
    }

    /// <summary>
    /// V9-83: a second process handed over a link. It is queued on the Downloads page — the same
    /// panel and the same command the user would use — so the result is visible, not a silent add.
    /// </summary>
    private void OnDownloadRequested(DownloadCliRequest request)
    {
        _services?.GetService<IAppLogger>()?.Info(
            "Command-line download hand-off received; queueing it instead of starting a second process.");

        Dispatcher.BeginInvoke(new Action(() =>
        {
            if (_toolbarOnly)
            {
                HandOffToFullUi(request);
                return;
            }

            OpenPageFromTray(PageKeys.Downloads);
            _ = QueueCommandLineDownloadAsync(request);
        }));
    }

    /// <summary>
    /// Queues the link through the page's own view model and reports through it. A missing engine is
    /// the page's "Unavailable" sentence, not an exception here.
    /// </summary>
    private async Task QueueCommandLineDownloadAsync(DownloadCliRequest request)
    {
        try
        {
            DownloadsViewModel? downloads = _services?.GetService<DownloadsViewModel>();
            if (downloads is null)
            {
                return;
            }

            await downloads
                .AddFromCommandLineAsync(request.Url, request.Folder, request.FileName)
                .ConfigureAwait(true);
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            _services?.GetService<IAppLogger>()?.Error(
                "The command-line download could not be queued.", ex);
        }
    }

    /// <summary>Main window close (W3): hide to tray while the toolbar runs, otherwise exit.</summary>
    private void OnMainWindowClosing(object? sender, CancelEventArgs e)
    {
        if (_isExiting || sender is not Window window)
        {
            return;
        }

        ISettingsService? settings = _services?.GetService<ISettingsService>();

        CloseAction action = settings is null
            ? CloseAction.Exit
            : AppLifetimePolicy.DecideClose(
                settings.Current.CloseToTray, settings.Current.ShowFloatingToolbar, _isExiting);

        if (action == CloseAction.HideToTray)
        {
            e.Cancel = true;
            window.Hide();
            _services?.GetService<IAppLogger>()?.Info(
                "Main window closed to the tray; the toolbar keeps FPM running.");
            return;
        }

        _isExiting = true;
    }

    /// <summary>
    /// SH-03: the tray icon follows the palette. Icon3D renders the same logo with the current
    /// light/dark palette, so the taskbar gets a legible icon in both modes.
    /// </summary>
    private System.Drawing.Icon? LoadTrayIcon()
    {
        try
        {
            System.Drawing.Bitmap? bitmap = IconRasterizer.ToBitmap("Logo", 16);
            if (bitmap is not null)
            {
                return System.Drawing.Icon.FromHandle(bitmap.GetHicon());
            }

            string? executable = Environment.ProcessPath;
            return executable is null
                ? null
                : System.Drawing.Icon.ExtractAssociatedIcon(executable);
        }
        catch
        {
            return null;
        }
    }

    /// <summary>Re-renders the tray icon after a theme swap (SH-03).</summary>
    private void UpdateTrayIcon(bool dark)
    {
        if (_tray is null)
        {
            return;
        }

        try
        {
            _tray.Icon = LoadTrayIcon() ?? System.Drawing.SystemIcons.Shield;
            _services?.GetService<IAppLogger>()?.Info(
                $"Tray icon refreshed for the {(dark ? "dark" : "light")} theme.");
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Tray icon refresh failed.", ex);
        }
    }

    private void ShowMainWindow()
    {
        if (MainWindow is null)
        {
            return;
        }

        MainWindow.Show();

        if (MainWindow.WindowState == WindowState.Minimized)
        {
            MainWindow.WindowState = WindowState.Normal;
        }

        MainWindow.Activate();

        StartStabilityMonitoring();
    }

    private bool _forceCrashScheduled;

    /// <summary>V9-91: starts the UI-thread watchdog once, and the dev-only forced crash check.</summary>
    private void StartStabilityMonitoring()
    {
        if (_services?.GetService<IAppLogger>() is { } watchdogLogger)
        {
            _watchdog ??= new UiThreadWatchdog(action => Dispatcher.BeginInvoke(action), watchdogLogger);
        }

        if (_forceCrashScheduled || !_isDevMode)
        {
            return;
        }

        if (!Environment.GetCommandLineArgs().Any(a => string.Equals(a, "--force-crash", StringComparison.OrdinalIgnoreCase)))
        {
            return;
        }

        _forceCrashScheduled = true;
        var crashTimer = new System.Windows.Threading.DispatcherTimer
        {
            Interval = TimeSpan.FromMilliseconds(250),
        };
        crashTimer.Tick += (_, _) =>
        {
            crashTimer.Stop();
            throw new InvalidOperationException("V9-91 forced crash verification.");
        };
        crashTimer.Start();
    }

    private async Task TrayBoostAsync()
    {
        if (_services?.GetService<IPcBoostService>() is not { } boost)
        {
            return;
        }

        try
        {
            var trim = await boost.OptimizeAsync();
            _services?.GetService<ITrayNotificationService>()?.Notify(
                NotificationKind.Boost,
                "Boost finished",
                $"{trim.WorkingSetsTrimmed} working sets trimmed. Available memory {trim.AvailableDeltaText}.");
        }
        catch (Exception ex)
        {
            _services?.GetService<IAppLogger>()?.Error("Tray boost failed.", ex);
        }
    }

    /// <summary>
    /// Diagnostics switch (off by default): PCMANAGER_TRACE=&lt;file&gt; records WPF binding
    /// warnings there; unhandled exceptions always go to the app log.
    /// </summary>
    private void EnableDiagnostics()
    {
        string? path = Environment.GetEnvironmentVariable("PCMANAGER_TRACE");

        if (!string.IsNullOrWhiteSpace(path))
        {
            try
            {
                PresentationTraceSources.Refresh();
                var listener = new TextWriterTraceListener(path) { TraceOutputOptions = TraceOptions.None };
                PresentationTraceSources.DataBindingSource.Listeners.Add(listener);
                PresentationTraceSources.DataBindingSource.Switch.Level = SourceLevels.Warning;
                PresentationTraceSources.ResourceDictionarySource.Listeners.Add(listener);
                PresentationTraceSources.ResourceDictionarySource.Switch.Level = SourceLevels.Warning;
                Trace.AutoFlush = true;
                listener.Flush();
            }
            catch
            {
                // Diagnostics must never prevent the app from starting.
            }
        }

        DispatcherUnhandledException += (_, args) =>
        {
            string location = args.Exception is XamlParseException parse
                ? $" at line {parse.LineNumber}, position {parse.LinePosition}"
                : string.Empty;
            _services?.GetService<IAppLogger>()?.Error($"Unhandled UI exception{location}.", args.Exception);

            if (_showingCrashDialog)
            {
                args.Handled = true;
                return;
            }

            _showingCrashDialog = true;
            try
            {
                string report = CrashReportFormatter.FormatRedacted("DispatcherUnhandledException", args.Exception);
                string? savedPath = null;
                try
                {
                    savedPath = CrashReportFormatter.WriteCrashFile(_crashLogsFolder, "DispatcherUnhandledException", args.Exception);
                }
                catch
                {
                    // Never fail inside the crash handler if the disk is read-only.
                }

                var dialog = new CrashDialogWindow(report, savedPath);
                dialog.ShowDialog();
                args.Handled = true;

                if (dialog.RestartRequested && Environment.ProcessPath is { } exePath)
                {
                    Process.Start(new ProcessStartInfo(exePath, _isDevMode ? "--dev --no-splash" : string.Empty)
                    {
                        UseShellExecute = true,
                    });
                }

                Shutdown();
            }
            catch
            {
                // Fall back to default unhandled termination if the dialog itself cannot open.
            }
            finally
            {
                _showingCrashDialog = false;
            }
        };

        TaskScheduler.UnobservedTaskException += (_, args) =>
        {
            _services?.GetService<IAppLogger>()?.Error("Unobserved task exception.", args.Exception);
            args.SetObserved();
        };

        AppDomain.CurrentDomain.UnhandledException += (_, args) =>
        {
            if (args.ExceptionObject is Exception exception)
            {
                _services?.GetService<IAppLogger>()?.Error("Unhandled exception.", exception);
                try
                {
                    CrashReportFormatter.WriteCrashFile(_crashLogsFolder, "AppDomain.UnhandledException", exception);
                }
                catch
                {
                    // Best effort only.
                }
            }
        };
    }

    protected override void OnExit(ExitEventArgs e)
    {
        _services?.GetService<IAppLogger>()?.Info($"{AppInfo.ProductName} exiting.");

        // V8-21c9: release the system-wide chord so the next launch can register it again.
        _services?.GetService<IGlobalHotkeyService>()?.Detach();

        // V8-21c9c: stop the resource sampler with the shell.
        _services?.GetService<IResourceAlertMonitor>()?.Stop();
        _watchdog?.Dispose();
        _watchdog = null;

        if (_tray is not null)
        {
            _tray.Visible = false;
            _tray.Dispose();
        }

        StopAudioGuard(_services);

        _services?.Dispose();
        _services = null;

        ReleaseInstanceResources();

        base.OnExit(e);
    }
}
