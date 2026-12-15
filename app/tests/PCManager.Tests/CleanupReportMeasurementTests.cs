// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V8-08c evidence: the report's freed figure must come from the executor's second free-space
/// read, not from the scan estimate or the sum of deleted file lengths. The fake probe only makes
/// that real two-read mechanism deterministic; the files are really deleted by the real executor.
/// </summary>
public sealed class CleanupReportMeasurementTests
{
    [Fact]
    public async Task The_executor_re_measures_free_space_after_deleting_and_the_report_uses_that_measurement()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-measure-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        string first = Path.Combine(root, "first.bin");
        string second = Path.Combine(root, "second.bin");
        File.WriteAllBytes(first, new byte[8]);
        File.WriteAllBytes(second, new byte[8]);

        try
        {
            var probe = new SequenceFreeSpaceProbe(1_000_000, 1_012_000);
            var finished = new List<CleanupItemResult>();
            CleanupExecutor executor = CreateExecutor(probe);

            CleanupReport report = await executor.ExecuteAsync(
                Plan(root, bytes: 16, files: 2),
                dryRun: false,
                onItemFinished: finished.Add);

            Assert.Equal(2, probe.Calls);
            Assert.Single(finished);
            Assert.Equal(16, report.BytesDeleted);
            Assert.Equal(12_000, report.MeasuredFreedBytes);
            Assert.NotEqual(report.BytesDeleted, report.MeasuredFreedBytes);

            CleanupDriveMeasurement measurement = Assert.Single(report.DriveMeasurements);
            Assert.Equal(1_000_000, measurement.FreeBefore);
            Assert.Equal(1_012_000, measurement.FreeAfter);
            Assert.Equal(12_000, measurement.Delta);
            Assert.Equal(measurement.Text, Assert.Single(report.DriveChanges));
            Assert.False(File.Exists(first));
            Assert.False(File.Exists(second));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public async Task A_free_space_drop_reports_no_freed_bytes_instead_of_using_the_deleted_file_total()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-measure-drop-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        string file = Path.Combine(root, "cache.bin");
        File.WriteAllBytes(file, new byte[8]);

        try
        {
            var probe = new SequenceFreeSpaceProbe(2_000_000, 1_999_000);
            CleanupReport report = await CreateExecutor(probe).ExecuteAsync(
                Plan(root, bytes: 8, files: 1),
                dryRun: false);

            Assert.Equal(8, report.BytesDeleted);
            Assert.Equal(0, report.MeasuredFreedBytes);
            CleanupDriveMeasurement measurement = Assert.Single(report.DriveMeasurements);
            Assert.Equal(-1_000, measurement.Delta);
            Assert.Contains("-1000 B", measurement.Text, StringComparison.Ordinal);
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    private static CleanupExecutor CreateExecutor(IFreeSpaceProbe probe) =>
        new(
            new SafetyGuard(new MeasurementWhitelist()),
            new MeasurementLog(),
            new TestLogger(),
            new MeasurementRecycleBin(),
            new MeasurementElevation(),
            new MeasurementQuarantine(),
            new MeasurementSettings(),
            probe);

    private static CleanupPlan Plan(string root, long bytes, int files) => new()
    {
        Items = new[]
        {
            new CleanupPlanItem(
                1,
                "measure.test",
                "Measured files",
                new[] { root },
                bytes,
                files,
                CleanupTier.Safe,
                CleanupActionKind.DeleteContents,
                TimeSpan.Zero,
                RequiresElevation: false,
                RequiresAppClosed: false,
                ProcessName: null),
        },
    };

    private sealed class SequenceFreeSpaceProbe(params long[] values) : IFreeSpaceProbe
    {
        private int _index;

        public int Calls { get; private set; }

        public long? GetAvailableFreeSpace(string drive)
        {
            Calls++;
            return _index < values.Length ? values[_index++] : values[^1];
        }
    }

    private sealed class MeasurementSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => true;

        public void Save()
        {
        }
    }

    private sealed class MeasurementWhitelist : IWhitelistService
    {
        public string FilePath => "whitelist.txt";

        public IReadOnlyList<string> GetEntries() => Array.Empty<string>();

        public bool IsWhitelisted(string path) => false;

        public void Reload()
        {
        }

        public void Add(string path)
        {
        }

        public bool Remove(string path) => false;
    }

    private sealed class MeasurementLog : ICleanupLog
    {
        public string FilePath => "cleanup_log.txt";

        public void Write(CleanupPlanItem item, CleanupItemOutcome outcome, long bytes, string detail)
        {
        }

        public void WriteLine(string message)
        {
        }
    }

    private sealed class MeasurementRecycleBin : IRecycleBinService
    {
        public long GetSize() => 0;

        public long Empty() => 0;
    }

    private sealed class MeasurementElevation : IElevationService
    {
        public bool IsHelperAvailable => false;

        public Task<Core.Elevation.ElevationOutcome> RunAsync(
            Core.Elevation.HelperCommand command,
            string? ruleId = null,
            IReadOnlyList<string>? domains = null,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(Core.Elevation.ElevationOutcome.Failed("The helper is not available in tests."));

        public Task<Core.Debloat.DebloatHelperOutcome> RunDebloatAsync(
            Core.Elevation.HelperCommand command,
            string tweakId,
            IReadOnlyList<Core.Debloat.RegistryValueState>? restore = null,
            string targetUser = "",
            CancellationToken cancellationToken = default) =>
            Task.FromResult(new Core.Debloat.DebloatHelperOutcome());

        public Task<Core.Elevation.ElevationOutcome> RunTroubleshootAsync(
            Core.Elevation.HelperCommand command,
            Core.Elevation.TroubleshootRequest request,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(Core.Elevation.ElevationOutcome.Failed("The helper is not available in tests."));
    }

    private sealed class MeasurementQuarantine : IQuarantineService
    {
        public string RootPath => "quarantine";

        public string ManifestPath => "quarantine.json";

        public IReadOnlyList<QuarantineEntry> GetEntries() => Array.Empty<QuarantineEntry>();

        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths,
            string ruleId,
            string reason) => Array.Empty<QuarantineFileResult>();

        public OperationResult Restore(string entryId) => OperationResult.Ok("not exercised");

        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
    }
}
