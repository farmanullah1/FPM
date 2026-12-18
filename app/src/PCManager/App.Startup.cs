// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Diagnostics;
using System.Windows;
using System.Windows.Threading;
using Microsoft.Extensions.DependencyInjection;
using PCManager.Core;
using PCManager.Core.Downloads;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using PCManager.Localization;
using PCManager.Views;

namespace PCManager;

/// <summary>
/// U5 startup orchestration: the splash is shown before the shell exists, every stage it
/// reports is a real step (settings, services, theme, shell), and it closes with a fade once
/// the shell is up — no earlier than 600 ms and never kept past 3 s.
/// </summary>
public partial class App
{
    private SplashWindow? _splash;
    private bool _shellShown;

    private async Task StartShellAsync(string[] args)
    {
        Microsoft.Extensions.DependencyInjection.ServiceProvider services = _services!;
        IAppLogger logger = services.GetRequiredService<IAppLogger>();
        DateTime? processStartedUtc = TryProcessStartedUtc();

        try
        {
            ISettingsService settings = services.GetRequiredService<ISettingsService>();
            IThemeService theme = services.GetRequiredService<IThemeService>();
            services.GetService<PCManager.Services.Audio.AudioGuardController>()
                ?.StartFromSettings(settings.Current.AudioGuardEnabled);
                
            // V8-21b: --language lets a dev capture review RTL without editing owner settings.
            string? languageOverride = null;
            for (int index = 0; index + 1 < args.Length; index++)
            {
                if (AppInfo.IsDevInstance &&
                    string.Equals(args[index], "--language", StringComparison.OrdinalIgnoreCase))
                {
                    languageOverride = args[index + 1];
                }
            }

            LocalizedStrings localization =
                AppLocalization.Apply(languageOverride ?? settings.Current.Language);

            // The splash must already use the user's palette.
            theme.Apply(settings.Current.Theme);

            bool wantsSplash = settings.Current.ShowSplash
                && !args.Any(argument =>
                    string.Equals(argument, "--no-splash", StringComparison.OrdinalIgnoreCase));

            var clock = Stopwatch.StartNew();

            if (wantsSplash)
            {
                _splash = new SplashWindow(settings.IsFirstRun);
                _splash.Show();
                _ = EnforceSplashLimitAsync(clock);
            }

            _splash?.SetStage("Loading settings…", 12);
            await Dispatcher.Yield(DispatcherPriority.Background);

            MigrateLegacyData(logger);
            _splash?.SetStage("Preparing services…", 40);
            await Dispatcher.Yield(DispatcherPriority.Background);

            EnableDiagnostics();
            CreateTrayIcon();
            _splash?.SetStage("Applying theme…", 60);
            await Dispatcher.Yield(DispatcherPriority.Background);

            _splash?.SetStage("Building the shell…", 78);
            await Dispatcher.Yield(DispatcherPriority.Background);

            var window = services.GetRequiredService<MainWindow>();
            window.FlowDirection =
                localization.RightToLeft
                    ? FlowDirection.RightToLeft
                    : FlowDirection.LeftToRight;
            MainWindow = window;

            _splash?.SetStage("Ready", 100);
            await Dispatcher.Yield(DispatcherPriority.Background);

            window.Closing += OnMainWindowClosing;
            window.Show();
            _shellShown = true;
            StartStabilityMonitoring();

            // V9-83: a link that came in on this process's command line lands on the Downloads page,
            // where the same panel and the same command report what happened.
            if (_cliDownload is { } cliDownload)
            {
                _cliDownload = null;
                services.GetRequiredService<MainViewModel>().NavigateFromTray(PageKeys.Downloads);
                _ = QueueCommandLineDownloadAsync(cliDownload);
            }

            // V8-21c9: Ctrl+Alt+Shift+H opens Health check even while FPM sits in the tray.
            AttachGlobalHotkey(window);

            // V8-21c9c: sample memory and battery once a minute for the resource alerts.
            _services?.GetService<IResourceAlertMonitor>()?.Start();
            ShutdownMode = ShutdownMode.OnMainWindowClose;

            if (processStartedUtc is { } started)
            {
                logger.Info(
                    $"Shell shown after {(DateTime.UtcNow - started).TotalMilliseconds:0} ms " +
                    $"from process start (splash {(wantsSplash ? "on" : "off")}).");
            }

            // W5/§4: a toolbar Boost whose temp-file consent is undecided brings the shell to Home and
            // asks there, so nothing is deleted without an answer and no second consent panel exists.
            if (!_toolbarOnly)
            {
                FloatingToolbarViewModel toolbarViewModel =
                    services.GetRequiredService<FloatingToolbarViewModel>();
                toolbarViewModel.TempConsentRequired += async (_, _) =>
                {
                    try
                    {
                        window.Show();
                        if (window.WindowState == WindowState.Minimized)
                        {
                            window.WindowState = WindowState.Normal;
                        }

                        window.Activate();
                        services.GetRequiredService<MainViewModel>().ShowHomeForBoostConsent();
                        await services.GetRequiredService<HomeViewModel>().RequestBoostAsync();
                    }
                    catch (Exception ex)
                    {
                        logger.Error("Toolbar Boost consent hand-off failed.", ex);
                    }
                };
            }

            // W3: the toolbar is part of the running app, not a page extra; restore it before the
            // main window can be closed to the tray.
            if (settings.Current.ShowFloatingToolbar)
            {
                services.GetRequiredService<IFloatingToolbarHost>().Show();
                logger.Info("Floating toolbar restored from settings.");
            }

            if (!AppInfo.IsDevInstance)
            {
                Services.AppJumpList.Apply(Environment.ProcessPath);
            }

            if (Core.Navigation.JumpListCatalog.ResolveStartupSurface(args) is { } startupSurface)
            {
                Core.Windows.FeatureWindows.Show(startupSurface);
            }

            // Build the remaining page visuals at idle so later transitions are warm.
            window.PrewarmPages();

            if (_traySmoke)
            {
                _ = Dispatcher.BeginInvoke(new Action(RunTraySmoke), DispatcherPriority.ApplicationIdle);
            }

            if (_healthSmoke)
            {
                _ = Dispatcher.BeginInvoke(new Action(RunHealthSmoke), DispatcherPriority.ApplicationIdle);
            }

            if (_cleanupShotDirectory is not null || _cleanupSmoke)
            {
                _ = Dispatcher.BeginInvoke(new Action(RunCleanupShots), DispatcherPriority.ApplicationIdle);
            }

            if (_processShotDirectory is not null)
            {
                _ = Dispatcher.BeginInvoke(new Action(RunProcessShots), DispatcherPriority.ApplicationIdle);
            }

            if (_exitSmoke)
            {
                _ = Dispatcher.BeginInvoke(new Action(RunExitSmoke), DispatcherPriority.ApplicationIdle);
            }

            // v7 §16.2: first-run choices are applied only when the user finishes. Existing
            // profiles default to completed, so an upgrade never interrupts them.
            bool wasFirstRun = !settings.Current.OnboardingCompleted;
            bool startTour = false;

            if (wasFirstRun)
            {
                try
                {
                    var onboarding = services.GetRequiredService<OnboardingWindow>();
                    onboarding.Owner = window;
                    onboarding.ShowDialog();
                    startTour = onboarding.ShowTour;
                }
                catch (Exception ex)
                {
                    logger.Error("First-run onboarding failed.", ex);
                }
            }

            if (_splash is { } splash)
            {
                _splash = null; // stage updates are done; the watchdog must not close it now
                TimeSpan wait = SplashTiming.DelayFor(clock.Elapsed);

                if (wait > TimeSpan.Zero)
                {
                    await Task.Delay(wait);
                }

                await splash.CloseAnimatedAsync();
                logger.Info(splash.WasSkipped
                    ? "Splash dismissed by the user."
                    : $"Splash closed after {clock.ElapsedMilliseconds} ms.");
            }

            // V8-19: the coach marks start only after the splash and welcome are gone, so every
            // anchor is laid out in the shell behind them.
            if (startTour)
            {
                // A brand-new profile should not greet the tour with an update sheet; mark the
                // current release seen and let the tour own the surface.
                window.ShowWhatsNewIfNeeded(allowSheet: false);
                _ = Dispatcher.BeginInvoke(new Action(window.StartTour), DispatcherPriority.Loaded);
            }
            else
            {
                _ = Dispatcher.BeginInvoke(
                    new Action(() => window.ShowWhatsNewIfNeeded(allowSheet: !wasFirstRun)),
                    DispatcherPriority.ApplicationIdle);
            }

            logger.Info($"{AppInfo.ProductName} started (pid {Environment.ProcessId}).");
        }
        catch (Exception ex)
        {
            logger.Error("Startup failed.", ex);

            if (_splash is { } splash)
            {
                _splash = null;
                splash.Close();
            }

            if (MainWindow is null)
            {
                try
                {
                    var fallback = services.GetRequiredService<MainWindow>();
                    MainWindow = fallback;
                    fallback.Show();
                    _shellShown = true;
                    ShutdownMode = ShutdownMode.OnMainWindowClose;
                }
                catch (Exception second)
                {
                    logger.Error("The main window could not be created.", second);
                    Shutdown();
                }
            }
        }
    }

