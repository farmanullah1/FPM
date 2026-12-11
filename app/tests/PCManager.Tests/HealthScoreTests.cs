// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Diagnostics;
using Xunit;

namespace PCManager.Tests;

public sealed class HealthScoreTests
{
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void Healthy_readings_score_a_hundred_with_no_deductions()
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = 500,
            DriveTotalBytes = 1_000,
            DriveName = "C:",
            MemoryUsedPercent = 40,
            QuarantineBytes = 0,
            QuarantineFileCount = 0,
            CleanupRunCount = 0,
            TemperatureCelsius = 55,
        });

        Assert.True(report.IsScored);
        Assert.Equal(100, report.Score);
        Assert.Equal("Good", report.BandWord);
        Assert.False(report.HasDeductions);
        Assert.Contains("no deductions", report.Message);
        Assert.Equal(4, report.AvailableCount);
        Assert.False(report.Factors.Single(factor => factor.Key == "boot").IsAvailable);
    }

    [Theory]
    [InlineData(0, 25)]
    [InlineData(50, 17)]   // 5% free: ceil(10/15*25)
    [InlineData(150, 0)]
    public void Drive_space_deduction_scales_below_the_comfort_line(long free, int expected)
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = free,
            DriveTotalBytes = 1_000,
        });

        Assert.Equal(expected, report.Factors.Single(factor => factor.Key == "disk").Deduction);
    }

    [Fact]
    public void The_drive_line_itself_costs_nothing_and_one_point_below_costs_one()
    {
        Assert.Equal(0, DiskDeduction(150));
        Assert.Equal(1, DiskDeduction(149));
        Assert.Equal(25, DiskDeduction(0));
    }

    [Theory]
    [InlineData(70, 0)]
    [InlineData(71, 1)]
    [InlineData(85, 10)]
    [InlineData(100, 20)]
    public void Memory_deduction_starts_above_seventy_percent(double used, int expected)
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            MemoryUsedPercent = used,
        });

        Assert.Equal(expected, report.Factors.Single(factor => factor.Key == "memory").Deduction);
    }

    [Fact]
    public void Quarantine_costs_a_point_per_file_until_the_cap()
    {
        Assert.Equal(0, QuarantineDeduction(files: 0, bytes: 0));
        Assert.Equal(1, QuarantineDeduction(files: 2, bytes: 1_048));
        Assert.Equal(5, QuarantineDeduction(files: 1, bytes: 536_870_912));
        Assert.Equal(10, QuarantineDeduction(files: 40, bytes: 8L * 1_073_741_824));
    }

    [Fact]
    public void Cleanup_recency_is_free_for_thirty_days_and_capped_after()
    {
        Assert.Equal(0, CleanupDeduction(days: 30));
        Assert.Equal(1, CleanupDeduction(days: 31));
        Assert.Equal(5, CleanupDeduction(days: 60));
        Assert.Equal(10, CleanupDeduction(days: 400));
    }

    [Fact]
    public void No_cleanup_run_is_explained_without_a_deduction()
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs { NowUtc = Now });

        HealthFactor cleanup = report.Factors.Single(factor => factor.Key == "cleanup");
        Assert.False(cleanup.IsAvailable);
        Assert.Equal(0, cleanup.Deduction);
        Assert.Contains("No cleanup run", cleanup.Explanation);
    }

    [Theory]
    [InlineData(60, 0)]
    [InlineData(90, 8)]
    [InlineData(120, 15)]
    public void Boot_time_deduction_starts_above_sixty_seconds(int seconds, int expected)
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            LastBootDuration = TimeSpan.FromSeconds(seconds),
        });

        Assert.Equal(Math.Min(10, expected), report.Factors.Single(factor => factor.Key == "boot").Deduction);
    }

    [Theory]
    [InlineData(79, 0)]
    [InlineData(85, 2)]
    [InlineData(100, 5)]
    public void Heat_costs_points_above_eighty_degrees(double celsius, int expected)
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            TemperatureCelsius = celsius,
        });

        Assert.Equal(expected, report.Factors.Single(factor => factor.Key == "temperature").Deduction);
    }

    [Fact]
    public void A_missing_reading_costs_nothing_and_says_why()
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            MemoryUsedPercent = 90,
            MemoryUnavailableReason = null,
        });

        HealthFactor disk = report.Factors.Single(factor => factor.Key == "disk");
        Assert.False(disk.IsAvailable);
        Assert.Equal(0, disk.Deduction);
        Assert.StartsWith("Unavailable:", disk.Explanation);
        Assert.Equal(14, report.Factors.Single(factor => factor.Key == "memory").Deduction);
    }

    [Fact]
    public void With_no_readable_source_the_report_is_unscored_instead_of_perfect()
    {
        HealthScoreReport report = HealthScoreCalculator.Calculate(new HealthScoreInputs { NowUtc = Now });

        Assert.False(report.IsScored);
        Assert.Equal("--", report.ScoreText);
        Assert.Equal("Not enough readings to score", report.BandWord);
        Assert.Equal(0, report.AvailableCount);
        Assert.Contains("no score instead of a guess", report.Message);
    }

    [Theory]
    [InlineData(85, "Good")]
    [InlineData(84, "Fair")]
    [InlineData(70, "Fair")]
    [InlineData(69, "Needs attention")]
    [InlineData(50, "Needs attention")]
    [InlineData(49, "Poor")]
    public void Bands_match_their_edges(int score, string expected) =>
        Assert.Equal(expected, HealthScoreCalculator.BandWord(score));

    [Fact]
    public async Task The_service_scores_from_every_available_source()
    {
        var harness = new Harness();
        harness.Storage.Drives.Add(new DriveSpace { Name = "C:", TotalBytes = 1_000, FreeBytes = 50 });
        harness.Memory.LoadPercent = 85;
        harness.Quarantine.Entries.Add(Entry(bytes: 536_870_912));
        harness.History.Entries.Add(new CleanupHistoryEntry(
            DateTime.UtcNow.AddDays(-2), "plan", false, 0, 0, 0, 0, "run"));
        harness.Boot.Samples.Add(new BootPerformanceSample(DateTime.UtcNow, 90_000));
        harness.Sensors.Readings.Add(new TemperatureReading { Status = SensorStatus.Ok, Celsius = 75 });

        HealthScoreReport report = await harness.Service.EvaluateAsync();

        // disk 17 + memory 10 + quarantine 5 + cleanup 0 + boot 8 + temperature 0 = 40 off.
        Assert.True(report.IsScored);
        Assert.Equal(60, report.Score);
        Assert.Equal("Needs attention", report.BandWord);
        Assert.All(report.Factors, factor => Assert.True(factor.IsAvailable));
    }

    [Fact]
    public async Task A_failing_source_becomes_an_unavailable_factor_with_its_reason()
    {
        var harness = new Harness();
        harness.Storage.Failure = new IOException("drive broken");
        harness.Memory.Failure = new InvalidOperationException("memory broken");
        harness.Quarantine.Failure = new IOException("quarantine broken");
        harness.History.Failure = new IOException("history broken");
        harness.Boot.Failure = new IOException("boot broken");
        harness.Sensors.Failure = new InvalidOperationException("sensors broken");

        HealthScoreReport report = await harness.Service.EvaluateAsync();

        Assert.False(report.IsScored);
        Assert.All(report.Factors, factor => Assert.False(factor.IsAvailable));
        Assert.Contains("drive broken", report.Factors.Single(f => f.Key == "disk").Explanation);
        Assert.Contains("sensors broken", report.Factors.Single(f => f.Key == "temperature").Explanation);
        Assert.Equal(6, harness.Logger.Errors.Count);
    }

    [Fact]
    public async Task An_empty_machine_still_scores_the_readings_that_answer()
    {
        var harness = new Harness();
        harness.Memory.LoadPercent = 40;
        harness.Boot.Error = "The event log is unavailable.";

        HealthScoreReport report = await harness.Service.EvaluateAsync();

        Assert.True(report.IsScored);
        Assert.Equal(100, report.Score);
        Assert.Contains("No fixed drive", report.Factors.Single(f => f.Key == "disk").Explanation);
        Assert.Contains("event log is unavailable", report.Factors.Single(f => f.Key == "boot").Explanation);
    }

    private static int DiskDeduction(long freeOfThousand) =>
        HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = freeOfThousand,
            DriveTotalBytes = 1_000,
        }).Factors.Single(factor => factor.Key == "disk").Deduction;

    private static int QuarantineDeduction(int files, long bytes) =>
        HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            QuarantineFileCount = files,
            QuarantineBytes = bytes,
        }).Factors.Single(factor => factor.Key == "quarantine").Deduction;

    private static int CleanupDeduction(double days) =>
        HealthScoreCalculator.Calculate(new HealthScoreInputs
        {
            NowUtc = Now,
            CleanupRunCount = 1,
            LastCleanupUtc = Now.AddDays(-days),
        }).Factors.Single(factor => factor.Key == "cleanup").Deduction;

    private static QuarantineEntry Entry(long bytes) =>
        new("id", @"C:\Temp\x.tmp", @"C:\Q\x.bin", DateTime.UtcNow, "hash", bytes, "rule", "reason");

    private sealed class Harness
    {
        public Harness()
        {
            Service = new HealthScoreService(
                Storage, Memory, Quarantine, History, Boot, Sensors, Logger);
        }

        public FakeStorage Storage { get; } = new();
        public FakeMemory Memory { get; } = new();
        public FakeQuarantine Quarantine { get; } = new();
        public FakeHistory History { get; } = new();
        public FakeBoot Boot { get; } = new();
        public FakeSensors Sensors { get; } = new();
        public FakeLogger Logger { get; } = new();
        public HealthScoreService Service { get; }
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

    private sealed class FakeMemory : IMemoryDiagnosticsService
    {
        public uint LoadPercent { get; set; }
        public Exception? Failure { get; set; }

        public ExtendedMemorySnapshot GetExtendedSnapshot()
        {
            if (Failure is not null)
            {
                throw Failure;
            }

            return new ExtendedMemorySnapshot(
                8_000, 4_000, LoadPercent, 0, 0, MemoryPressureLevel.Healthy,
                DateTime.UtcNow, Array.Empty<ProcessMemoryItem>());
        }
    }

    private sealed class FakeQuarantine : IQuarantineService
    {
        public List<QuarantineEntry> Entries { get; } = new();
        public Exception? Failure { get; set; }

        public string RootPath => @"C:\Q";
        public string ManifestPath => @"C:\Q\manifest.json";

        public IReadOnlyList<QuarantineEntry> GetEntries() =>
            Failure is not null ? throw Failure : Entries.ToArray();

        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths, string ruleId, string reason) =>
            Array.Empty<QuarantineFileResult>();

        public OperationResult Restore(string entryId) => OperationResult.Fail("not used");

        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
    }

    private sealed class FakeHistory : ICleanupHistoryService
    {
        public List<CleanupHistoryEntry> Entries { get; } = new();
        public Exception? Failure { get; set; }

        public string HistoryFilePath => @"C:\Q\history.jsonl";

        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) =>
            Failure is not null ? throw Failure : Entries.Take(maximum).ToArray();

        public void Add(CleanupReport report)
        {
        }

        public void Clear() => Entries.Clear();
    }

    private sealed class FakeBoot : IBootTimeReader
    {
        public List<BootPerformanceSample> Samples { get; } = new();
        public string? Error { get; set; }
        public Exception? Failure { get; set; }

        public BootTimeReadResult ReadRecent(int maximum) =>
            Failure is not null ? throw Failure : new BootTimeReadResult(Samples.Take(maximum).ToArray(), Error);
    }

    private sealed class FakeSensors : ISensorService
    {
        public List<TemperatureReading> Readings { get; } = new();
        public Exception? Failure { get; set; }

        public BatteryReading Battery => null!;

        public IReadOnlyList<TemperatureReading> Temperatures =>
            Failure is not null ? throw Failure : Readings.ToArray();

        public event EventHandler<BatteryReading>? BatteryChanged
        {
            add { }
            remove { }
        }

        public event EventHandler<IReadOnlyList<TemperatureReading>>? TemperatureChanged
        {
            add { }
            remove { }
        }

        public void SetDemand(bool visible)
        {
        }

        public void Refresh()
        {
        }

        public void Dispose()
        {
        }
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
