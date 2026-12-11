// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.Core.Health;

/// <summary>§7.1 result state: how strongly the finished check asks for attention.</summary>
public enum HealthVerdictLevel
{
    Good,
    Attention,
    NeedsAttention,
    Incomplete,
}

/// <summary>
/// The FPM-worded verdict above the result cards. The level follows the Health Score bands; an
/// incomplete run always wins, so a cancelled check is never presented as a clean result.
/// </summary>
public sealed record HealthVerdict(
    HealthVerdictLevel Level,
    string Title,
    string Subtitle,
    string BadgeWord)
{
    public bool ShowsAttentionBadge => Level is HealthVerdictLevel.Attention or HealthVerdictLevel.NeedsAttention;

    public static HealthVerdict For(HealthCheckReport report, HealthScoreReport? score, int problemCards)
    {
        if (report.IsIncomplete)
        {
            return new HealthVerdict(
                HealthVerdictLevel.Incomplete,
                "Check incomplete",
                report.SummaryText,
                "Incomplete");
        }

        if (score is { IsScored: true })
        {
            return score.Score switch
            {
                >= 85 => new HealthVerdict(
                    HealthVerdictLevel.Good,
                    "Your PC is in good shape",
                    "The score found no major issue; the cards show what can be tidied.",
                    "Good shape"),
                >= 70 => new HealthVerdict(
                    HealthVerdictLevel.Attention,
                    "A few things need attention",
                    "The checks found a few items worth reviewing.",
                    "Fair"),
                >= 50 => new HealthVerdict(
                    HealthVerdictLevel.NeedsAttention,
                    "Needs attention",
                    "Several checks found something worth fixing.",
                    "Needs attention"),
                _ => new HealthVerdict(
                    HealthVerdictLevel.NeedsAttention,
                    "Needs attention",
                    "The score shows several deductions worth reviewing.",
                    "Poor"),
            };
        }

        // No score could be read: the measured cards still carry the verdict.
        return problemCards > 0
            ? new HealthVerdict(
                HealthVerdictLevel.Attention,
                "A few things need attention",
                "The checks found items worth reviewing.",
                "Fair")
            : new HealthVerdict(
                HealthVerdictLevel.Good,
                "Your PC is in good shape",
                "Every check answered; no score reading was available.",
                "Good shape");
    }
}

