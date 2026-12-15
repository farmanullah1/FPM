// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Win32;
using PCManager.Core.Formatting;
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Health;

/// <summary>
/// The §7.1 stage list over the services FPM already ships. Every stage reads; a stage whose source is
/// missing answers Unavailable with the reason instead of inventing a number. Stages that will be
/// deepened by later V8 cards (usage history, settings drift) say so rather than pretending.
/// </summary>
public sealed class HealthCheckService : IHealthCheckService
{
    private readonly IStorageService _storage;
    private readonly IMemoryDiagnosticsService _memory;
    private readonly IBootTimeReader _boot;
    private readonly ISensorService _sensors;
    private readonly INetworkDiagnosticsService _network;
    private readonly IUnifiedCleanupCoordinator _cleanup;
    private readonly IInstalledAppService _apps;
    private readonly IProcessService _processes;
    private readonly IDefaultSettingsDriftService _defaults;
    private readonly IAppLogger _logger;

    public HealthCheckService(
        IStorageService storage,
        IMemoryDiagnosticsService memory,
        IBootTimeReader boot,
        ISensorService sensors,
        INetworkDiagnosticsService network,
        IUnifiedCleanupCoordinator cleanup,
        IInstalledAppService apps,
        IProcessService processes,
        IDefaultSettingsDriftService defaults,
        IAppLogger logger)
    {
        _storage = storage;
        _memory = memory;
        _boot = boot;
        _sensors = sensors;
        _network = network;
        _cleanup = cleanup;
        _apps = apps;
        _processes = processes;
        _defaults = defaults;
        _logger = logger;
    }

    public Task<HealthCheckReport> RunAsync(
        IProgress<HealthCheckStageResult>? progress = null,
        CancellationToken cancellationToken = default)
    {
        var runner = new HealthCheckRunner(new[]
        {
            new HealthCheckProbe(HealthStage.PcInformation, PcInformationAsync),
            new HealthCheckProbe(HealthStage.Network, NetworkAsync),
            new HealthCheckProbe(HealthStage.Space, SpaceAsync),
            new HealthCheckProbe(HealthStage.Apps, AppsAsync),
            new HealthCheckProbe(HealthStage.UsageTraces, UsageTracesAsync),
            new HealthCheckProbe(HealthStage.Defaults, DefaultsAsync),
            new HealthCheckProbe(HealthStage.Startup, StartupAsync),
        });

        return runner.RunAsync(progress, cancellationToken);
    }

    private async Task<HealthCheckStageResult> PcInformationAsync(CancellationToken cancellationToken)
    {
        var parts = new List<string>();
        var reasons = new List<string>();

        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync(cancellationToken).ConfigureAwait(false);
            DriveSpace? tightest = drives
                .Where(drive => drive.TotalBytes > 0)
                .OrderBy(drive => (double)drive.FreeBytes / drive.TotalBytes)
                .FirstOrDefault();

            parts.Add($"{drives.Count} drive(s)");
            if (tightest is not null)
            {
                double freePercent = (double)tightest.FreeBytes / tightest.TotalBytes * 100;
                parts.Add($"{freePercent:0}% free on {tightest.Name}");
            }
        }
        catch (OperationCanceledException)
        {
            throw;
        }
        catch (Exception ex)
        {
            _logger.Error("Health check could not read drives.", ex);
            reasons.Add("drive space: " + ex.Message);
        }

        try
        {
            ExtendedMemorySnapshot memory = _memory.GetExtendedSnapshot();
            parts.Add($"{ByteFormatter.Format((long)memory.TotalPhysicalBytes)} RAM, {memory.LoadPercent}% in use");
        }
        catch (Exception ex)
        {
            _logger.Error("Health check could not read memory.", ex);
            reasons.Add("memory: " + ex.Message);
        }

