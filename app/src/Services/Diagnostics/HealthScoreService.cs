// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Diagnostics;

/// <summary>
/// Reads the six sources the score uses. Every source is guarded on its own: a failing or missing
/// reading becomes an unavailable factor with its reason, and the rest of the score still stands.
/// </summary>
public sealed class HealthScoreService : IHealthScoreService
{
    private readonly IStorageService _storage;
    private readonly IMemoryDiagnosticsService _memory;
    private readonly IQuarantineService _quarantine;
    private readonly ICleanupHistoryService _history;
    private readonly IBootTimeReader _boot;
    private readonly ISensorService _sensors;
    private readonly IAppLogger _logger;

    public HealthScoreService(
        IStorageService storage,
        IMemoryDiagnosticsService memory,
        IQuarantineService quarantine,
        ICleanupHistoryService history,
        IBootTimeReader boot,
        ISensorService sensors,
        IAppLogger logger)
    {
        _storage = storage;
        _memory = memory;
        _quarantine = quarantine;
        _history = history;
        _boot = boot;
        _sensors = sensors;
        _logger = logger;
    }

    public async Task<HealthScoreReport> EvaluateAsync(CancellationToken cancellationToken = default)
    {
        DateTime now = DateTime.UtcNow;
        long? freeBytes = null;
        long? totalBytes = null;
        string driveName = "the system drive";
        string? driveReason = null;

        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync(cancellationToken);
            DriveSpace? tightest = drives
                .Where(drive => drive.TotalBytes > 0)
                .OrderBy(drive => (double)drive.FreeBytes / drive.TotalBytes)
                .FirstOrDefault();

            if (tightest is null)
            {
                driveReason = "No fixed drive reported a size.";
            }
            else
            {
                freeBytes = tightest.FreeBytes;
                totalBytes = tightest.TotalBytes;
                driveName = string.IsNullOrWhiteSpace(tightest.Name) ? "the system drive" : tightest.Name;
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read drive space.", ex);
            driveReason = "Drive space could not be read: " + ex.Message;
        }

        double? memoryUsed = null;
        string? memoryReason = null;
        try
        {
            memoryUsed = _memory.GetExtendedSnapshot().LoadPercent;
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read memory pressure.", ex);
            memoryReason = "Memory could not be read: " + ex.Message;
        }

        long? quarantineBytes = null;
        int quarantineFiles = 0;
        string? quarantineReason = null;
        try
        {
            IReadOnlyList<QuarantineEntry> entries = _quarantine.GetEntries();
            quarantineFiles = entries.Count;
            quarantineBytes = entries.Sum(entry => entry.Bytes);
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read the quarantine list.", ex);
            quarantineReason = "The quarantine list could not be read: " + ex.Message;
        }

        DateTime? lastCleanup = null;
        int cleanupRuns = 0;
        string? cleanupReason = null;
        try
        {
            IReadOnlyList<CleanupHistoryEntry> recent = _history.GetRecent(1);
            cleanupRuns = recent.Count;
            lastCleanup = recent.Count > 0 ? recent[0].CompletedUtc : null;
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read cleanup history.", ex);
            cleanupReason = "Cleanup history could not be read: " + ex.Message;
        }

        TimeSpan? bootDuration = null;
        string? bootReason = null;
        try
        {
            BootTimeReadResult read = _boot.ReadRecent(1);
            if (read.Samples.Count > 0)
            {
                bootDuration = TimeSpan.FromMilliseconds(read.Samples[0].BootMilliseconds);
            }
            else
            {
                bootReason = read.Error ?? "No boot diagnostics event was readable.";
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read boot diagnostics.", ex);
            bootReason = "Boot diagnostics could not be read: " + ex.Message;
        }

        double? temperature = null;
        string? temperatureReason = null;
        try
        {
            IReadOnlyList<TemperatureReading> readings = _sensors.Temperatures;
            double[] measured = readings
                .Where(reading => reading.Status == SensorStatus.Ok && reading.Celsius is not null)
                .Select(reading => reading.Celsius!.Value)
                .ToArray();

            if (measured.Length > 0)
            {
                temperature = measured.Max();
            }
            else
            {
                temperatureReason = readings
                    .FirstOrDefault(reading => !string.IsNullOrWhiteSpace(reading.Reason))?.Reason
                    ?? "No temperature sensor exposed a reading.";
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Health score could not read the thermal zone.", ex);
            temperatureReason = "The thermal zone could not be read: " + ex.Message;
        }

        return HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = now,
            DriveFreeBytes = freeBytes,
            DriveTotalBytes = totalBytes,
            DriveName = driveName,
            DriveUnavailableReason = driveReason,
            MemoryUsedPercent = memoryUsed,
            MemoryUnavailableReason = memoryReason,
            QuarantineBytes = quarantineBytes,
            QuarantineFileCount = quarantineFiles,
            QuarantineUnavailableReason = quarantineReason,
            LastCleanupUtc = lastCleanup,
            CleanupRunCount = cleanupRuns,
            CleanupUnavailableReason = cleanupReason,
            LastBootDuration = bootDuration,
            BootUnavailableReason = bootReason,
            TemperatureCelsius = temperature,
            TemperatureUnavailableReason = temperatureReason,
        });
    }
}
