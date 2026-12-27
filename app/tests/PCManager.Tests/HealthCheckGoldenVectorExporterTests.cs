// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-05: emits the Health check pure logic vectors from the C# oracle
/// (`HealthCheckStages`, `HealthCheckStageResult`, `HealthCheckReport`, `HealthCheckRunner`,
/// `HealthCheckRing`, `HealthVerdict`, `HealthResultCard`, `HealthCheckMarkdown`) and fails on a
/// mismatch.
/// </summary>
public sealed partial class HealthCheckGoldenVectorExporterTests
{
    private static JsonNode? Nullable(long? value) => value is null ? null : JsonValue.Create(value.Value);

    private static JsonNode? Nullable(int? value) => value is null ? null : JsonValue.Create(value.Value);

    [Fact]
    public void Health_check_vector_matches_committed_golden_file()
    {
        string[] outcomes = Enum.GetNames<HealthCheckOutcome>();
        HealthStage[] stages = Enum.GetValues<HealthStage>();

        var titles = new JsonObject();
        var shortTitles = new JsonObject();
        var orderOf = new JsonObject();
        foreach (HealthStage stage in stages)
        {
            titles[stage.ToString()] = HealthCheckStages.Title(stage);
            shortTitles[stage.ToString()] = HealthCheckRing.ShortTitle(stage);
            orderOf[stage.ToString()] = HealthCheckStages.OrderOf(stage);
        }

        var stageWords = new JsonObject();
        var resultOutcomeWords = new JsonObject();
        foreach (string name in outcomes)
        {
            HealthCheckOutcome outcome = Enum.Parse<HealthCheckOutcome>(name);
            var item = new HealthCheckStageItem(0, HealthStage.PcInformation, "Check text", pulseEnabled: true);
            item.Apply(new HealthCheckStageResult(
                HealthStage.PcInformation, "PC information", outcome, "Detail."));
            stageWords[name] = new JsonObject
            {
                ["statusWord"] = item.StatusWord,
                ["outcomeWord"] = item.OutcomeWord,
                ["isPending"] = item.IsPending,
                ["isRunning"] = item.IsRunning,
                ["isDone"] = item.IsDone,
                ["isUnavailable"] = item.IsUnavailable,
                ["isStopped"] = item.IsStopped,
                ["isAnswered"] = item.IsAnswered
            };
            resultOutcomeWords[name] = new HealthCheckStageResult(
                HealthStage.PcInformation, "PC information", outcome, "Detail.").OutcomeWord;
        }

        var reports = new JsonObject
        {
            ["completedAll"] = ReportNode(Report(7, 7, completed: true, cancelled: false)),
            ["completedUnavailable"] = ReportNode(Report(7, 7, completed: true, cancelled: false,
                new[] { (HealthStage.Defaults, HealthCheckOutcome.Unavailable) })),
            ["cancelledPartial"] = ReportNode(Report(2, 7, completed: false, cancelled: true)),
            ["stoppedPartial"] = ReportNode(Report(2, 7, completed: false, cancelled: false))
        };

        var runner = new JsonObject
        {
            ["isolatedFailure"] = RunnerNode(IsolatedFailureRun(), includeProgress: true),
            ["cancelledMidway"] = RunnerNode(CancelledRun(), includeProgress: false)
        };

        var chips = new JsonArray();
        for (int index = 0; index < stages.Length; index++)
        {
            chips.Add(new JsonObject
            {
                ["stage"] = stages[index].ToString(),
                ["shortTitle"] = HealthCheckRing.ShortTitle(stages[index]),
                ["left"] = HealthCheckRing.ChipLeft(index),
                ["top"] = HealthCheckRing.ChipTop(index)
            });
        }

        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = "health-check",
            ["input"] = new JsonObject
            {
                ["outcomes"] = new JsonArray(outcomes.Select(name => (JsonNode?)JsonValue.Create(name)).ToArray()),
                ["runnerScenarios"] = new JsonArray("isolatedFailure", "cancelledMidway")
            },
            ["expected"] = new JsonObject
            {
                ["ordered"] = new JsonArray(stages.Select(stage => (JsonNode?)JsonValue.Create(stage.ToString())).ToArray()),
                ["titles"] = titles,
                ["shortTitles"] = shortTitles,
                ["orderOf"] = orderOf,
                ["stageWords"] = stageWords,
                ["resultOutcomeWords"] = resultOutcomeWords,
                ["reports"] = reports,
                ["runner"] = runner,
                ["ring"] = new JsonObject
                {
                    ["canvasWidth"] = HealthCheckRing.CanvasWidth,
                    ["canvasHeight"] = HealthCheckRing.CanvasHeight,
                    ["centreX"] = HealthCheckRing.CentreX,
                    ["centreY"] = HealthCheckRing.CentreY,
                    ["chips"] = chips
                }
            },
            ["source"] = "HealthCheckModels, HealthCheckRunner and HealthCheckStageItem"
        };

