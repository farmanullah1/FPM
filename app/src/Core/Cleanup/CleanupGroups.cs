// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.Core.Cleanup;

/// <summary>What the sticky bar reports: the ticked rows and what they would recover.</summary>
public readonly record struct CleanupSelection(int Count, long Bytes)
{
    public bool IsEmpty => Count == 0;

    public string SizeText => ByteFormatter.Format(Bytes);

    /// <summary>§7.3 sticky bar: "{n} selected · {size} potential recovery".</summary>
    public string SummaryText => Count == 0
        ? "Nothing selected"
        : $"{Count} selected · {SizeText} potential recovery";
}

/// <summary>
/// §7.3: one collapsible category. Rows are the measured candidates, so a tick on a row and a tick
/// on the group address the same objects the approval parser reads.
/// </summary>
public sealed record CleanupGroup(string Key, string Title, string IconKey, IReadOnlyList<CleanupCandidate> Rows)
{
    public long Bytes => Rows.Sum(row => row.Bytes);

    public string SizeText => ByteFormatter.Format(Bytes);

    public string CountText => Rows.Count == 1 ? "1 row" : $"{Rows.Count} rows";

    /// <summary>The highest tier in the group, so a mixed group never reads safer than it is.</summary>
    public CleanupTier Tier => Rows.Any(row => row.Tier == CleanupTier.OptIn)
        ? CleanupTier.OptIn
        : Rows.Any(row => row.Tier == CleanupTier.Caution)
            ? CleanupTier.Caution
            : CleanupTier.Safe;

    public string TierText => Tier switch
    {
        CleanupTier.Safe => "Safe",
        CleanupTier.Caution => "Caution",
        _ => "Opt-in",
    };
}

/// <summary>Groups a scan into the window's categories, in the §7.3 order.</summary>
public static class CleanupGroups
{
    private static readonly (string Category, string Title, string IconKey)[] Sections =
    {
        ("AI & IDE cleanup", "AI & IDE", "AiIde"),
        ("Developer cache", "Developer", "DevCache"),
        ("Browser & app cache", "Browser & apps", "BrowserCache"),
        ("Windows cleanup", "Windows", "Temp"),
        ("Logs & crash reports", "Logs & crash", "Logs"),
    };

    public static IReadOnlyList<CleanupGroup> Build(IEnumerable<CleanupCandidate> rows)
    {
        ArgumentNullException.ThrowIfNull(rows);

        return rows
            .GroupBy(row => row.Category, StringComparer.OrdinalIgnoreCase)
            .Select(group =>
            {
                int index = Array.FindIndex(Sections, section =>
                    string.Equals(section.Category, group.Key, StringComparison.OrdinalIgnoreCase));
                (string Category, string Title, string IconKey) section =
                    index >= 0 ? Sections[index] : (group.Key, group.Key, "Cache");

                return (Index: index < 0 ? int.MaxValue : index, Group: new CleanupGroup(
                    section.Category,
                    section.Title,
                    section.IconKey,
                    group
                        .OrderBy(row => row.Tier)
                        .ThenByDescending(row => row.Bytes)
                        .ThenBy(row => row.Number)
                        .ToList()));
            })
            .OrderBy(entry => entry.Index)
            .ThenBy(entry => entry.Group.Title, StringComparer.OrdinalIgnoreCase)
            .Select(entry => entry.Group)
            .ToList();
    }

    /// <summary>Only rows a plan may contain: ticked and with bytes on disk.</summary>
    public static CleanupSelection Summarize(IEnumerable<CleanupCandidate> rows) =>
        Summarize(rows, _ => true);

    public static CleanupSelection Summarize(IEnumerable<CleanupCandidate> rows, Func<CleanupCandidate, bool> filter)
    {
        var selected = rows.Where(row => row.IsSelected && row.Bytes > 0 && filter(row)).ToList();
        return new CleanupSelection(selected.Count, selected.Sum(row => row.Bytes));
    }
}

/// <summary>One entry in the §7.3 mode chooser. A profile preset only changes which rows are ticked.</summary>
public sealed record CleanupMode(string Id, string Label, string Hint, CleanupProfileKind? Profile)
{
    public bool IsSelectable => Profile is not null;
}

/// <summary>
/// M1 lists One-Click · Quick · AI &amp; Developer · Browser &amp; Apps · Windows · Custom. The catalog's
/// quick profile *is* the Safe set, so One-Click and Quick would be the same preset; the chooser
/// shows one button labelled One-Click. "From Health check" carries an explicit selection instead.
/// </summary>
public static class CleanupModes
{
    public const string OneClick = "one-click";
    public const string FromHealthCheck = "from-health-check";

    public static IReadOnlyList<CleanupMode> All { get; } = new[]
    {
        new CleanupMode(
            OneClick,
            "One-Click",
            "Every Safe row across each supported category; Caution and Opt-in rows stay unticked.",
            CleanupProfileKind.QuickClean),
        new CleanupMode(
            "developer",
            "AI & Developer",
            "AI IDE and developer package caches. Caution rows stay unticked.",
            CleanupProfileKind.DeveloperClean),
        new CleanupMode(
            "browsers",
            "Browser & Apps",
            "Edge, Chrome, Brave and Firefox caches only; cookies, history and sessions stay.",
            CleanupProfileKind.BrowserClean),
        new CleanupMode(
            "windows",
            "Windows",
            "Windows temp, Update, reports, shader and Recycle Bin rows; logs stay unticked.",
            CleanupProfileKind.WindowsClean),
        new CleanupMode(
            "custom",
            "Custom",
            "Every Safe and Caution row so each one can be reviewed; Opt-in stays unticked.",
            CleanupProfileKind.DeepReview),
        new CleanupMode(
            FromHealthCheck,
            "From Health check",
            "Only the cards ticked in the health check.",
            null),
    };

    /// <summary>The chooser's modes; the health-check handoff arrives with its card, not as a preset.</summary>
    public static IReadOnlyList<CleanupMode> Selectable { get; } =
        All.Where(mode => mode.IsSelectable).ToList();

    public static CleanupMode One => Find(OneClick)!;

    public static CleanupMode? Find(string? id) => All.FirstOrDefault(mode =>
        string.Equals(mode.Id, id, StringComparison.OrdinalIgnoreCase));

    /// <summary>Ticks the rows this mode owns and clears the rest; returns how many are now ticked.</summary>
    public static int Apply(CleanupMode mode, IEnumerable<CleanupCandidate> rows)
    {
        ArgumentNullException.ThrowIfNull(mode);
        ArgumentNullException.ThrowIfNull(rows);

        if (mode.Profile is not { } kind)
        {
            return rows.Count(row => row.IsSelected);
        }

        int ticked = 0;

        foreach (CleanupCandidate row in rows)
        {
            row.IsSelected = CleanupProfileCatalog.Includes(kind, row);
            if (row.IsSelected)
            {
                ticked++;
            }
        }

        return ticked;
    }
}