/// <summary>
/// One §7.1 result card: only what a stage actually measured. A stage that cannot measure says
/// Unavailable with its reason instead of showing a zero.
/// </summary>
public sealed record HealthResultCard(
    HealthStage Stage,
    string Title,
    string Subtitle,
    string IconKey,
    bool IsProblem,
    bool IsUnavailable,
    bool IsHealthy)
{
    /// <summary>Measured bytes behind the card, when the stage reports them (the Space card does).</summary>
    public long Bytes { get; init; }

    public static IReadOnlyList<HealthResultCard> Build(HealthCheckReport report) =>
        report.Stages
            .OrderBy(stage => HealthCheckStages.OrderOf(stage.Stage))
            .Select(Build)
            .ToArray();

    private static HealthResultCard Build(HealthCheckStageResult result)
    {
        string title = HealthCheckStages.Title(result.Stage);

        if (result.Outcome == HealthCheckOutcome.Unavailable)
        {
            return new HealthResultCard(
                result.Stage, title, result.Detail, Icon(result.Stage),
                IsProblem: false, IsUnavailable: true, IsHealthy: false);
        }

        if (result.Outcome is not (HealthCheckOutcome.Done or HealthCheckOutcome.Unavailable))
        {
            return new HealthResultCard(
                result.Stage, title, "Not checked — the run ended before this stage.",
                Icon(result.Stage), IsProblem: false, IsUnavailable: true, IsHealthy: false);
        }

        return result.Stage switch
        {
            HealthStage.Space => new HealthResultCard(
                result.Stage,
                $"{ByteFormatter.Format(result.Bytes ?? 0)} can be freed",
                $"{result.Items ?? 0} cleanup candidate(s) measured (safe and caution).",
                "DeepCleanup",
                IsProblem: (result.Bytes ?? 0) > 0,
                IsUnavailable: false,
                IsHealthy: false)
            {
                Bytes = result.Bytes ?? 0,
            },

            HealthStage.UsageTraces => new HealthResultCard(
                result.Stage,
                $"{result.Items ?? 0} usage trace(s) found",
                "Recent items, jump lists and Run dialog history; review before changing.",
                "History",
                IsProblem: (result.Items ?? 0) > 0,
                IsUnavailable: false,
                IsHealthy: false),

            HealthStage.Startup => new HealthResultCard(
                result.Stage,
                $"{result.Items ?? 0} startup entr(ies) enabled",
                result.Detail,
                "Startup",
                IsProblem: (result.Items ?? 0) > 0,
                IsUnavailable: false,
                IsHealthy: false),

            HealthStage.Apps => new HealthResultCard(
                result.Stage,
                $"{result.Items ?? 0} app(s) installed",
                "Installed sizes were read; stale-app suggestions arrive with the Apps page (V8-11).",
                "ProcessList",
                IsProblem: false,
                IsUnavailable: false,
                IsHealthy: true),

            HealthStage.Network => BuildNetwork(result),

            HealthStage.PcInformation => new HealthResultCard(
                result.Stage,
                "PC information read",
                result.Detail,
                "Cpu",
                IsProblem: false,
                IsUnavailable: false,
                IsHealthy: true),

            _ => new HealthResultCard(
                result.Stage,
                title,
                result.Detail,
                Icon(result.Stage),
                IsProblem: false,
                IsUnavailable: false,
                IsHealthy: true),
        };
    }

    private static HealthResultCard BuildNetwork(HealthCheckStageResult result)
    {
        // The stage reports the adapter, gateway, DNS and reachability in one sentence; only an
        // explicit "no internet" is a problem, so a healthy connection is never painted as one.
        bool normal = !result.Detail.Contains("no internet", StringComparison.OrdinalIgnoreCase)
            && !result.Detail.StartsWith("Degraded", StringComparison.OrdinalIgnoreCase);
        return new HealthResultCard(
            result.Stage,
            normal ? "Network is healthy" : "Network needs a look",
            result.Detail,
            "Network",
            IsProblem: !normal,
            IsUnavailable: false,
            IsHealthy: normal);
    }

    private static string Icon(HealthStage stage) => stage switch
    {
        HealthStage.PcInformation => "Cpu",
        HealthStage.Network => "Network",
        HealthStage.Space => "DeepCleanup",
        HealthStage.Apps => "ProcessList",
        HealthStage.UsageTraces => "History",
        HealthStage.Defaults => "Settings",
        HealthStage.Startup => "Startup",
        _ => "Info",
    };
}

/// <summary>
/// §7.1 exported report. It carries the measured stages and the score, never installed app names:
/// the Apps detail is replaced by a neutral sentence so the file can be shared.
/// </summary>
public static class HealthCheckMarkdown
{
    public static string Build(
        HealthCheckReport report,
        HealthScoreReport? score,
        HealthVerdict verdict,
        DateTime localCheckedAt)
    {
        var lines = new List<string>
        {
            "# FPM health check",
            string.Empty,
            $"- Verdict: {verdict.Title} ({verdict.BadgeWord})",
            $"- Checked: {localCheckedAt:yyyy-MM-dd HH:mm}",
            score is { IsScored: true }
                ? $"- Health score: {score.Score}/100 ({score.BandWord})"
                : "- Health score: unavailable",
            string.Empty,
            "## The seven checks",
            string.Empty,
            "| Check | Result | Detail |",
            "| --- | --- | --- |",
        };

        foreach (HealthCheckStageResult stage in report.Stages)
        {
            string detail = stage.Stage == HealthStage.Apps
                ? "Installed app count and sizes were read locally; names are not exported."
                : Escape(stage.Detail);

            lines.Add($"| {Escape(stage.Title)} | {stage.Outcome} | {detail} |");
        }

        lines.Add(string.Empty);
        lines.Add("## How FPM checks your PC");
        lines.Add(string.Empty);
        lines.Add(
            "Every check is read-only. FPM reads the same system sources the pages use, reports each " +
            "stage separately, and marks a stage Unavailable with its reason when the source cannot be " +
            "read. Cancelling leaves the report explicitly incomplete.");

        return string.Join(Environment.NewLine, lines) + Environment.NewLine;
    }

    private static string Escape(string value) =>
        value.Replace("|", "\\|", StringComparison.Ordinal)
            .Replace("\r", " ", StringComparison.Ordinal)
            .Replace("\n", " ", StringComparison.Ordinal);
}
