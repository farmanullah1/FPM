// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: source facts behind the read-only scanner golden vectors and behavior tests.
/// Fixtures use temporary folders only and restore nothing outside them.
/// </summary>
public sealed class CleanupScannerTests
{
    [Fact]
    public void Minimum_age_and_recursion()
    {
        using var fixture = MeasureFixture.Create(
            [("old.bin", 100, 120), ("fresh.bin", 50, 5), ("sub/older.log", 300, 200)]);

        CleanupScanner.Measurement measurement = CleanupScanner.Measure(
            [fixture.Root], TimeSpan.FromMinutes(60), [], CancellationToken.None);

        Assert.Equal(400, measurement.Bytes);
        Assert.Equal(2, measurement.FileCount);
        Assert.Equal(1, measurement.FolderCount);
        Assert.NotNull(measurement.Oldest);
        Assert.NotNull(measurement.Newest);
    }

    [Fact]
    public void Extension_filter_keeps_only_matching_old_files()
    {
        using var fixture = MeasureFixture.Create(
            [("a.part", 10, 100), ("b.exe", 20, 100), ("c.part", 40, 10), ("sub/d.mdm", 7, 200)]);

        CleanupScanner.Measurement measurement = CleanupScanner.Measure(
            [fixture.Root], TimeSpan.FromMinutes(30), [".part", ".mdm"], CancellationToken.None);

        Assert.Equal(17, measurement.Bytes);
        Assert.Equal(2, measurement.FileCount);
        Assert.Equal(1, measurement.FolderCount);
    }

    [Fact]
    public void Empty_root_measures_nothing()
    {
        using var fixture = MeasureFixture.Create([]);

        CleanupScanner.Measurement measurement = CleanupScanner.Measure(
            [fixture.Root], TimeSpan.Zero, [], CancellationToken.None);

        Assert.Equal(0, measurement.Bytes);
        Assert.Equal(0, measurement.FileCount);
        Assert.Equal(0, measurement.FolderCount);
        Assert.Null(measurement.Oldest);
        Assert.Null(measurement.Newest);
    }

    [Fact]
    public async Task Scan_filters_orders_and_selects_rows()
    {
        using var fixture = MeasureFixture.Create(
        [
            ("safe/old.bin", 100, 120),
            ("safe/sub/old.log", 50, 90),
            ("blocked/x.bin", 500, 120),
            ("fresh/y.bin", 600, 5),
            ("caution/c.bin", 200, 120),
            ("appclosed/a.bin", 400, 120),
            ("zero/z.bin", 0, 120)
        ]);
        string Root(string relative) => Path.Combine(fixture.Root, relative);
        CleanupRule Rule(string id, CleanupTier tier, string? root, string? processName = null) => new()
        {
            Id = id,
            Category = "Test cache",
            Application = "Test app",
            Name = id,
            Description = "Test rule",
            SafetyNote = "Test safety note",
            RebuildImpact = "Test rebuild",
            Tier = tier,
            Confidence = DetectionConfidence.Verified,
            Roots = root is null ? [] : [Root(root)],
            MinimumAge = id == "test.safe" ? TimeSpan.FromMinutes(30) : TimeSpan.Zero,
            RequiresAppClosed = processName is not null,
            ProcessName = processName
        };
        var rules = new[]
        {
            Rule("test.safe", CleanupTier.Safe, "safe"),
            new CleanupRule
            {
                Id = "test.recycle",
                Category = "Windows cleanup",
                Application = "Recycle Bin",
                Name = "Recycle Bin",
                Description = "Test recycle",
                SafetyNote = "Test",
                RebuildImpact = "Test",
                Tier = CleanupTier.Safe,
                Action = CleanupActionKind.EmptyRecycleBin
            },
            Rule("test.caution", CleanupTier.Caution, "caution"),
            Rule("test.app-closed", CleanupTier.Safe, "appclosed", "fpm-no-such-process"),
            Rule("test.zero", CleanupTier.Safe, "zero"),
            new CleanupRule
            {
                Id = "test.filtered",
                Category = "Test cache",
                Application = "Test app",
                Name = "test.filtered",
                Description = "Test rule",
                SafetyNote = "Test safety note",
                RebuildImpact = "Test rebuild",
                Tier = CleanupTier.Safe,
                Confidence = DetectionConfidence.Verified,
                Roots = [Root("blocked"), Root("fresh")],
                MinimumAge = TimeSpan.FromMinutes(60)
            }
        };
        var scanner = new CleanupScanner(
            new GoldenScanCatalog(rules, []),
            new GoldenWhitelist([Root("blocked")]),
            new GoldenRecycleBin(4096),
            new GoldenLogger());

        CleanupScanResult result = await scanner.ScanAsync();

        Assert.Equal(
            ["test.safe", "test.recycle", "test.caution", "test.app-closed", "test.zero"],
            result.Items.Select(item => item.Rule.Id));
        Assert.Equal(Enumerable.Range(1, 5), result.Items.Select(item => item.Number));
        Assert.Equal(150, result.Items[0].Bytes);
        Assert.Equal(2, result.Items[0].FileCount);
        Assert.Equal(1, result.Items[0].FolderCount);
        Assert.True(result.Items[0].IsSelected);
        Assert.False(result.Items[2].IsSelected);
        Assert.True(result.Items[3].IsSelected);
        Assert.Equal(0, result.Items[4].Bytes);
        Assert.Equal(1, result.Items[4].FileCount);
        Assert.Equal(4, result.SelectableCount);
        Assert.Equal(4646, result.SelectedBytes);
        Assert.Equal("4.73 KB found · 4.54 KB selected", result.TotalText);
    }

    private sealed class MeasureFixture : IDisposable
    {
        private MeasureFixture(string root) => Root = root;

        public string Root { get; }

        public static MeasureFixture Create((string Path, int Bytes, int AgeMinutes)[] files)
        {
            string root = Path.Combine(Path.GetTempPath(), "fpm-test-measure-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(root);
            DateTime now = DateTime.UtcNow;
            foreach ((string relative, int bytes, int ageMinutes) in files)
            {
                string full = Path.Combine(root, relative.Replace('/', Path.DirectorySeparatorChar));
                Directory.CreateDirectory(Path.GetDirectoryName(full)!);
                File.WriteAllBytes(full, new byte[bytes]);
                File.SetLastWriteTimeUtc(full, now.AddMinutes(-ageMinutes));
            }
            return new MeasureFixture(root);
        }

        public void Dispose()
        {
            try { Directory.Delete(Root, recursive: true); } catch { }
        }
    }
}
