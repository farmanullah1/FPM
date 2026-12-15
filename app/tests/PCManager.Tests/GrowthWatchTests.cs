// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Storage;
using Xunit;

namespace PCManager.Tests;

public sealed class GrowthWatchTests
{
    private const long Gb = 1_073_741_824;
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void One_sample_is_reported_as_no_snapshot()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 100,
            Points(Now, (0, 100 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.NoSnapshot, row.Availability);
        Assert.Contains("No snapshot", row.Message);
        Assert.Equal(ForecastConfidence.None, row.Confidence);
    }

    [Fact]
    public void Two_samples_are_not_enough_and_say_so()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 90,
            Points(Now, (0, 100 * Gb), (2, 90 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.NotEnoughData, row.Availability);
        Assert.Contains("a forecast needs 3", row.Message);
    }

    [Fact]
    public void Enough_samples_within_a_day_still_wait()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 100,
            Points(Now, (0, 100 * Gb), (0.2, 100 * Gb), (0.4, 99 * Gb), (0.6, 99 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.NotEnoughData, row.Availability);
        Assert.Contains("one day", row.Message);
    }

    [Fact]
    public void Flat_free_space_is_stable_without_a_date()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 100,
            Points(Now, (0, 100 * Gb), (1, 100 * Gb), (2, 100 * Gb), (3, 100 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.Stable, row.Availability);
        Assert.Null(row.LowSpaceDate);
        Assert.Contains("holding steady", row.Message);
    }

    [Fact]
    public void A_steady_decline_forecasts_the_low_space_date_with_high_confidence()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 90,
            Points(Now,
                (0, 100 * Gb), (1, 99 * Gb), (2, 98 * Gb), (3, 97 * Gb), (4, 96 * Gb),
                (5, 95 * Gb), (6, 94 * Gb), (7, 93 * Gb), (8, 92 * Gb), (9, 91 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.Forecast, row.Availability);
        Assert.Equal(ForecastConfidence.High, row.Confidence);
        Assert.Equal(80, Math.Round((row.LowSpaceDate!.Value - Now).TotalDays), 0);
        Assert.Contains("minimum arrives around", row.Message);
    }

    [Fact]
    public void Free_space_already_under_the_minimum_alerts_now()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 5,
            Points(Now, (0, 9 * Gb), (1, 8 * Gb), (2, 7 * Gb), (3, 6 * Gb), (4, 5 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10));

