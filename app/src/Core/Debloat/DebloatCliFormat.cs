// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;

namespace PCManager.Core.Debloat;

/// <summary>Captured CLI output for one step; the console runner prints these lines verbatim.</summary>
public sealed record DebloatCliResult(
    IReadOnlyList<string> Stdout,
    IReadOnlyList<string> Stderr,
    int ExitCode,
    string? Prompt = null);

/// <summary>Pure CLI formatting shared with the Rust port (card V10-R4-06).</summary>
public static class DebloatCliFormat
{
    public static string Banner(string productName) => $"{productName} debloat engine";

    public static IReadOnlyList<string> Usage() => new[]
    {
        "Usage:",
        "  FPM.exe --debloat --preset <recommended|privacy|performance|minimal|custom> [options]",
        "  FPM.exe --debloat --tweaks <id,id> [options]",
        "Options: --user <name|SID|default>  --dry-run  --silent --accept-risk",
        "--apps is reserved for the Apps flow; app removal is refused in this build.",
    };

    public static DebloatCliResult FeatureOff(string productName) => new(
        new[] { Banner(productName) },
        new[] { "Refused: " + DebloatFeatureGate.DisabledMessage },
        DebloatFeatureGate.DisabledExitCode);

    public static DebloatCliResult ParseRefusal(string productName, string error)
    {
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(Usage());
        return new DebloatCliResult(stdout, new[] { "Refused: " + error }, 2);
    }

    public static DebloatCliResult AppsRefusal(string productName) => new(
        new[] { Banner(productName) },
        new[]
        {
            "Refused: app removal is not enabled. Appx changes stay blocked until FPM can capture " +
            "and journal package state. Remove --apps to preview or apply tweaks only.",
        },
        2);

    public static DebloatCliResult TargetRefusal(string productName, string message) => new(
        new[] { Banner(productName) },
        new[] { "Refused: " + message },
        2);

    public static DebloatCliResult UnknownTweaks(string productName, IEnumerable<string> ids) => new(
        new[] { Banner(productName) },
        new[] { "Refused: unknown tweak id(s): " + string.Join(", ", ids) },
        2);

    public static DebloatCliResult CustomNeedsTweaks(string productName) => new(
        new[] { Banner(productName) },
        new[] { "Refused: --preset custom needs --tweaks with catalog ids." },
        2);

    public static IReadOnlyList<string> PlanLines(DebloatTarget target, DebloatPlan plan)
    {
        int ready = plan.Items.Count(item => item.IsRunnable);
        var lines = new List<string> { "Target: " + target.DisplayName };
        if (!string.IsNullOrWhiteSpace(target.Warning))
        {
            lines.Add("Warning: " + target.Warning);
        }

        lines.Add($"Plan: {plan.Items.Count} selected, {ready} ready, {plan.Items.Count - ready} skipped.");
        foreach (DebloatPlanItem item in plan.Items)
        {
            lines.Add(
                $"  {item.Tweak.Id,-55} {item.Tweak.Risk,-6} " +
                (item.IsRunnable ? "ready" : "skipped: " + item.Reason));
        }

        return lines;
    }

    public static DebloatCliResult DryRun(string productName, DebloatTarget target, DebloatPlan plan)
    {
        int ready = plan.Items.Count(item => item.IsRunnable);
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.Add("Dry run: no elevation, no registry write, no journal or backup file.");
        return new DebloatCliResult(stdout, Array.Empty<string>(), ready > 0 ? 0 : 4);
    }

    public static DebloatCliResult NothingToApply(string productName, DebloatTarget target, DebloatPlan plan)
    {
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.Add("Nothing to apply.");
        return new DebloatCliResult(stdout, Array.Empty<string>(), 4);
    }

    public static string Prompt(int ready, string displayName) =>
        $"Apply {ready} tweak(s) to {displayName}? [y/N] ";

    public static DebloatCliResult Declined(string productName, DebloatTarget target, DebloatPlan plan)
    {
        int ready = plan.Items.Count(item => item.IsRunnable);
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.Add("Cancelled; nothing was changed.");
        return new DebloatCliResult(stdout, Array.Empty<string>(), 2, Prompt(ready, target.DisplayName));
    }

    public static string AppliedLine(string title) => "  applied  " + title;

    public static DebloatCliResult ApplyCompleted(
        string productName,
        DebloatTarget target,
        DebloatPlan plan,
        IReadOnlyList<string> appliedTitles,
        int entryCount,
        string restorePointStatus,
        string journalPath)
    {
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.AddRange(appliedTitles.Select(AppliedLine));
        stdout.Add($"Completed: {entryCount} applied. Restore point: {restorePointStatus}.");
        stdout.Add("Journal: " + journalPath);
        stdout.Add("Undo from the Debloat page or pass the same target after review.");
        return new DebloatCliResult(stdout, Array.Empty<string>(), entryCount > 0 ? 0 : 4);
    }

    public static DebloatCliResult ApplyRolledBack(
        string productName,
        DebloatTarget target,
        DebloatPlan plan,
        IReadOnlyList<string> appliedTitles,
        string failureMessage,
        string journalPath)
    {
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.AddRange(appliedTitles.Select(AppliedLine));
        var stderr = new[]
        {
            "Failed and partially rolled back: " + failureMessage,
            "Journal: " + journalPath,
        };
        return new DebloatCliResult(stdout, stderr, 1);
    }

    public static DebloatCliResult ApplyStopped(
        string productName,
        DebloatTarget target,
        DebloatPlan plan,
        IReadOnlyList<string> appliedTitles,
        string failureMessage)
    {
        var stdout = new List<string> { Banner(productName) };
        stdout.AddRange(PlanLines(target, plan));
        stdout.AddRange(appliedTitles.Select(AppliedLine));
        bool declined = failureMessage.Contains("declined", StringComparison.OrdinalIgnoreCase);
        return new DebloatCliResult(
            stdout,
            new[] { "Stopped: " + failureMessage },
            declined ? 3 : 1);
    }
}
