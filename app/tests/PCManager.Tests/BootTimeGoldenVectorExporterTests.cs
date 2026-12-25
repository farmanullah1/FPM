// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-02: emits the boot-time analysis and card text vectors from the C# oracle
/// (`BootTimeAnalyzer`, `BootTimeReport`, `BootTimeViewModel`) and fails on a mismatch.
/// </summary>
public sealed class BootTimeGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void BootTime_vectors_match_committed_golden_file()
    {
        ExportOrCompare("boot-time.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray { AnalysisVector(), TextVector() };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject AnalysisVector()
    {
        BootPerformanceSample[] samples =
        [
            Sample("2026-11-20 08:00", 21_000),
            Sample("2026-11-28 08:00", 0),
            Sample("2026-11-27 08:00", 25_500),
            Sample("2026-11-29 08:00", 23_000),
            Sample("2026-11-26 08:00", 30_000),
        ];
        BootTimeReport ordered = BootTimeAnalyzer.Build(samples, 2, null);
        BootTimeReport empty = BootTimeAnalyzer.Build([], 5, null);
        BootTimeReport unavailable = BootTimeAnalyzer.Build(
            null, 5, "Windows did not expose boot diagnostics events: access denied");
        BootTimeReport slower = BuildTrend(30_000, 20_000, 22_000);
        BootTimeReport faster = BuildTrend(15_000, 20_000, 22_000);
        BootTimeReport matched = BuildTrend(21_020, 21_000, 21_000);
        BootTimeReport single = BuildTrend(25_000);
        var input = new JsonObject
        {
            ["samples"] = new JsonArray(samples.Select(sample => new JsonObject
            {
                ["timestamp"] = sample.BootTimestamp.ToString("yyyy-MM-dd HH:mm"),
                ["bootMilliseconds"] = sample.BootMilliseconds
            }).ToArray()),
            ["maximum"] = 2,
            ["error"] = "Windows did not expose boot diagnostics events: access denied",
            ["trendCasesMilliseconds"] = new JsonArray
            {
                new JsonArray(30_000, 20_000, 22_000),
                new JsonArray(15_000, 20_000, 22_000),
                new JsonArray(21_020, 21_000, 21_000),
                new JsonArray(25_000)
            }
        };
        var expected = new JsonObject
        {
            ["orderedAvailability"] = ordered.Availability.ToString(),
            ["orderedCount"] = ordered.Samples.Count,
            ["orderedLastSeconds"] = ordered.LastSeconds,
            ["orderedSampleTexts"] = SamplesJson(ordered),
            ["orderedMessage"] = ordered.Message,
            ["emptyAvailability"] = empty.Availability.ToString(),
            ["emptyMessage"] = empty.Message,
            ["emptyLastBootText"] = empty.LastBootText,
            ["emptyAverageText"] = empty.AverageText,
            ["emptyTrendText"] = empty.TrendText,
            ["unavailableAvailability"] = unavailable.Availability.ToString(),
            ["unavailableMessage"] = unavailable.Message,
            ["slowerTrendText"] = slower.TrendText,
            ["fasterTrendText"] = faster.TrendText,
            ["matchedTrendText"] = matched.TrendText,
            ["singleTrendText"] = single.TrendText
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boot-time-analysis",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "BootTimeTests.Analysis_orders_newest_first_drops_invalid_samples_and_caps_the_history"
        };
    }

    private static JsonObject TextVector()
    {
        var reader = new FakeReader();
        reader.Results.Enqueue(new BootTimeReadResult(
            [Sample("2026-11-20 08:00", 21_000), Sample("2026-11-29 08:00", 25_000)],
            null));
        var vm = new BootTimeViewModel(reader, new TestLogger());
        vm.RefreshAsync().GetAwaiter().GetResult();
        var expectedRows = SamplesJson(new BootTimeReport(BootTimeAvailability.Measured,
            [Sample("2026-11-29 08:00", 25_000), Sample("2026-11-20 08:00", 21_000)], ""));

        var emptyReader = new FakeReader();
        emptyReader.Results.Enqueue(new BootTimeReadResult([], null));
        var emptyVm = new BootTimeViewModel(emptyReader, new TestLogger());
        emptyVm.RefreshAsync().GetAwaiter().GetResult();

        var failReader = new FakeReader { Failure = new InvalidOperationException("access denied") };
        var failVm = new BootTimeViewModel(failReader, new TestLogger());
        failVm.RefreshAsync().GetAwaiter().GetResult();

        var input = new JsonObject
        {
            ["samples"] = new JsonArray
            {
                new JsonObject { ["timestamp"] = "2026-11-20 08:00", ["bootMilliseconds"] = 21_000 },
                new JsonObject { ["timestamp"] = "2026-11-29 08:00", ["bootMilliseconds"] = 25_000 }
            },
            ["failureMessage"] = "access denied"
        };
        var expected = new JsonObject
        {
            ["availabilityMeasured"] = vm.AvailabilityText,
            ["statusMeasured"] = vm.StatusText,
            ["lastBootMeasured"] = vm.LastBootText,
            ["averageMeasured"] = vm.AverageText,
            ["trendMeasured"] = vm.TrendText,
            ["sourceText"] = vm.SourceText,
            ["hasSamplesMeasured"] = vm.HasSamples,
            ["samples"] = expectedRows,
            ["availabilityNoEvents"] = emptyVm.AvailabilityText,
            ["statusNoEvents"] = emptyVm.StatusText,
            ["lastBootNoEvents"] = emptyVm.LastBootText,
            ["averageNoEvents"] = emptyVm.AverageText,
            ["trendNoEvents"] = emptyVm.TrendText,
            ["availabilityUnavailable"] = failVm.AvailabilityText,
            ["statusUnavailable"] = failVm.StatusText,
            ["hasSamplesUnavailable"] = failVm.HasSamples
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boot-time-texts",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "BootTimeTests.Refresh_fills_the_samples_and_the_measured_state"
        };
    }

    private static JsonArray SamplesJson(BootTimeReport report)
    {
        var array = new JsonArray();
        foreach (BootPerformanceSample sample in report.Samples)
        {
            array.Add(new JsonObject
            {
                ["timestampText"] = sample.TimestampText,
                ["secondsText"] = sample.SecondsText
            });
        }
        return array;
    }

    private static BootPerformanceSample Sample(string timestamp, int milliseconds) =>
        new(DateTime.Parse(timestamp), milliseconds);

    private static BootTimeReport BuildTrend(params int[] milliseconds)
    {
        var samples = new List<BootPerformanceSample>();
        for (int index = 0; index < milliseconds.Length; index++)
        {
            samples.Add(new BootPerformanceSample(
                new DateTime(2026, 11, 29, 8, 0, 0).AddDays(-index), milliseconds[index]));
        }
        return BootTimeAnalyzer.Build(samples, 5, null);
    }

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string GoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden", "fpm-system");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }

    private static void ExportOrCompare(string fileName, string generated)
    {
        string directory = GoldenDirectory();
        string path = Path.Combine(directory, fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }
        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private sealed class FakeReader : IBootTimeReader
    {
        public Queue<BootTimeReadResult> Results { get; } = new();

        public Exception? Failure { get; set; }

        public BootTimeReadResult ReadRecent(int maximum)
        {
            if (Failure is not null)
            {
                throw Failure;
            }
            return Results.Count > 0
                ? Results.Dequeue()
                : new BootTimeReadResult([], null);
        }
    }
}
