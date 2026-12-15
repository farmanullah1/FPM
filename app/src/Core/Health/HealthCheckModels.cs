// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Health;

/// <summary>The seven checks §7.1 runs, in the order the window shows them.</summary>
public enum HealthStage
{
    PcInformation,
    Network,
    Space,
    Apps,
    UsageTraces,
    Defaults,
    Startup,
}

/// <summary>How one stage ended. Unavailable is an answer, not a failure: it carries the reason.</summary>
public enum HealthCheckOutcome
{
    Pending,
    Running,
    Done,
    Unavailable,
    Cancelled,
    NotRun,
}

/// <summary>One stage's measured answer; no stage ever returns a plan or a deletion.</summary>
public sealed record HealthCheckStageResult(
    HealthStage Stage,
    string Title,
    HealthCheckOutcome Outcome,
    string Detail,
    long? Bytes = null,
    int? Items = null)
{
    public bool IsAnswered => Outcome is HealthCheckOutcome.Done or HealthCheckOutcome.Unavailable;

    public string OutcomeWord => Outcome switch
    {
        HealthCheckOutcome.Done => "✓",
        HealthCheckOutcome.Unavailable => "!",
        HealthCheckOutcome.Cancelled => "–",
        HealthCheckOutcome.NotRun => "–",
        HealthCheckOutcome.Running => "…",
        _ => string.Empty,
    };
}

/// <summary>
/// The finished (or cancelled) check. Cancelling leaves a partial result that is labelled
/// Incomplete rather than pretending every stage ran (§7.1 states).
/// </summary>
public sealed record HealthCheckReport(
    IReadOnlyList<HealthCheckStageResult> Stages,
    bool Completed,
    bool Cancelled)
{
    public bool IsIncomplete => Cancelled || !Completed;

    public int AnsweredCount => Stages.Count(stage => stage.IsAnswered);

    public string SummaryText => Cancelled
        ? $"Check cancelled after {AnsweredCount} of {Stages.Count} stages — incomplete."
        : Completed
            ? $"Checked {AnsweredCount} of {Stages.Count} stages."
            : $"Check stopped after {AnsweredCount} of {Stages.Count} stages — incomplete.";
}

/// <summary>One injected stage: a title and the read-only work it performs.</summary>
public sealed record HealthCheckProbe(
    HealthStage Stage,
    Func<CancellationToken, Task<HealthCheckStageResult>> Run);

/// <summary>Canonical stage order and the titles both the runner and the window use.</summary>
public static class HealthCheckStages
{
    public static IReadOnlyList<HealthStage> Ordered { get; } = new[]
    {
        HealthStage.PcInformation,
        HealthStage.Network,
        HealthStage.Space,
        HealthStage.Apps,
        HealthStage.UsageTraces,
        HealthStage.Defaults,
        HealthStage.Startup,
    };

    public static string Title(HealthStage stage) => stage switch
    {
        HealthStage.PcInformation => "PC information",
        HealthStage.Network => "Network check",
        HealthStage.Space => "Space cleanup",
        HealthStage.Apps => "App review",
        HealthStage.UsageTraces => "Usage traces",
        HealthStage.Defaults => "Default settings",
        HealthStage.Startup => "Startup",
        _ => stage.ToString(),
    };

    public static int OrderOf(HealthStage stage)
    {
        int index = -1;
        for (int i = 0; i < Ordered.Count; i++)
        {
            if (Ordered[i] == stage)
            {
                index = i;
                break;
            }
        }

        return index < 0 ? int.MaxValue : index;
    }
}