        GoldenVectorExportIo.ExportOrCompare(
            "health-check.json",
            GoldenVectorExportIo.ArrayJson(vector));
    }

    private static JsonObject ReportNode(HealthCheckReport report) => new()
    {
        ["isIncomplete"] = report.IsIncomplete,
        ["answeredCount"] = report.AnsweredCount,
        ["summaryText"] = report.SummaryText,
        ["completed"] = report.Completed,
        ["cancelled"] = report.Cancelled
    };

    private static JsonObject RunnerNode(HealthCheckReport report, bool includeProgress)
    {
        var stages = new JsonArray();
        foreach (HealthCheckStageResult stage in report.Stages)
        {
            stages.Add(new JsonObject
            {
                ["stage"] = stage.Stage.ToString(),
                ["title"] = stage.Title,
                ["outcome"] = stage.Outcome.ToString(),
                ["detail"] = stage.Detail
            });
        }
        var node = new JsonObject
        {
            ["completed"] = report.Completed,
            ["cancelled"] = report.Cancelled,
            ["isIncomplete"] = report.IsIncomplete,
            ["answeredCount"] = report.AnsweredCount,
            ["summaryText"] = report.SummaryText,
            ["stages"] = stages
        };
        if (includeProgress)
        {
            node["progress"] = new JsonArray(_lastProgress
                .Select(entry => (JsonNode?)JsonValue.Create($"{entry.Stage}:{entry.Outcome}:{entry.Detail}"))
                .ToArray());
        }
        return node;
    }

    private static readonly List<HealthCheckStageResult> _lastProgress = new();

    private static HealthCheckReport IsolatedFailureRun()
    {
        var probes = new[]
        {
            DoneProbe(HealthStage.Startup),
            new HealthCheckProbe(HealthStage.PcInformation, _ =>
                Task.FromException<HealthCheckStageResult>(new InvalidOperationException("boom"))),
            DoneProbe(HealthStage.Space)
        };
        _lastProgress.Clear();
        var progress = new SynchronousProgress(result => _lastProgress.Add(result));
        return new HealthCheckRunner(probes).RunAsync(progress).GetAwaiter().GetResult();
    }

    private static HealthCheckReport CancelledRun()
    {
        using var source = new CancellationTokenSource();
        var probes = new[]
        {
            new HealthCheckProbe(HealthStage.PcInformation, token =>
            {
                source.Cancel();
                throw new OperationCanceledException(source.Token);
            }),
            DoneProbe(HealthStage.Network),
            DoneProbe(HealthStage.Space)
        };
        return new HealthCheckRunner(probes).RunAsync(null, source.Token).GetAwaiter().GetResult();
    }

    private static HealthCheckProbe DoneProbe(HealthStage stage) => new(
        stage,
        _ => Task.FromResult(new HealthCheckStageResult(
            stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Done, "Measured.")));

    private static HealthCheckReport Report(
        int answered,
        int total,
        bool completed,
        bool cancelled,
        (HealthStage Stage, HealthCheckOutcome Outcome)[]? unavailable = null)
    {
        HealthCheckStageResult[] stages = HealthCheckStages.Ordered.Take(total)
            .Select((stage, index) =>
            {
                if (cancelled && index == answered)
                {
                    return new HealthCheckStageResult(
                        stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Cancelled,
                        "Stopped — the check was cancelled.");
                }
                if (completed && index < answered)
                {
                    HealthCheckOutcome outcome = unavailable?.Any(item => item.Stage == stage) == true
                        ? HealthCheckOutcome.Unavailable
                        : HealthCheckOutcome.Done;
                    return new HealthCheckStageResult(
                        stage, HealthCheckStages.Title(stage), outcome, "Measured.");
                }
                if (cancelled)
                {
                    return new HealthCheckStageResult(
                        stage, HealthCheckStages.Title(stage), HealthCheckOutcome.NotRun,
                        "Not checked — the check was cancelled.");
                }
                return new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Pending, "Not checked yet.");
            })
            .ToArray();
        return new HealthCheckReport(stages, completed, cancelled);
    }

    private static HealthCheckReport Report(
        params (HealthStage Stage, HealthCheckOutcome Outcome, string Detail, long? Bytes, int? Items)[] overrides)
    {
        HealthCheckStageResult[] stages = HealthCheckStages.Ordered
            .Select(stage =>
            {
                var match = overrides.First(item => item.Stage == stage);
                return new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), match.Outcome, match.Detail,
                    Bytes: match.Bytes, Items: match.Items);
            })
            .ToArray();
        return new HealthCheckReport(stages, true, false);
    }

    private static HealthCheckReport CancelledReport()
    {
        HealthCheckStageResult[] stages = HealthCheckStages.Ordered
            .Select((stage, index) => index switch
            {
                0 => new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Done, "2 drive(s) · 50% free on C:\\"),
                1 => new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Cancelled, "Stopped — the check was cancelled."),
                _ => new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), HealthCheckOutcome.NotRun, "Not checked — the check was cancelled.")
            })
            .ToArray();
        return new HealthCheckReport(stages, false, true);
    }

    private static HealthCheckReport StoppedReport()
    {
        HealthCheckStageResult[] stages = HealthCheckStages.Ordered
            .Select((stage, index) => new HealthCheckStageResult(
                stage,
                HealthCheckStages.Title(stage),
                index switch
                {
                    0 => HealthCheckOutcome.Done,
                    1 => HealthCheckOutcome.Done,
                    2 => HealthCheckOutcome.Pending,
                    _ => HealthCheckOutcome.NotRun
                },
                index < 2 ? "Measured." : "Not checked yet."))
            .ToArray();
        return new HealthCheckReport(stages, false, false);
    }

    private sealed class SynchronousProgress(Action<HealthCheckStageResult> onReport)
        : IProgress<HealthCheckStageResult>
    {
        public void Report(HealthCheckStageResult value) => onReport(value);
    }
}