    /// <summary>
    /// W3 lightweight mode: tray + floating toolbar only. No splash, no main window, no shell
    /// services; used by <c>--toolbar-only</c> and by "exit but keep the toolbar".
    /// </summary>
    private void StartToolbarOnly(string reason)
    {
        _toolbarOnly = true;
        ShutdownMode = ShutdownMode.OnExplicitShutdown;

        Microsoft.Extensions.DependencyInjection.ServiceProvider services = _services!;
        IAppLogger logger = services.GetRequiredService<IAppLogger>();

        try
        {
            ISettingsService settings = services.GetRequiredService<ISettingsService>();
            services.GetService<PCManager.Services.Audio.AudioGuardController>()
                ?.StartFromSettings(settings.Current.AudioGuardEnabled);

            // A toolbar-only process is a separate entry point; apply the same language override
            // before the window is created so its FlowDirection and labels are not stuck on English.
            string? languageOverride = null;
            string[] commandLine = Environment.GetCommandLineArgs();
            for (int index = 0; index + 1 < commandLine.Length; index++)
            {
                if (AppInfo.IsDevInstance &&
                    string.Equals(commandLine[index], "--language", StringComparison.OrdinalIgnoreCase))
                {
                    languageOverride = commandLine[index + 1];
                }
            }

            AppLocalization.Apply(languageOverride ?? settings.Current.Language);
            services.GetRequiredService<IThemeService>().Apply(settings.Current.Theme);
            settings.Current.ShowFloatingToolbar = true;
            settings.Save();

            CreateTrayIcon(toolbarOnly: true);
            services.GetRequiredService<IFloatingToolbarHost>().Show();

            logger.Info($"Toolbar-only mode started ({reason}); pid {Environment.ProcessId}.");
        }
        catch (Exception ex)
        {
            logger.Error("Toolbar-only mode failed.", ex);
            _isExiting = true;
            Shutdown();
        }
    }

