// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using PCManager.Core.Agents;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using PCManager.Core.Windows;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using PCManager.Views;

namespace PCManager.Services.Windows;

/// <summary>
/// Opens feature windows from anywhere (palette, tray, a page's Pop-out). The registry guarantees one
/// window per key, placement is remembered per surface in settings, and a window is not owned by the
/// main window so hiding the main window to the tray never hides it.
/// </summary>
public sealed class FeatureWindowService : IFeatureWindowService
{
    private readonly FeatureWindowRegistry<FeatureWindow> _registry = new();
    private readonly ISettingsService _settings;
    private readonly IAppLogger _logger;
    private readonly Func<HomeViewModel> _home;
    private readonly Func<StorageViewModel> _storage;
    private readonly Func<HealthCheckViewModel> _healthCheck;
    private readonly Func<DeepCleanupViewModel> _deepCleanup;
    private readonly Func<ProcessViewModel> _process;
    private readonly Func<StartupPageViewModel> _startup;
    private readonly Func<DiskAnalysisViewModel> _diskAnalysis;
    private readonly Func<FilesPageViewModel> _files;
    private readonly Func<DeepUninstallViewModel> _deepUninstall;
    private readonly Func<AppUpdatesViewModel> _appUpdates;
    private readonly Func<TroubleshootViewModel> _troubleshoot;
    private readonly Func<DownloadsViewModel> _downloads;
    private readonly Func<AudioGuardViewModel> _audioGuard;

    public FeatureWindowService(
        ISettingsService settings,
        IAppLogger logger,
        Func<HomeViewModel> home,
        Func<StorageViewModel> storage,
        Func<HealthCheckViewModel> healthCheck,
        Func<DeepCleanupViewModel> deepCleanup,
        Func<ProcessViewModel> process,
        Func<StartupPageViewModel> startup,
        Func<DiskAnalysisViewModel> diskAnalysis,
        Func<FilesPageViewModel> files,
        Func<DeepUninstallViewModel> deepUninstall,
        Func<AppUpdatesViewModel> appUpdates,
        Func<TroubleshootViewModel> troubleshoot,
        Func<DownloadsViewModel> downloads,
        Func<AudioGuardViewModel> audioGuard)
    {
        _settings = settings;
        _logger = logger;
        _home = home;
        _storage = storage;
        _healthCheck = healthCheck;
        _deepCleanup = deepCleanup;
        _process = process;
        _startup = startup;
        _diskAnalysis = diskAnalysis;
        _files = files;
        _deepUninstall = deepUninstall;
        _appUpdates = appUpdates;
        _troubleshoot = troubleshoot;
        _downloads = downloads;
        _audioGuard = audioGuard;

        // V9-82: its own view model instance would start a second session; the page's is used.
    }

    public int OpenCount => _registry.Count;

    public bool IsOpen(string key) => _registry.IsOpen(key);

    public void Show(string key) => Show(key, null);

    public void Show(string key, object? argument)
    {
        FeatureSurface? surface = FeatureSurfaces.Find(key);

        if (surface is null)
        {
            _logger.Info($"Feature window '{key}' is not registered.");
            return;
        }

        if (_registry.TryGet(key, out FeatureWindow? open) && open is not null)
        {
            // V8-06c2: a second handoff reticks the live window instead of being dropped.
            if (argument is HealthCleanupRequest request
                && open.Content is FrameworkElement openBody
                && openBody.DataContext is DeepCleanupViewModel openCleanup)
            {
                openCleanup.OpenFromHealthCheck(request);
            }

            if (argument is AgentCacheCleanupRequest agentRequest
                && open.Content is FrameworkElement agentBody
                && agentBody.DataContext is DeepCleanupViewModel agentCleanup)
            {
                agentCleanup.OpenFromAgentCache(agentRequest);
            }

            // V8-08b: a route to the Advanced tab lands on the open window instead of a second one.
            if (argument is Core.Cleanup.CleanupWindowSection section
                && open.Content is FrameworkElement sectionBody
                && sectionBody.DataContext is DeepCleanupViewModel openSection)
            {
                openSection.ShowSection(section);
            }

            Focus(open);
            _logger.Info($"Feature window '{key}' is already open; focused instead of a duplicate.");
            return;
        }

        FrameworkElement body = CreateBody(key, argument);
        var window = new FeatureWindow(
            surface,
            body,
            _settings.Current.ReduceMotion,
            _settings,
            _logger);
        ApplyPlacement(window, surface);

        window.Closed += (_, _) =>
        {
            SavePlacement(window, surface);
            _registry.Forget(key);
            _logger.Info($"Feature window '{key}' closed.");
        };

        _registry.Open(key, () => window);
        window.Show();
        window.Activate();
        _logger.Info($"Feature window '{key}' opened.");
    }

    public void CloseAll()
    {
        foreach (string key in _registry.OpenKeys.ToArray())
        {
            if (_registry.TryGet(key, out FeatureWindow? window) && window is not null)
            {
                window.Close();
            }
        }
    }

