// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text.Json.Nodes;
using PCManager.Core.Health;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Result-card, verdict and Markdown vectors for card V10-R3-05.</summary>
public sealed partial class HealthCheckGoldenVectorExporterTests
{
    private static (string Name, HealthCheckReport Report)[] ResultReports() =>
    [
        ("complete", Report(
            (HealthStage.PcInformation, HealthCheckOutcome.Done, "2 drive(s) · 50% free on C:\\ · 8 GB RAM, 40% in use", null, null),
            (HealthStage.Network, HealthCheckOutcome.Done, "Internet connection is active and responsive. · Ethernet · internet reachable", null, null),
            (HealthStage.Space, HealthCheckOutcome.Done, "1 MB across 12 candidate(s) (safe 1 MB · caution 0 B)", 1_048_576L, 12),
            (HealthStage.Apps, HealthCheckOutcome.Done, "42 app(s) installed · largest SecretApp (30 MB)", 31_457_280L, 42),
            (HealthStage.UsageTraces, HealthCheckOutcome.Done, "5 recent item(s) · 2 jump-list entr(ies) · 1 Run dialog entr(ies)", null, 8),
            (HealthStage.Defaults, HealthCheckOutcome.Done, "No drift | all good\nsecond line", null, null),
            (HealthStage.Startup, HealthCheckOutcome.Done, "5 of 20 startup entr(ies) enabled; measured impact arrives with the Startup page.", null, 5))),
        ("degraded", Report(
            (HealthStage.PcInformation, HealthCheckOutcome.Done, "1 drive(s) · 8% free on C:\\", null, null),
            (HealthStage.Network, HealthCheckOutcome.Done, "Local network is connected, but internet endpoints failed to respond. · Ethernet · no internet", null, null),
            (HealthStage.Space, HealthCheckOutcome.Done, "0 B across 0 candidate(s) (safe 0 B · caution 0 B)", 0L, 0),
            (HealthStage.Apps, HealthCheckOutcome.Done, "0 app(s) installed; no size was reported by the registry.", null, 0),
            (HealthStage.UsageTraces, HealthCheckOutcome.Done, "0 recent item(s) · 0 jump-list entr(ies) · 0 Run dialog entr(ies)", null, 0),
            (HealthStage.Defaults, HealthCheckOutcome.Unavailable, "The default-settings drift check is not in this build yet.", null, null),
            (HealthStage.Startup, HealthCheckOutcome.Done, "0 of 0 startup entr(ies) enabled; measured impact arrives with the Startup page.", null, 0))),
        ("cancelled", CancelledReport()),
        ("stopped", StoppedReport())
    ];

    private static HealthScoreReport? Score(int? score) => score is int value
        ? new HealthScoreReport(true, value, HealthScoreCalculator.BandWord(value),
            Array.Empty<HealthFactor>(), $"{value}/100.")
        : null;

    private static JsonObject Vector(string name, JsonObject input, JsonObject expected, string source) => new()
    {
        ["schema"] = 1,
        ["name"] = name,
        ["input"] = input,
        ["expected"] = expected,
        ["source"] = source
    };