        Assert.Equal(GrowthAvailability.BelowThreshold, row.Availability);
        Assert.Contains(row.Alerts, alert => alert.Contains("already at or below"));
    }

    [Theory]
    [InlineData(3, 1.0, 0.99, ForecastConfidence.Low)]
    [InlineData(4, 2.0, 0.6, ForecastConfidence.Medium)]
    [InlineData(7, 3.0, 0.85, ForecastConfidence.High)]
    [InlineData(7, 3.0, 0.4, ForecastConfidence.Low)]
    public void Confidence_follows_samples_span_and_fit(
        int samples, double span, double r2, ForecastConfidence expected) =>
        Assert.Equal(expected, GrowthForecastCalculator.ConfidenceFor(samples, span, r2));

    [Fact]
    public void Exceeding_the_used_budget_raises_a_text_alert()
    {
        VolumeGrowthRow row = Analyze(
            freeGb: 40,
            Points(Now, (0, 60 * Gb), (1, 50 * Gb), (2, 40 * Gb)),
            new VolumeLimits(MinimumFreeGb: 10, BudgetUsedGb: 50),
            totalGb: 100);

        Assert.Contains(row.Alerts, alert => alert.Contains("budget"));
    }

    [Fact]
    public void A_spike_in_the_last_day_is_flagged_as_unusual_growth()
    {
        var points = new List<VolumePoint>
        {
            new(Now.AddDays(-4), 100 * Gb),
            new(Now.AddDays(-3), 100 * Gb - 200_000_000),
            new(Now.AddDays(-2), 100 * Gb - 400_000_000),
            new(Now.AddDays(-1), 100 * Gb - 600_000_000),
            new(Now, 100 * Gb - 600_000_000 - 2 * Gb - 400_000_000),
        };

        VolumeGrowthRow row = Analyze(freeGb: 97, points, new VolumeLimits(MinimumFreeGb: 10));

        Assert.Contains(row.Alerts, alert => alert.Contains("unusual") || alert.Contains("fell"));
        Assert.Contains("FPM makes no change", row.Alerts.Single(alert => alert.Contains("fell")));
    }

    [Fact]
    public void A_normal_day_is_not_flagged()
    {
        var points = new List<VolumePoint>
        {
            new(Now.AddDays(-3), 100 * Gb),
            new(Now.AddDays(-2), 100 * Gb - 200_000_000),
            new(Now.AddDays(-1), 100 * Gb - 400_000_000),
            new(Now, 100 * Gb - 600_000_000),
        };

        VolumeGrowthRow row = Analyze(freeGb: 99, points, new VolumeLimits(MinimumFreeGb: 10));

        Assert.DoesNotContain(row.Alerts, alert => alert.Contains("fell"));
    }

    [Fact]
    public async Task A_report_records_one_snapshot_and_reads_the_volume()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });

        StorageGrowthReport report = await sandbox.Service.GetReportAsync(recordSnapshot: true);

        Assert.True(report.IsAvailable);
        Assert.Equal(1, report.SnapshotCount);
        VolumeGrowthRow row = Assert.Single(report.Volumes);
        Assert.Equal("C:", row.Name);
        Assert.Equal(80 * Gb, row.FreeBytes);
        Assert.True(File.Exists(sandbox.Service.HistoryFilePath));
    }

    [Fact]
    public async Task Snapshots_survive_a_new_service_instance()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        await sandbox.Service.GetReportAsync(recordSnapshot: true);

        var reopened = new GrowthWatchService(
            sandbox.Storage, sandbox.Logger, sandbox.Root, () => sandbox.Clock.Now);
        StorageGrowthReport report = await reopened.GetReportAsync(recordSnapshot: false);

        Assert.Equal(1, report.SnapshotCount);
        Assert.Equal(80 * Gb, Assert.Single(report.Volumes).FreeBytes);
    }

    [Fact]
    public async Task Snapshots_are_throttled_to_one_every_six_hours()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });

        await sandbox.Service.GetReportAsync(recordSnapshot: true);
        await sandbox.Service.GetReportAsync(recordSnapshot: true);
        Assert.Equal(1, (await sandbox.Service.GetReportAsync(false)).SnapshotCount);

        sandbox.Clock.Now = Now.AddHours(7);
        StorageGrowthReport later = await sandbox.Service.GetReportAsync(recordSnapshot: true);

        Assert.Equal(2, later.SnapshotCount);
    }

    [Fact]
    public async Task Pausing_stops_new_snapshots_without_hiding_history()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        await sandbox.Service.GetReportAsync(recordSnapshot: true);
        sandbox.Clock.Now = Now.AddDays(1);

        sandbox.Service.SetPaused(true);
        StorageGrowthReport paused = await sandbox.Service.GetReportAsync(recordSnapshot: true);

        Assert.True(sandbox.Service.IsPaused);
        Assert.Equal(1, paused.SnapshotCount);
        Assert.Single(paused.Volumes);
    }

    [Fact]
    public async Task Retention_drops_snapshots_older_than_the_window()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        await sandbox.Service.GetReportAsync(recordSnapshot: true);

        sandbox.Clock.Now = Now.AddDays(10);
        sandbox.Service.SetRetention(SnapshotRetention.Days7);
        StorageGrowthReport report = await sandbox.Service.GetReportAsync(recordSnapshot: true);

        Assert.Equal(1, report.SnapshotCount);
    }

    [Fact]
    public async Task Clearing_history_keeps_the_volume_row_but_drops_snapshots()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        await sandbox.Service.GetReportAsync(recordSnapshot: true);

        sandbox.Service.ClearHistory();
        StorageGrowthReport report = await sandbox.Service.GetReportAsync(recordSnapshot: false);

        Assert.Equal(0, report.SnapshotCount);
        Assert.Equal(GrowthAvailability.NoSnapshot, Assert.Single(report.Volumes).Availability);
    }

    [Fact]
    public async Task Limits_survive_a_new_service_instance()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        sandbox.Service.SetLimits("C:", minimumFreeGb: 25, budgetUsedGb: 70);

        var reopened = new GrowthWatchService(
            sandbox.Storage, sandbox.Logger, sandbox.Root, () => sandbox.Clock.Now);
        StorageGrowthReport report = await reopened.GetReportAsync(recordSnapshot: false);

        VolumeGrowthRow row = Assert.Single(report.Volumes);
        Assert.Equal(25, row.Limits.MinimumFreeGb);
        Assert.Equal(70, row.Limits.BudgetUsedGb);
    }

    [Fact]
    public async Task Export_writes_a_file_inside_the_data_folder()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });
        await sandbox.Service.GetReportAsync(recordSnapshot: true);

        string path = sandbox.Service.Export();

        Assert.True(File.Exists(path));
        Assert.StartsWith(sandbox.Root, path, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public async Task A_drive_read_failure_returns_an_unavailable_report()
    {
        using var sandbox = new Sandbox();
        sandbox.Storage.Failure = new IOException("no drives");

        StorageGrowthReport report = await sandbox.Service.GetReportAsync(recordSnapshot: true);

        Assert.False(report.IsAvailable);
        Assert.Contains("no drives", report.UnavailableReason);
        Assert.Empty(report.Volumes);
        Assert.Single(sandbox.Logger.Errors);
    }

    [Fact]
    public async Task A_corrupt_history_is_reported_instead_of_reset()
    {
        using var sandbox = new Sandbox();
        Directory.CreateDirectory(Path.GetDirectoryName(sandbox.Service.HistoryFilePath)!);
        File.WriteAllText(sandbox.Service.HistoryFilePath, "{ not json");
        sandbox.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 100 * Gb, FreeBytes = 80 * Gb });

        StorageGrowthReport report = await sandbox.Service.GetReportAsync(recordSnapshot: false);

        Assert.False(report.IsAvailable);
        Assert.Contains("could not be read", report.UnavailableReason);
    }

    private static VolumeGrowthRow Analyze(
        double freeGb,
        IReadOnlyList<VolumePoint> points,
        VolumeLimits limits,
        double totalGb = 100) =>
        GrowthForecastCalculator.Analyze(
            new VolumeSnapshot("C:", (long)(totalGb * Gb), (long)(freeGb * Gb)),
            points,
            limits,
            Now);

    private static List<VolumePoint> Points(DateTime start, params (double Day, long Free)[] values) =>
        values.Select(value => new VolumePoint(start.AddDays(value.Day), value.Free)).ToList();

    private sealed class Sandbox : IDisposable
    {
        public Sandbox()
        {
            Root = Path.Combine(Path.GetTempPath(), "fpm-growth-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(Root);
            Service = new GrowthWatchService(Storage, Logger, Root, () => Clock.Now);
        }

        public string Root { get; }
        public FakeClock Clock { get; } = new() { Now = Now };
        public FakeStorage Storage { get; } = new();
        public FakeLogger Logger { get; } = new();
        public GrowthWatchService Service { get; }

        public void Dispose()
        {
            try
            {
                if (Directory.Exists(Root))
                {
                    Directory.Delete(Root, recursive: true);
                }
            }
            catch (IOException)
            {
            }
        }
    }

    private sealed class FakeClock
    {
        public DateTime Now { get; set; }
    }

    private sealed class FakeStorage : IStorageService
    {
        public List<DriveSpace> Drives { get; } = new();
        public Exception? Failure { get; set; }

        public Task<IReadOnlyList<DriveSpace>> GetDrivesAsync(CancellationToken cancellationToken = default) =>
            Failure is not null
                ? Task.FromException<IReadOnlyList<DriveSpace>>(Failure)
                : Task.FromResult<IReadOnlyList<DriveSpace>>(Drives.ToArray());

        public Task<IReadOnlyList<LargeFile>> FindLargeFilesAsync(
            string path, long minSizeBytes, CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<LargeFile>>(Array.Empty<LargeFile>());

        public bool GetStorageSenseEnabled() => false;

        public OperationResult SetStorageSenseEnabled(bool enabled) => OperationResult.Ok("ok");
    }

    private sealed class FakeLogger : IAppLogger
    {
        public List<string> Errors { get; } = new();
        public string LogFilePath => "test.log";

        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null) => Errors.Add(message);
    }
}