    /// <summary>Closes a splash that would otherwise stay past the 3 s budget.</summary>
    private async Task EnforceSplashLimitAsync(Stopwatch clock)
    {
        TimeSpan remaining = SplashTiming.MaximumVisible - clock.Elapsed;

        if (remaining > TimeSpan.Zero)
        {
            await Task.Delay(remaining);
        }

        if (_shellShown || _splash is not { } splash)
        {
            return;
        }

        _splash = null;
        splash.Close();
    }

    private static DateTime? TryProcessStartedUtc()
    {
        try
        {
            return Process.GetCurrentProcess().StartTime.ToUniversalTime();
        }
        catch
        {
            return null;
        }
    }

    /// <summary>
    /// V8-21c9: one shared service owns the chord; Settings toggles it live through the same instance.
    /// </summary>
    private void AttachGlobalHotkey(Window window)
    {
        if (_services?.GetService<IGlobalHotkeyService>() is not { } hotkeys)
        {
            return;
        }

        hotkeys.Invoked += OnGlobalHotkeyInvoked;
        hotkeys.SetEnabled(_services.GetRequiredService<ISettingsService>().Current.GlobalHotkeyEnabled);
        hotkeys.Attach(new System.Windows.Interop.WindowInteropHelper(window).Handle);
    }

    private void OnGlobalHotkeyInvoked(object? sender, EventArgs e)
    {
        Dispatcher.BeginInvoke(new Action(() =>
        {
            _services?.GetService<IAppLogger>()?.Info(
                $"Global hotkey {PCManager.Core.Input.GlobalHotkeys.HealthCheck.Display} opened Health check.");
            PCManager.Core.Windows.FeatureWindows.Show(PCManager.Core.Windows.FeatureSurfaces.HealthCheck);
        }));
    }

    private void MigrateLegacyData(IAppLogger logger)
    {
        try
        {
            _services?.GetService<ILegacyIdentityMigrationService>()?.MigrateIfNecessary();
        }
        catch (Exception ex)
        {
            logger.Error($"Legacy migration failed: {ex.Message}", ex);
        }
    }
}