        try
        {
            BootTimeReadResult boot = _boot.ReadRecent(1);
            if (boot.Samples.Count > 0)
            {
                parts.Add($"last boot {boot.Samples[0].BootMilliseconds / 1000.0:0.0} s");
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Health check could not read boot time.", ex);
            reasons.Add("boot time: " + ex.Message);
        }

        try
        {
            double[] measured = _sensors.Temperatures
                .Where(reading => reading.Status == SensorStatus.Ok && reading.Celsius is not null)
                .Select(reading => reading.Celsius!.Value)
                .ToArray();

            if (measured.Length > 0)
            {
                parts.Add($"{measured.Max():0} °C");
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Health check could not read the thermal zone.", ex);
            reasons.Add("temperature: " + ex.Message);
        }

        return parts.Count == 0
            ? Unavailable(HealthStage.PcInformation, "No system reading was available: " + string.Join("; ", reasons))
            : Done(HealthStage.PcInformation, string.Join(" · ", parts));
    }

    private async Task<HealthCheckStageResult> NetworkAsync(CancellationToken cancellationToken)
    {
        NetworkDiagnosticsSummary summary = await _network
            .RunDiagnosticsAsync(cancellationToken)
            .ConfigureAwait(false);

        string adapter = summary.Adapter is null ? "no adapter" : summary.Adapter.Name;
        string reach = summary.HasInternet ? "internet reachable" : "no internet";
        return Done(HealthStage.Network, $"{summary.OverallStatus} · {adapter} · {reach}");
    }

    private async Task<HealthCheckStageResult> SpaceAsync(CancellationToken cancellationToken)
    {
        UnifiedScanReport scan = await _cleanup
            .RunFullScanAsync(cancellationToken)
            .ConfigureAwait(false);

        return new HealthCheckStageResult(
            HealthStage.Space,
            HealthCheckStages.Title(HealthStage.Space),
            HealthCheckOutcome.Done,
            $"{ByteFormatter.Format(scan.TotalPotentialRecoveryBytes)} across {scan.Items.Count} candidate(s) " +
            $"(safe {ByteFormatter.Format(scan.SafeTierBytes)} · caution {ByteFormatter.Format(scan.CautionTierBytes)})",
            Bytes: scan.TotalPotentialRecoveryBytes,
            Items: scan.Items.Count);
    }

    private async Task<HealthCheckStageResult> AppsAsync(CancellationToken cancellationToken)
    {
        IReadOnlyList<InstalledApp> apps = await _apps
            .GetInstalledAppsAsync(cancellationToken)
            .ConfigureAwait(false);

        InstalledApp? largest = apps
            .Where(app => app.SizeBytes > 0)
            .OrderByDescending(app => app.SizeBytes)
            .FirstOrDefault();

        string detail = largest is null
            ? $"{apps.Count} app(s) installed; no size was reported by the registry."
            : $"{apps.Count} app(s) installed · largest {largest.Name} ({ByteFormatter.Format(largest.SizeBytes)})";

        return new HealthCheckStageResult(
            HealthStage.Apps,
            HealthCheckStages.Title(HealthStage.Apps),
            HealthCheckOutcome.Done,
            detail,
            Bytes: largest?.SizeBytes,
            Items: apps.Count);
    }

    /// <summary>
    /// Measured shell history only: the counts are the items themselves, never a guess. Cache-type
    /// traces (thumbnail/icon cache, WER archives) are measured by the Space stage's scan.
    /// </summary>
    private Task<HealthCheckStageResult> UsageTracesAsync(CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();

        try
        {
            string recent = Environment.GetFolderPath(Environment.SpecialFolder.Recent);
            int recentCount = CountFiles(recent);
            int jumpCount = CountFiles(Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
                @"Microsoft\Windows\Recent\AutomaticDestinations"));
            int runCount = CountRunHistory();

            int total = recentCount + jumpCount + runCount;
            string detail = $"{recentCount} recent item(s) · {jumpCount} jump-list entr(ies) · " +
                            $"{runCount} Run dialog entr(ies)";

            return Task.FromResult(new HealthCheckStageResult(
                HealthStage.UsageTraces,
                HealthCheckStages.Title(HealthStage.UsageTraces),
                HealthCheckOutcome.Done,
                detail,
                Items: total));
        }
        catch (Exception ex)
        {
            _logger.Error("Health check could not count usage traces.", ex);
            return Task.FromResult(Unavailable(
                HealthStage.UsageTraces,
                "The shell history could not be counted: " + ex.Message));
        }
    }

    private static int CountFiles(string folder)
    {
        if (string.IsNullOrWhiteSpace(folder) || !Directory.Exists(folder))
        {
            return 0;
        }

        try
        {
            return Directory.EnumerateFiles(folder).Count();
        }
        catch (IOException)
        {
            return 0;
        }
        catch (UnauthorizedAccessException)
        {
            return 0;
        }
    }

    /// <summary>The Run dialog keeps its history under HKCU\...\Explorer\RunMRU; read only.</summary>
    private static int CountRunHistory()
    {
        using RegistryKey? key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Explorer\RunMRU");
        return key?.GetValueNames().Count(name => name != "MRUList") ?? 0;
    }

    private Task<HealthCheckStageResult> DefaultsAsync(CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();

        try
        {
            PCManager.Core.Restore.DefaultSettingsReport report = _defaults.Measure();
            int available = report.Rows.Count(row => row.IsAvailable);
            string detail = report.ChangedCount == 0
                ? $"No default-setting drift across {available} measured row(s)."
                : $"{report.ChangedCount} default setting(s) differ from the accepted baseline; " +
                  "open Restore to review them.";
            return Task.FromResult(Done(HealthStage.Defaults, detail));
        }
        catch (Exception ex)
        {
            _logger.Error("Health default-settings check failed.", ex);
            return Task.FromResult(Unavailable(
                HealthStage.Defaults,
                $"The default-settings drift check could not run: {ex.Message}"));
        }
    }

    private async Task<HealthCheckStageResult> StartupAsync(CancellationToken cancellationToken)
    {
        IReadOnlyList<StartupApp> apps = await _processes
            .GetStartupAppsAsync(cancellationToken)
            .ConfigureAwait(false);

        int enabled = apps.Count(app => app.IsEnabled);
        return new HealthCheckStageResult(
            HealthStage.Startup,
            HealthCheckStages.Title(HealthStage.Startup),
            HealthCheckOutcome.Done,
            $"{enabled} of {apps.Count} startup entr(ies) enabled; measured impact arrives with the Startup page.",
            Items: enabled);
    }

    private static HealthCheckStageResult Done(HealthStage stage, string detail) =>
        new(stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Done, detail);

    private static HealthCheckStageResult Unavailable(HealthStage stage, string detail) =>
        new(stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Unavailable, detail);
}
