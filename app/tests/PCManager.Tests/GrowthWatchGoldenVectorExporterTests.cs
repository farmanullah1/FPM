// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-04: emits the Growth Watch calculator vectors from the C# oracle
/// (`GrowthForecastCalculator`) and fails on a mismatch.
/// </summary>
public sealed class GrowthWatchGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private const long Gb = 1_073_741_824;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void Growth_watch_vector_matches_committed_golden_file()
    {
        (JsonObject Input, JsonObject Expected)[] cases =
        [
            Case("noPoints", 100, new VolumeLimits(10, 0)),
            Case("onePoint", 100, new VolumeLimits(10, 0), (0, 100 * Gb)),
            Case("twoPoints", 90, new VolumeLimits(10, 0), (0, 100 * Gb), (2, 90 * Gb)),
            Case("enoughWithinDay", 100, new VolumeLimits(10, 0),
                (0, 100 * Gb), (0.2, 100 * Gb), (0.4, 99 * Gb), (0.6, 99 * Gb)),
            Case("flatStable", 100, new VolumeLimits(10, 0),
                (0, 100 * Gb), (1, 100 * Gb), (2, 100 * Gb), (3, 100 * Gb)),
            Case("steadyDeclineForecast", 90, new VolumeLimits(10, 0),
                (0, 100 * Gb), (1, 99 * Gb), (2, 98 * Gb), (3, 97 * Gb), (4, 96 * Gb),
                (5, 95 * Gb), (6, 94 * Gb), (7, 93 * Gb), (8, 92 * Gb), (9, 91 * Gb)),
            Case("belowMinimum", 5, new VolumeLimits(10, 0),
                (0, 9 * Gb), (1, 8 * Gb), (2, 7 * Gb), (3, 6 * Gb), (4, 5 * Gb))
        ];
        ExportCases("growth-watch.json", "growth-watch", cases, null);
    }

    [Fact]
    public void Growth_watch_forecast_vector_matches_committed_golden_file()
    {
        (JsonObject Input, JsonObject Expected)[] cases =
        [
            Case("budgetExceeded", 40, new VolumeLimits(10, 50),
                (0, 60 * Gb), (1, 50 * Gb), (2, 40 * Gb)),
            Case("noMinimum", 85, new VolumeLimits(0, 0),
                (0, 90 * Gb), (1, 88 * Gb), (2, 86 * Gb), (3, 85 * Gb)),
            Case("unusualSpike", 97, new VolumeLimits(10, 0),
                (0, 100 * Gb),
                (1, 100 * Gb - 200_000_000),
                (2, 100 * Gb - 400_000_000),
                (3, 100 * Gb - 600_000_000),
                (4, 100 * Gb - 600_000_000 - 2 * Gb - 400_000_000)),
            Case("normalDay", 99, new VolumeLimits(10, 0),
                (0, 100 * Gb),
                (1, 100 * Gb - 200_000_000),
                (2, 100 * Gb - 400_000_000),
                (3, 100 * Gb - 600_000_000)),
            Case("mediumConfidenceForecast", 60, new VolumeLimits(10, 0),
                (0, 68 * Gb), (1, 65 * Gb), (2, 62 * Gb), (3, 60 * Gb)),
            Case("budgetAndBelowMinimum", 8, new VolumeLimits(10, 50),
                (0, 12 * Gb), (1, 10 * Gb), (2, 8 * Gb)),
            Case("zeroTotalVolume", 0, new VolumeLimits(10, 0),
                (0, 0), (1, 0), (2, 0))
        ];

        (string Name, int Samples, double Span, double R2)[] confidenceCases =
        [
            ("lowFewSamples", 3, 1.0, 0.99),
            ("medium", 4, 2.0, 0.6),
            ("high", 7, 3.0, 0.85),
            ("lowWeakFit", 7, 3.0, 0.4),
            ("mediumBoundary", 4, 2.0, 0.5),
            ("highShortSpan", 7, 2.9, 0.95),
            ("mediumShortSpan", 4, 1.9, 0.95)
        ];
        var confidenceInput = new JsonArray();
        var confidenceExpected = new JsonObject();
        foreach (var item in confidenceCases)
        {
            confidenceInput.Add(new JsonObject
            {
                ["name"] = item.Name,
                ["samples"] = item.Samples,
                ["spanDays"] = item.Span,
                ["r2"] = item.R2
            });
            confidenceExpected[item.Name] =
                GrowthForecastCalculator.ConfidenceFor(item.Samples, item.Span, item.R2).ToString();
        }
        ExportCases("growth-watch-forecasts.json", "growth-watch-forecasts", cases,
            (confidenceInput, confidenceExpected));
    }

    [Fact]
    public void Growth_watch_texts_vector_matches_committed_golden_file()
    {
        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "growth-watch-texts",
            ["input"] = new JsonObject(),
            ["expected"] = new JsonObject
            {
                ["minimumSamples"] = GrowthForecastCalculator.MinimumSamples,
                ["minimumSpanDays"] = GrowthForecastCalculator.MinimumSpanDays,
                ["unusualGrowthFloorBytes"] = GrowthForecastCalculator.UnusualGrowthFloorBytes,
                ["baselineFloorBytes"] = GrowthForecastCalculator.BaselineFloorBytes,
                ["format10"] = (10.0).ToString("0.#", CultureInfo.InvariantCulture),
                ["format105"] = (10.5).ToString("0.#", CultureInfo.InvariantCulture),
                ["format095"] = (0.95).ToString("0.#", CultureInfo.InvariantCulture),
                ["format01"] = ByteFormatter.Format(0),
                ["format1024"] = ByteFormatter.Format(1024),
                ["format1500"] = ByteFormatter.Format(1536 * 1024)
            },
            ["source"] = "GrowthForecastCalculator"
        };
        ExportOrCompare("growth-watch-texts.json", ArrayJson(vector));
    }

    private static (JsonObject Input, JsonObject Expected) Case(
        string name,
        long currentFreeGb,
        VolumeLimits limits,
        params (double Day, long Free)[] samples)
    {
        DateTime start = samples.Length == 0
            ? Now
            : Now.AddDays(-samples.Max(sample => sample.Day) - 1);
        var points = samples
            .Select(sample => new VolumePoint(start.AddDays(sample.Day), sample.Free))
            .ToList();
        var current = new VolumeSnapshot("C:\\", 120 * Gb, currentFreeGb * Gb);
        VolumeGrowthRow row = GrowthForecastCalculator.Analyze(current, points, limits, Now);

        var pointNodes = new JsonArray();
        foreach (VolumePoint point in points)
        {
            pointNodes.Add(new JsonObject
            {
                ["capturedUtc"] = Iso(point.CapturedUtc),
                ["freeBytes"] = point.FreeBytes
            });
        }

        var input = new JsonObject
        {
            ["name"] = name,
            ["current"] = new JsonObject
            {
                ["name"] = current.Name,
                ["totalBytes"] = current.TotalBytes,
                ["freeBytes"] = current.FreeBytes
            },
            ["points"] = pointNodes,
            ["limits"] = new JsonObject
            {
                ["minimumFreeGb"] = limits.MinimumFreeGb,
                ["budgetUsedGb"] = limits.BudgetUsedGb
            },
            ["nowUtc"] = Iso(Now)
        };
        var expected = new JsonObject
        {
            ["availability"] = row.Availability.ToString(),
            ["confidence"] = row.Confidence.ToString(),
            ["sampleCount"] = row.SampleCount,
            ["lowSpaceDate"] = row.LowSpaceDate?.ToLocalTime().ToString("yyyy-MM-dd", CultureInfo.InvariantCulture),
            ["message"] = row.Message,
            ["changeText"] = row.ChangeText,
            ["confidenceText"] = row.ConfidenceText,
            ["freeText"] = row.FreeText,
            ["usedText"] = row.UsedText,
            ["alerts"] = new JsonArray(row.Alerts.Select(alert => (JsonNode?)JsonValue.Create(alert)).ToArray()),
            ["hasAlerts"] = row.HasAlerts
        };
        return (input, expected);
    }

    private static void ExportCases(
        string fileName,
        string behaviour,
        (JsonObject Input, JsonObject Expected)[] cases,
        (JsonArray Input, JsonObject Expected)? confidence)
    {
        var inputCases = new JsonArray();
        var expectedCases = new JsonObject();
        foreach ((JsonObject caseInput, JsonObject caseExpected) in cases)
        {
            inputCases.Add(caseInput);
            expectedCases[caseInput["name"]!.GetValue<string>()] = caseExpected;
        }

        var input = new JsonObject { ["cases"] = inputCases };
        var expected = new JsonObject { ["cases"] = expectedCases };
        if (confidence is { } extra)
        {
            input["confidenceCases"] = extra.Input;
            expected["confidence"] = extra.Expected;
        }

        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = behaviour,
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "GrowthForecastCalculator"
        };
        ExportOrCompare(fileName, ArrayJson(vector));
    }

    private static string Iso(DateTime value) =>
        value.ToUniversalTime().ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture);

    private static string ArrayJson(JsonObject vector)
    {
        var vectors = new JsonArray { vector };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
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
}
