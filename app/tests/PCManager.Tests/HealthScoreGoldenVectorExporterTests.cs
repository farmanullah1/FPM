// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-05: emits the Health score pure logic vectors from the C# oracle
/// (`HealthScoreCalculator`, `HealthScoreReport`, `HealthFactor.DeductionText`) and fails on a
/// mismatch.
/// </summary>
public sealed class HealthScoreGoldenVectorExporterTests
{
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    private sealed record Case(string Name, HealthScoreInputs Inputs);

    private static Dictionary<string, Case> AllCases() => new[]
    {
        new Case("healthy", new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = 500,
            DriveTotalBytes = 1_000,
            DriveName = "C:",
            MemoryUsedPercent = 40,
            QuarantineBytes = 0,
            QuarantineFileCount = 0,
            CleanupRunCount = 0,
            TemperatureCelsius = 55
        }),
        new Case("thresholds", new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = 150,
            DriveTotalBytes = 1_000,
            DriveName = "C:",
            MemoryUsedPercent = 70,
            QuarantineBytes = 0,
            QuarantineFileCount = 0,
            LastCleanupUtc = Now.AddDays(-30),
            CleanupRunCount = 1,
            LastBootDuration = TimeSpan.FromSeconds(60),
            TemperatureCelsius = 80
        }),
        new Case("deductions", new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = 50,
            DriveTotalBytes = 1_000,
            DriveName = "C:",
            MemoryUsedPercent = 85,
            QuarantineBytes = 536_870_912,
            QuarantineFileCount = 1,
            LastCleanupUtc = Now.AddDays(-60),
            CleanupRunCount = 1,
            LastBootDuration = TimeSpan.FromSeconds(90),
            TemperatureCelsius = 85
        }),
        new Case("rounding", new HealthScoreInputs
        {
            NowUtc = Now,
            DriveFreeBytes = 1,
            DriveTotalBytes = 3,
            DriveName = "C:",
            MemoryUsedPercent = 75.5,
            QuarantineBytes = 1_048,
            QuarantineFileCount = 2,
            LastCleanupUtc = Now.AddDays(-31),
            CleanupRunCount = 1,
            LastBootDuration = TimeSpan.FromSeconds(72.34),
            TemperatureCelsius = 79.94
        }),
        new Case("noSources", new HealthScoreInputs { NowUtc = Now }),
        new Case("unavailableReasons", new HealthScoreInputs
        {
            NowUtc = Now,
            DriveUnavailableReason = "No fixed drive reported a size.",
            MemoryUnavailableReason = "Memory could not be read: boom",
            QuarantineUnavailableReason = "The quarantine list could not be read: bad",
            CleanupUnavailableReason = "Cleanup history could not be read: x",
            BootUnavailableReason = "The event log is unavailable.",
            TemperatureUnavailableReason = "No temperature sensor exposed a reading."
        }),
        new Case("staleCleanup", new HealthScoreInputs
        {
            NowUtc = Now,
            LastCleanupUtc = Now.AddDays(-400),
            CleanupRunCount = 1
        }),
        new Case("barelyOverMemory", new HealthScoreInputs
        {
            NowUtc = Now,
            MemoryUsedPercent = 71
        })
    }.ToDictionary(item => item.Name, item => item);

    [Fact]
    public void Health_score_vector_matches_committed_golden_file()
    {
        Dictionary<string, Case> all = AllCases();
        Export("health-score.json", "health-score", ["healthy", "thresholds"], all, includeBands: true);
    }

    [Fact]
    public void Health_score_deductions_vector_matches_committed_golden_file()
    {
        Dictionary<string, Case> all = AllCases();
        Export("health-score-deductions.json", "health-score-deductions",
            ["deductions", "rounding"], all, includeBands: false);
    }

    [Fact]
    public void Health_score_unavailable_vector_matches_committed_golden_file()
    {
        Dictionary<string, Case> all = AllCases();
        Export("health-score-unavailable.json", "health-score-unavailable",
            ["noSources", "unavailableReasons"], all, includeBands: false);
    }

    [Fact]
    public void Health_score_edges_vector_matches_committed_golden_file()
    {
        Dictionary<string, Case> all = AllCases();
        Export("health-score-edges.json", "health-score-edges",
            ["staleCleanup", "barelyOverMemory"], all, includeBands: false);
    }

    private static void Export(
        string fileName,
        string name,
        string[] names,
        Dictionary<string, Case> all,
        bool includeBands)
    {
        var inputCases = new JsonArray();
        var expectedCases = new JsonObject();
        foreach (string caseName in names)
        {
            Case item = all[caseName];
            inputCases.Add(InputNode(item.Inputs));
            expectedCases[item.Name] = ReportNode(HealthScoreCalculator.Calculate(item.Inputs));
        }

        var input = new JsonObject { ["cases"] = inputCases };
        var expected = new JsonObject { ["cases"] = expectedCases };
        if (includeBands)
        {
            int[] bandScores = [100, 85, 84, 70, 69, 50, 49, 0];
            var bands = new JsonObject();
            foreach (int score in bandScores)
            {
                bands[score.ToString(CultureInfo.InvariantCulture)] = HealthScoreCalculator.BandWord(score);
            }
            input["bandScores"] = new JsonArray(
                bandScores.Select(score => (JsonNode?)JsonValue.Create(score)).ToArray());
            expected["bands"] = bands;
        }

        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = name,
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "HealthScoreModels"
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector));
    }

    private static JsonNode? Number(double? value) => value is null ? null : JsonValue.Create(value.Value);

    private static JsonNode? Number(long? value) => value is null ? null : JsonValue.Create(value.Value);

    private static JsonNode? Number(int? value) => value is null ? null : JsonValue.Create(value.Value);

    private static JsonObject InputNode(HealthScoreInputs inputs) => new()
    {
        ["nowUtc"] = inputs.NowUtc.ToString("yyyy-MM-ddTHH:mm:ssZ", CultureInfo.InvariantCulture),
        ["driveFreeBytes"] = Number(inputs.DriveFreeBytes),
        ["driveTotalBytes"] = Number(inputs.DriveTotalBytes),
        ["driveName"] = inputs.DriveName,
        ["driveUnavailableReason"] = inputs.DriveUnavailableReason,
        ["memoryUsedPercent"] = Number(inputs.MemoryUsedPercent),
        ["memoryUnavailableReason"] = inputs.MemoryUnavailableReason,
        ["quarantineBytes"] = Number(inputs.QuarantineBytes),
        ["quarantineFileCount"] = inputs.QuarantineFileCount,
        ["quarantineUnavailableReason"] = inputs.QuarantineUnavailableReason,
        ["lastCleanupUtc"] = inputs.LastCleanupUtc?.ToString("yyyy-MM-ddTHH:mm:ssZ", CultureInfo.InvariantCulture),
        ["cleanupRunCount"] = inputs.CleanupRunCount,
        ["cleanupUnavailableReason"] = inputs.CleanupUnavailableReason,
        ["lastBootSeconds"] = Number(inputs.LastBootDuration?.TotalSeconds),
        ["bootUnavailableReason"] = inputs.BootUnavailableReason,
        ["temperatureCelsius"] = Number(inputs.TemperatureCelsius),
        ["temperatureUnavailableReason"] = inputs.TemperatureUnavailableReason
    };

    private static JsonObject ReportNode(HealthScoreReport report)
    {
        var factors = new JsonArray();
        foreach (HealthFactor factor in report.Factors)
        {
            factors.Add(new JsonObject
            {
                ["key"] = factor.Key,
                ["label"] = factor.Label,
                ["maximumDeduction"] = factor.MaximumDeduction,
                ["isAvailable"] = factor.IsAvailable,
                ["deduction"] = factor.Deduction,
                ["deductionText"] = factor.DeductionText,
                ["explanation"] = factor.Explanation,
                ["unavailableReason"] = factor.UnavailableReason
            });
        }

        return new JsonObject
        {
            ["isScored"] = report.IsScored,
            ["score"] = report.Score,
            ["bandWord"] = report.BandWord,
            ["scoreText"] = report.ScoreText,
            ["summaryText"] = report.SummaryText,
            ["message"] = report.Message,
            ["deductionTotal"] = report.DeductionTotal,
            ["hasDeductions"] = report.HasDeductions,
            ["availableCount"] = report.AvailableCount,
            ["factors"] = factors
        };
    }
}