    [Fact]
    public void Health_verdict_vector_matches_committed_golden_file()
    {
        (string Name, HealthCheckReport Report)[] reports = ResultReports();
        var reportInput = new JsonArray(ReportInput("complete", reports[0].Report), ReportInput("cancelled", reports[2].Report));
        (string Name, int ReportIndex, int? Score, int ProblemCards)[] cases =
        [
            ("incompleteWins", 2, 95, 0),
            ("good90", 0, 90, 0),
            ("good85", 0, 85, 0),
            ("attention84", 0, 84, 0),
            ("attention70", 0, 70, 0),
            ("needs50", 0, 50, 0),
            ("poor30", 0, 30, 0),
            ("noScoreProblems", 0, null, 2),
            ("noScoreClean", 0, null, 0)
        ];
        var verdictInput = new JsonArray();
        var verdictExpected = new JsonObject();
        foreach (var item in cases)
        {
            verdictInput.Add(new JsonObject
            {
                ["name"] = item.Name,
                ["report"] = item.ReportIndex == 0 ? "complete" : "cancelled",
                ["score"] = item.Score,
                ["problemCards"] = item.ProblemCards
            });
            HealthVerdict verdict = HealthVerdict.For(
                reports[item.ReportIndex].Report, Score(item.Score), item.ProblemCards);
            verdictExpected[item.Name] = new JsonObject
            {
                ["level"] = verdict.Level.ToString(),
                ["title"] = verdict.Title,
                ["subtitle"] = verdict.Subtitle,
                ["badgeWord"] = verdict.BadgeWord,
                ["showsAttentionBadge"] = verdict.ShowsAttentionBadge
            };
        }

        JsonObject vector = Vector(
            "health-verdicts",
            new JsonObject { ["reports"] = reportInput, ["verdicts"] = verdictInput },
            new JsonObject { ["verdicts"] = verdictExpected },
            "HealthVerdict");
        GoldenVectorExportIo.ExportOrCompare(
            "health-verdicts.json", GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Health_markdown_vector_matches_committed_golden_file()
    {
        (string Name, HealthCheckReport Report)[] reports = ResultReports();
        var reportInput = new JsonArray();
        foreach (int index in new[] { 0, 1, 2 })
        {
            reportInput.Add(ReportInput(reports[index].Name, reports[index].Report));
        }
        (string Name, int ReportIndex, int? Score, string CheckedAt)[] cases =
        [
            ("complete90", 0, 90, "2026-12-02T09:30:00"),
            ("degradedNoScore", 1, null, "2026-12-02T09:30:00"),
            ("cancelled70", 2, 70, "2026-12-03T14:05:00")
        ];
        var markdownInput = new JsonArray();
        var markdownExpected = new JsonObject();
        foreach (var item in cases)
        {
            HealthCheckReport report = reports[item.ReportIndex].Report;
            HealthVerdict verdict = HealthVerdict.For(
                report, Score(item.Score), HealthResultCard.Build(report).Count(card => card.IsProblem));
            markdownInput.Add(new JsonObject
            {
                ["name"] = item.Name,
                ["report"] = reports[item.ReportIndex].Name,
                ["score"] = item.Score,
                ["checkedAt"] = item.CheckedAt
            });
            markdownExpected[item.Name] = HealthCheckMarkdown.Build(
                report, Score(item.Score), verdict, DateTime.Parse(item.CheckedAt, CultureInfo.InvariantCulture));
        }

        JsonObject vector = Vector(
            "health-markdown",
            new JsonObject { ["reports"] = reportInput, ["markdowns"] = markdownInput },
            new JsonObject { ["markdowns"] = markdownExpected },
            "HealthCheckMarkdown");
        GoldenVectorExportIo.ExportOrCompare(
            "health-markdown.json", GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Health_cards_vector_matches_committed_golden_file()
    {
        (string Name, HealthCheckReport Report)[] reports = ResultReports();
        JsonObject vector = CardsVector("health-cards", [reports[0], reports[1]]);
        GoldenVectorExportIo.ExportOrCompare(
            "health-cards.json", GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Health_cards_stopped_vector_matches_committed_golden_file()
    {
        (string Name, HealthCheckReport Report)[] reports = ResultReports();
        JsonObject vector = CardsVector("health-cards-stopped", [reports[2], reports[3]]);
        GoldenVectorExportIo.ExportOrCompare(
            "health-cards-stopped.json", GoldenVectorExportIo.ArrayJson(vector));
    }

    private static JsonObject CardsVector(
        string name, (string Name, HealthCheckReport Report)[] reports)
    {
        var reportInput = new JsonArray();
        var cardsExpected = new JsonObject();
        foreach ((string reportName, HealthCheckReport report) in reports)
        {
            reportInput.Add(ReportInput(reportName, report));
            var cards = new JsonArray();
            foreach (HealthResultCard card in HealthResultCard.Build(report))
            {
                cards.Add(new JsonObject
                {
                    ["stage"] = card.Stage.ToString(),
                    ["title"] = card.Title,
                    ["subtitle"] = card.Subtitle,
                    ["iconKey"] = card.IconKey,
                    ["isProblem"] = card.IsProblem,
                    ["isUnavailable"] = card.IsUnavailable,
                    ["isHealthy"] = card.IsHealthy,
                    ["bytes"] = card.Bytes
                });
            }
            cardsExpected[reportName] = cards;
        }
        return Vector(
            name,
            new JsonObject { ["reports"] = reportInput },
            new JsonObject { ["cards"] = cardsExpected },
            "HealthResultCard");
    }

    private static JsonObject ReportInput(string name, HealthCheckReport report)
    {
        var stages = new JsonArray();
        foreach (HealthCheckStageResult stage in report.Stages)
        {
            stages.Add(new JsonObject
            {
                ["stage"] = stage.Stage.ToString(),
                ["outcome"] = stage.Outcome.ToString(),
                ["detail"] = stage.Detail,
                ["bytes"] = Nullable(stage.Bytes),
                ["items"] = Nullable(stage.Items)
            });
        }
        return new JsonObject
        {
            ["name"] = name,
            ["completed"] = report.Completed,
            ["cancelled"] = report.Cancelled,
            ["stages"] = stages
        };
    }
}
