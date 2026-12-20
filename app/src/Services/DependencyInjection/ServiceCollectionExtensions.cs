// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Extensions.DependencyInjection;
using PCManager.Core.Services;
using PCManager.Services.Abstractions;
using PCManager.Services.Agents;
using PCManager.Services.Apps;
using PCManager.Services.Boost;
using PCManager.Services.Cleaners;
using PCManager.Services.Cleanup;
using PCManager.Services.Activity;
using PCManager.Services.Documents;
using PCManager.Services.Elevation;
using PCManager.Services.Infrastructure;
using PCManager.Services.Memory;
using PCManager.Services.Processes;
using PCManager.Services.Protection;
using PCManager.Services.Rules;
using PCManager.Services.Settings;
using PCManager.Services.Startup;
using PCManager.Services.Storage;
using PCManager.Services.Toolbox;

namespace PCManager.Services.DependencyInjection;

/// <summary>
/// Single place where every service is registered.
///
/// To add a tool or cleaner: write the interface + implementation in this project, add
/// one line below, then inject it into the view model that exposes it.
/// </summary>
public static class ServiceCollectionExtensions
{
    /// <param name="failBoostForDiagnostics">
    /// Dev diagnostic only: wraps Boost so a run fails, which is how the error state is observed.
    /// </param>
    public static IServiceCollection AddPCManagerServices(
        this IServiceCollection services,
        bool failBoostForDiagnostics = false,
        bool slowBoostForDiagnostics = false)
    {
        // --- Isolated single-purpose services -----------------------------
        services.AddSingleton<IAppLogger, AppLogger>();
        services.AddSingleton<ISettingsService, SettingsService>();
        services.AddSingleton<ISettingsTransferService, SettingsTransferService>();
        services.AddSingleton<PCManager.Services.Restore.IStartupChangeJournal,
            PCManager.Services.Restore.StartupChangeJournal>();
        services.AddSingleton<IDefaultSettingsDriftService,
            PCManager.Services.Restore.DefaultSettingsDriftService>();
        services.AddSingleton<IAppStartupService, AppStartupService>();
        services.AddSingleton<IPortableModeService, PCManager.Services.Infrastructure.PortableModeService>();
        services.AddSingleton<IHealthScoreService, PCManager.Services.Diagnostics.HealthScoreService>();
        services.AddSingleton<IHealthCheckService, PCManager.Services.Health.HealthCheckService>();
        services.AddSingleton<IGrowthWatchService>(provider => new PCManager.Services.Storage.GrowthWatchService(
            provider.GetRequiredService<IStorageService>(),
            provider.GetRequiredService<IAppLogger>()));
        services.AddSingleton<IProcessMetricsReader>(
            new PCManager.Services.Diagnostics.WindowsProcessMetricsReader());
        services.AddSingleton<IAppDiagnosticsService>(provider => new PCManager.Services.Diagnostics.AppDiagnosticsService(
            provider.GetRequiredService<IProcessMetricsReader>(),
            provider.GetRequiredService<IAppLogger>()));
        services.AddSingleton<IPrivacyDataService, PCManager.Services.Infrastructure.PrivacyDataService>();
        services.AddSingleton<ITempFileCleaner, TempFileCleaner>();
        services.AddSingleton<IBrowserCacheCleaner, BrowserCacheCleaner>();
        services.AddSingleton<IRecycleBinService, RecycleBinService>();
        services.AddSingleton<IMemoryOptimizer, MemoryOptimizer>();
        services.AddSingleton<IProcessManager, ProcessManager>();
        services.AddSingleton<IStartupManager, StartupManager>();
        services.AddSingleton<IStorageAnalyzer, StorageAnalyzer>();
        services.AddSingleton<IStorageSenseService, StorageSenseService>();
        services.AddSingleton<IDuplicateFinderService, DuplicateFinderService>();
        services.AddSingleton<IFileRecycler, ShellFileRecycler>();
        services.AddSingleton<IDuplicateRemovalService, DuplicateRemovalService>();
        services.AddSingleton<IInstalledAppService, InstalledAppService>();
        services.AddSingleton<IAppUsageTracker>(_ => new LocalAppUsageTracker());
        // V8-16: read-only agent/IDE discovery and edition-aware Windows Sandbox generation.
        services.AddSingleton<IAiToolDiscoveryService, AiToolDiscoveryService>();
        services.AddSingleton<ISandboxService, SandboxService>();
        services.AddSingleton<IAppxPackageService, AppxPackageService>();
        services.AddSingleton<IAppUpdateService, WingetAppUpdateService>();
        services.AddSingleton<IAppSignatureService, AppSignatureService>();
        services.AddSingleton<ICoexistenceProbe, CoexistenceProbe>();
        services.AddSingleton<ISystemRepairService, SystemRepairService>();
        services.AddSingleton<IDefenderStatusService, DefenderStatusService>();
        services.AddSingleton<IWindowsUpdateStatusService, WindowsUpdateStatusService>();
        services.AddSingleton<IToolLauncher, ToolLauncher>();
        services.AddSingleton<IDefaultBrowserService, DefaultBrowserService>();
        services.AddSingleton<IActivityLog, ActivityLog>();
        services.AddSingleton<IDocumentsService, DocumentsService>();

        // --- Two-phase cleanup engine (Phase 1 read-only, Phase 2 approved) ---
        services.AddSingleton<IWhitelistService, WhitelistService>();

        // --- Rules (V9-04 engine, V9-05 page) ---
        services.AddSingleton<IRuleCatalogService>(provider => new RuleCatalogService(
            provider.GetRequiredService<IAppLogger>()));
        services.AddSingleton<IRuleFactSnapshotService>(provider => new RuleFactSnapshotService(
            provider.GetRequiredService<IPcBoostService>(),
            provider.GetRequiredService<IStartupManager>(),
            provider.GetRequiredService<PCManager.Services.Sensors.IBatteryProbe>(),
            provider.GetRequiredService<PCManager.Services.Downloads.IDownloadsQueue>()));
        services.AddSingleton<ISafetyGuard, SafetyGuard>();
        services.AddSingleton<ICleanupRuleCatalog, CleanupRuleCatalog>();
        // The coordinator takes the concrete scanner and executor so one instance serves both the
        // scan and the execution that reads its manifest; the interfaces point at the same ones.
        services.AddSingleton<CleanupScanner>();
        services.AddSingleton<ICleanupScanner>(sp => sp.GetRequiredService<CleanupScanner>());
        services.AddSingleton<ICleanupCommandParser, CleanupCommandParser>();
        services.AddSingleton<IQuarantineService, QuarantineService>();
        services.AddSingleton<CleanupExecutor>();
        services.AddSingleton<ICleanupExecutor>(sp => sp.GetRequiredService<CleanupExecutor>());
        services.AddSingleton<ICleanupLog, CleanupLog>();
        services.AddSingleton<ICleanupHistoryService, CleanupHistoryService>();
        services.AddSingleton<ICleanupReportExporter, CleanupReportExporter>();

        // --- Downloads sidecar (V9-81): start, handshake and restart the Rust engine on demand ---
        services.AddSingleton<PCManager.Services.Downloads.NamedPipeSidecarConnector>();
        services.AddSingleton<PCManager.Services.Downloads.ISidecarConnector>(sp =>
            sp.GetRequiredService<PCManager.Services.Downloads.NamedPipeSidecarConnector>());
        services.AddSingleton<PCManager.Services.Downloads.WindowsSidecarLauncher>();
        services.AddSingleton<PCManager.Services.Downloads.ISidecarProcessLauncher>(sp =>
            sp.GetRequiredService<PCManager.Services.Downloads.WindowsSidecarLauncher>());
        services.AddSingleton(sp => new PCManager.Services.Downloads.DownloadsSidecarSupervisor(
            sp.GetRequiredService<IAppLogger>(),
            sp.GetRequiredService<PCManager.Services.Downloads.ISidecarConnector>(),
            sp.GetRequiredService<PCManager.Services.Downloads.ISidecarProcessLauncher>()));
        services.AddSingleton<PCManager.Services.Downloads.IDownloadsQueue>(sp =>
            new PCManager.Services.Downloads.DownloadsQueueService(
                sp.GetRequiredService<PCManager.Services.Downloads.DownloadsSidecarSupervisor>(),
                sp.GetRequiredService<IActivityLog>()));

        // --- Browser integration (V9-83): per-user HKCU keys only, written on an explicit click ---
        services.AddSingleton<PCManager.Services.Downloads.IBrowserIntegrationService,
            PCManager.Services.Downloads.BrowserIntegrationService>();

        // --- Elevated helper (one fixed command per request, UAC on demand) ---
        services.AddSingleton<IElevationService>(sp =>
            new ElevationService(sp.GetRequiredService<IAppLogger>()));
        services.AddSingleton<IRestorePointService, RestorePointService>();

        // D2: typed debloat planning, journaling and helper execution.
        services.AddSingleton<PCManager.Services.Debloat.IDebloatExecutor, PCManager.Services.Debloat.HelperDebloatExecutor>();
        services.AddSingleton<PCManager.Services.Debloat.DebloatEngine>();
        services.AddSingleton<PCManager.Services.Debloat.IDebloatProfileService>(
            sp => new PCManager.Services.Debloat.DebloatProfileService(
                sp.GetRequiredService<IAppLogger>()));

        // A1: locate/verify adb, consent-gated pinned download, read-only device discovery.
        services.AddSingleton<PCManager.Services.Android.IAdbRunner, PCManager.Services.Android.ProcessAdbRunner>();
        services.AddSingleton<PCManager.Services.Android.IAdbSignatureVerifier,
            PCManager.Services.Android.AuthenticodeAdbSignatureVerifier>();
        services.AddSingleton<PCManager.Services.Android.IAdbPackageSource,
            PCManager.Services.Android.HttpAdbPackageSource>();
        services.AddSingleton<PCManager.Services.Android.IAdbProvisioner>(sp =>
            new PCManager.Services.Android.AdbProvisioner(
                sp.GetRequiredService<PCManager.Services.Android.IAdbPackageSource>(),
                sp.GetRequiredService<PCManager.Services.Android.IAdbSignatureVerifier>()));
        services.AddSingleton<PCManager.Services.Android.AdbService>();
        services.AddSingleton<PCManager.Services.Android.IAdbService>(sp =>
            sp.GetRequiredService<PCManager.Services.Android.AdbService>());
        services.AddSingleton<PCManager.Services.Android.IAdbCommandExecutor>(sp =>
            sp.GetRequiredService<PCManager.Services.Android.AdbService>());

        // A2: FPM first-party package list (built-in + user import), no network fetches.
        services.AddSingleton<PCManager.Services.Android.IPackageListProvider,
            PCManager.Services.Android.FpmPackageListProvider>();

        // A3: read-only package state, typed actions, sequential batches and verification.
        services.AddSingleton<PCManager.Services.Android.IPackageEngine,
            PCManager.Services.Android.PackageEngine>();

        // A5: Android snapshots, action log and selection import/export.
        services.AddSingleton<PCManager.Services.Android.IAndroidBackupService,
            PCManager.Services.Android.AndroidBackupService>();
        services.AddSingleton<PCManager.Services.Android.IPackageEngine,
            PCManager.Services.Android.PackageEngine>();

        // --- FPM Services (Migration, Memory Diagnostics, Unified Cleanup, Network) ---
        services.AddSingleton<ILegacyIdentityMigrationService, PCManager.Services.Infrastructure.LegacyIdentityMigrationService>();
        services.AddSingleton<MemoryDiagnosticsService>();
        services.AddSingleton<IMemoryDiagnosticsService>(sp => sp.GetRequiredService<MemoryDiagnosticsService>());
        services.AddSingleton<IMemoryReliefService>(sp => sp.GetRequiredService<MemoryDiagnosticsService>());
        services.AddSingleton<IUnifiedCleanupCoordinator, UnifiedCleanupCoordinator>();
        services.AddSingleton<INetworkThroughputService, PCManager.Services.Network.NetworkThroughputService>();

        // T1: one battery sampler for Home, the toolbar and Settings.
        services.AddSingleton<PCManager.Services.Sensors.IBatteryProbe, PCManager.Services.Sensors.WindowsBatteryProbe>();
        services.AddSingleton<PCManager.Services.Sensors.ITemperatureProbe, PCManager.Services.Sensors.WindowsTemperatureProbe>();
        services.AddSingleton<ISensorService, PCManager.Services.Sensors.SensorService>();
        services.AddSingleton<IStorageIntelligenceService, PCManager.Services.Storage.StorageIntelligenceService>();
        services.AddSingleton<IAppLeftoverScanner, PCManager.Services.Apps.AppLeftoverScanner>();
        services.AddSingleton<INetworkDiagnosticsService, PCManager.Services.Network.NetworkDiagnosticsService>();
        services.AddSingleton<INetworkSpeedTestService, PCManager.Services.Network.NetworkSpeedTestService>();
        services.AddSingleton<IPopupMonitorService, PCManager.Services.Protection.PopupMonitorService>();
        services.AddSingleton<IHostsBlockService, PCManager.Services.Protection.HostsBlockService>();
        services.AddSingleton<IMaintenanceReadinessService, PCManager.Services.Infrastructure.MaintenanceReadinessService>();

        // v7 §16.4: Windows diagnostics boot durations, read-only.
        services.AddSingleton<IBootTimeReader, PCManager.Services.Diagnostics.WindowsBootTimeReader>();

        // v7 §16.3: quiet hours plus the shell's full-screen state, read on demand.
        services.AddSingleton<IUserNotificationStateProbe,
            PCManager.Services.Notifications.WindowsUserNotificationStateProbe>();
        services.AddSingleton<IQuietModeService, PCManager.Services.Notifications.QuietModeService>();

        // --- Page facades -------------------------------------------------
        services.AddSingleton<PcBoostService>();
        services.AddSingleton<IPcBoostService>(sp =>
        {
            IPcBoostService boost = sp.GetRequiredService<PcBoostService>();

            if (failBoostForDiagnostics)
            {
                return new FailingBoostService(boost);
            }

            return slowBoostForDiagnostics ? new SlowBoostService(boost) : boost;
        });
        services.AddSingleton<IProcessService, ProcessService>();
        services.AddSingleton<IStorageService, StorageService>();
        services.AddSingleton<IToolboxService, ToolboxService>();
        services.AddSingleton<IToolboxLayoutService, ToolboxLayoutService>();
        services.AddSingleton<IFileHashService, PCManager.Services.Toolbox.FileHashService>();
        services.AddSingleton<IImageResizeService, PCManager.Services.Toolbox.ImageResizeService>();
        services.AddSingleton<IOcrService, PCManager.Services.Toolbox.OcrService>();
        services.AddSingleton<IFocusTimerService, PCManager.Services.Toolbox.FocusTimerService>();
        services.AddSingleton<IProtectionService, ProtectionService>();
        services.AddSingleton<ITroubleshootService, PCManager.Services.Troubleshoot.TroubleshootService>();
        services.AddSingleton<IUndoTimelineService, PCManager.Services.Restore.UndoTimelineService>();

        // --- Audio Guard core (V9-10): constructed lazily; off by default, no COM/timers until enabled ---
        services.AddSingleton<PCManager.Services.Audio.IDebounceScheduler, PCManager.Services.Audio.TimerDebounceScheduler>();
        services.AddSingleton<PCManager.Services.Audio.IEndpointController, PCManager.Services.Audio.ComAudioEndpointController>();
        services.AddSingleton<PCManager.Services.Audio.ISessionController, PCManager.Services.Audio.ComAudioSessionController>();
        services.AddSingleton<PCManager.Services.Audio.IDeviceWatcher>(sp => new PCManager.Services.Audio.AudioDeviceWatcher(
            sp.GetRequiredService<PCManager.Services.Audio.IDebounceScheduler>()));
        services.AddSingleton<PCManager.Services.Audio.IAudioGuardianProbe, PCManager.Services.Audio.AudioGuardianProbe>();
        services.AddSingleton(sp => new PCManager.Services.Audio.AudioGuardController(
            PCManager.Core.Audio.AudioGuardPaths.JournalFilePath,
            sp.GetRequiredService<PCManager.Services.Audio.IEndpointController>(),
            sp.GetRequiredService<PCManager.Services.Audio.ISessionController>(),
            sp.GetRequiredService<PCManager.Services.Audio.IDeviceWatcher>(),
            sp.GetRequiredService<PCManager.Services.Audio.IAudioGuardianProbe>(),
            sp.GetRequiredService<IAppLogger>()));

        // --- Audio Guard battery, power and rules (V9-11): lazy, off by default ---
        services.AddSingleton<PCManager.Services.Audio.IBluetoothBatteryDeviceSource,
            PCManager.Services.Audio.Cfgmgr32BluetoothBatteryDeviceSource>();
        services.AddSingleton<PCManager.Services.Audio.IEarphoneBatteryReader, PCManager.Services.Audio.BatteryReader>();
        services.AddSingleton<PCManager.Services.Audio.IPowerWatcher, PCManager.Services.Audio.PowerWatcher>();
        services.AddSingleton<PCManager.Services.Audio.IMediaKeySender, PCManager.Services.Audio.MediaKeySender>();
        services.AddSingleton(sp =>
        {
            var current = sp.GetRequiredService<ISettingsService>().Current;
            var controller = sp.GetRequiredService<PCManager.Services.Audio.AudioGuardController>();
            var power = sp.GetRequiredService<PCManager.Services.Audio.IPowerWatcher>();
            var devices = sp.GetRequiredService<PCManager.Services.Audio.IDeviceWatcher>();
            var endpoints = sp.GetRequiredService<PCManager.Services.Audio.IEndpointController>();
            var sessions = sp.GetRequiredService<PCManager.Services.Audio.ISessionController>();
            var battery = sp.GetRequiredService<PCManager.Services.Audio.IEarphoneBatteryReader>();
            var quiet = new PCManager.Core.Audio.AudioQuietHours(
                current.AudioGuardQuietHoursEnabled,
                TimeOnly.FromTimeSpan(TimeSpan.FromMinutes(Math.Clamp(current.AudioGuardQuietStartMinutes, 0, 1439))),
                TimeOnly.FromTimeSpan(TimeSpan.FromMinutes(Math.Clamp(current.AudioGuardQuietEndMinutes, 0, 1439))),
                current.AudioGuardQuietDays
                    .Where(day => day is >= 0 and <= 6)
                    .Select(day => (DayOfWeek)day)
                    .ToHashSet());
            var facts = new PCManager.Services.Audio.AudioGuardFactSource(devices, sessions, battery, power, quiet);
            var options = new PCManager.Services.Audio.AudioRuleOptions(
                current.AudioGuardMode,
                current.AudioGuardSafeVolumeCapPercent,
                current.AudioGuardPauseMediaOnDisconnect,
                current.AudioGuardRememberVolumePerDevice,
                current.AudioGuardPerAppProcesses.ToHashSet(StringComparer.OrdinalIgnoreCase));
            var catalog = sp.GetRequiredService<IRuleCatalogService>();
            return new PCManager.Services.Audio.AudioRuleCoordinator(
                new PCManager.Core.Rules.RuleEngine(catalog.Document.Rules),
                controller,
                power,
                devices,
                endpoints,
                facts,
                options,
                sp.GetRequiredService<PCManager.Services.Audio.IMediaKeySender>(),
                message => sp.GetRequiredService<IAppLogger>().Info($"Audio Guard: {message}"));
        });

        return services;
    }
}