    private FrameworkElement CreateBody(string key, object? argument)
    {
        // §7.1: a fresh run per window; closing and reopening starts over.
        if (string.Equals(key, FeatureSurfaces.HealthCheck, StringComparison.Ordinal))
        {
            return new HealthCheckView { DataContext = _healthCheck() };
        }

        // §7.3: a fresh window scans its own roots; the view starts the scan in Loaded.
        if (string.Equals(key, FeatureSurfaces.DeepCleanup, StringComparison.Ordinal))
        {
            DeepCleanupViewModel cleanup = _deepCleanup();

            if (argument is HealthCleanupRequest request)
            {
                cleanup.OpenFromHealthCheck(request);
            }

            if (argument is AgentCacheCleanupRequest agentRequest)
            {
                cleanup.OpenFromAgentCache(agentRequest);
            }

            if (argument is Core.Cleanup.CleanupWindowSection section)
            {
                cleanup.ShowSection(section);
            }

            return new Views.Cleanup.DeepCleanupView { DataContext = cleanup };
        }

        // §7.4: the Process page's Pop-out shares the page's one view model, and hides its own
        // Pop-out button because it already lives in that window.
        if (string.Equals(key, FeatureSurfaces.Process, StringComparison.Ordinal))
        {
            var process = new ProcessView { DataContext = _process() };
            process.HidePopOut();
            return process;
        }

        if (string.Equals(key, FeatureSurfaces.Startup, StringComparison.Ordinal))
        {
            var startup = new StartupView { DataContext = _startup() };
            startup.HidePopOut();
            return startup;
        }

        if (string.Equals(key, FeatureSurfaces.DiskAnalysis, StringComparison.Ordinal))
        {
            return new DiskAnalysisView { DataContext = _diskAnalysis() };
        }

        if (string.Equals(key, FeatureSurfaces.Files, StringComparison.Ordinal))
        {
            var files = new FilesPage { DataContext = _files() };
            files.HidePopOut();
            return files;
        }

        if (string.Equals(key, FeatureSurfaces.DeepUninstall, StringComparison.Ordinal))
        {
            var deepUninstall = new DeepUninstallView { DataContext = _deepUninstall() };
            deepUninstall.HidePopOut();
            return deepUninstall;
        }

        if (string.Equals(key, FeatureSurfaces.AppUpdates, StringComparison.Ordinal))
        {
            var appUpdates = new AppUpdatesView { DataContext = _appUpdates() };
            appUpdates.HidePopOut();
            return appUpdates;
        }

        if (string.Equals(key, FeatureSurfaces.Downloads, StringComparison.Ordinal))
        {
            var downloads = new DownloadsView { DataContext = _downloads() };
            downloads.HidePopOut();
            return downloads;
        }

        // V9-12: the Audio Guard page's Pop-out shares the page's view model.
        if (string.Equals(key, FeatureSurfaces.AudioGuard, StringComparison.Ordinal))
        {
            var audioGuard = new AudioGuardView { DataContext = _audioGuard() };
            audioGuard.HidePopOut();
            return audioGuard;
        }

        if (string.Equals(key, FeatureSurfaces.Troubleshoot, StringComparison.Ordinal))
        {
            var troubleshoot = new TroubleshootView { DataContext = _troubleshoot() };
            troubleshoot.HidePopOut();
            return troubleshoot;
        }

        // HM-01: the tip window is a plain list over the static catalog, so it needs no view model.
        if (string.Equals(key, FeatureSurfaces.Tips, StringComparison.Ordinal))
        {
            return new TipsView { DataContext = Core.Models.HomeTips.All };
        }

        // The window hosts the same view and view-model instance the page shows (§7.6).
        if (string.Equals(key, FeatureSurfaces.HealthScore, StringComparison.Ordinal))
        {
            return new HealthScoreView { DataContext = _home().HealthScore };
        }

        return new GrowthWatchView { DataContext = _storage().GrowthWatch };
    }

    private void ApplyPlacement(FeatureWindow window, FeatureSurface surface)
    {
        (string device, uint dpi) = MonitorIdentity.Primary();
        Rect work = SystemParameters.WorkArea;
        _settings.Current.FeatureWindowBounds.TryGetValue(surface.Key, out Dictionary<string, WindowBounds>? saved);

        WindowBounds bounds = FeatureWindowPlacement.Resolve(
            saved, surface, device, dpi, work.Left, work.Top, work.Width, work.Height);

        window.WindowStartupLocation = WindowStartupLocation.Manual;
        window.Left = bounds.Left;
        window.Top = bounds.Top;
        window.Width = bounds.Width;
        window.Height = bounds.Height;

        if (bounds.Maximized)
        {
            window.WindowState = WindowState.Maximized;
        }
    }

    private void SavePlacement(FeatureWindow window, FeatureSurface surface)
    {
        Rect placement = window.WindowState == WindowState.Normal
            ? new Rect(window.Left, window.Top, window.Width, window.Height)
            : window.RestoreBounds;

        if (placement.Width <= 0 || placement.Height <= 0)
        {
            return;
        }

        var handle = new System.Windows.Interop.WindowInteropHelper(window).Handle;
        (string device, uint dpi) = handle == IntPtr.Zero
            ? MonitorIdentity.Primary()
            : MonitorIdentity.ForWindow(handle);

        if (!_settings.Current.FeatureWindowBounds.TryGetValue(surface.Key, out Dictionary<string, WindowBounds>? table))
        {
            table = new Dictionary<string, WindowBounds>(StringComparer.OrdinalIgnoreCase);
            _settings.Current.FeatureWindowBounds[surface.Key] = table;
        }

        table[WindowBoundsTable.Key(device, dpi)] = new WindowBounds
        {
            Left = placement.Left,
            Top = placement.Top,
            Width = placement.Width,
            Height = placement.Height,
            Maximized = window.WindowState == WindowState.Maximized,
        };
        _settings.Save();
    }

    private static void Focus(Window window)
    {
        if (window.WindowState == WindowState.Minimized)
        {
            window.WindowState = WindowState.Normal;
        }

        window.Show();
        window.Activate();
        window.Topmost = true;
        window.Topmost = false;
        window.Focus();
    }
}
