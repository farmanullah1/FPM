// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Tour;

/// <summary>
/// One coach-mark step. <see cref="PageKey"/> is the page the shell opens before looking for the
/// anchor; <see cref="AnchorKey"/> names a <c>TourAnchor</c> target in that page or the shell chrome.
/// </summary>
public sealed record TourStep(
    string Id,
    string Title,
    string Body,
    string PageKey,
    string AnchorKey);

/// <summary>
/// V8-19 §15: the nine coach marks, in reading order. The optional taskbar-pin step stays out of the
/// tour because Windows has no supported pin API; Settings → Help explains the manual step instead.
/// </summary>
public static class TourCatalog
{
    public static IReadOnlyList<TourStep> Steps { get; } = new[]
    {
        new TourStep(
            "boost",
            "Boost frees memory",
            "Boost measures memory, trims working sets and can release safe temporary files. "
            + "Only a Boost you start can delete temp files, and the result stays on Home.",
            "home",
            "boost"),

        new TourStep(
            "health",
            "Health check explains the score",
            "Health check runs seven read-only checks — PC, network, space, apps, usage traces, "
            + "default settings and startup — and explains every deduction. Nothing is changed.",
            "home",
            "health"),

        new TourStep(
            "cleanup",
            "Deep cleanup reviews before deleting",
            "Deep cleanup scans, groups and explains every candidate, then shows a review where you "
            + "untick rows. Nothing is removed until the single Confirm.",
            "home",
            "deep-cleanup"),

        new TourStep(
            "storage",
            "Storage keeps cleanup and disks together",
            "Storage holds the drive readings, cleanup entry points, Downloads, large-file and "
            + "duplicate scans, plus the read-only disk analysis window.",
            "storage",
            "storage"),

        new TourStep(
            "process",
            "Process shows what is running",
            "Process lists running apps, background processes and memory. End asks an app to close "
            + "first and only offers the forced End task after it is still running.",
            "process",
            "process"),

        new TourStep(
            "toolbox",
            "AI Tools and the desktop toolbar",
            "Toolbox has the local utilities and the AI tool grid. The floating toolbar can stay on "
            + "top of the desktop, show live memory and start Boost without the main window.",
            "toolbox",
            "toolbox"),

        new TourStep(
            "restore",
            "Restore and Undo bring changes back",
            "Restore measures default-setting drift, keeps the combined undo timeline and offers "
            + "per-row recovery. Restore points are created only through an explicit confirmed action.",
            "restore",
            "restore"),

        new TourStep(
            "features",
            "Features is where Debloat lives",
            "Settings → Features keeps Windows and Android debloat off and hidden until you accept "
            + "the one-time explainer. Every other setting, including this Help page, is beside it.",
            "settings",
            "settings"),

        new TourStep(
            "palette",
            "Ctrl+K reaches every page",
            "Press Ctrl+K anywhere to search pages and commands. Esc closes the palette; Ctrl+, opens "
            + "Settings and F5 refreshes the current page.",
            "settings",
            "search"),
    };

    public static TourStep? Find(string id) =>
        Steps.FirstOrDefault(step => string.Equals(step.Id, id, StringComparison.Ordinal));
}

/// <summary>
/// Pure step movement used by the overlay when an anchor is hidden (compact rail, disabled surface).
/// </summary>
public static class TourPlan
{
    /// <summary>
    /// Returns the next step index in <paramref name="direction"/> whose anchor key is not in
    /// <paramref name="unavailable"/>, or -1 when the tour has no visible step left that way.
    /// </summary>
    public static int Move(
        IReadOnlyList<TourStep> steps,
        int fromExclusive,
        int direction,
        IReadOnlySet<string> unavailable)
    {
        if (direction == 0)
        {
            return -1;
        }

        for (int index = fromExclusive + direction; index >= 0 && index < steps.Count; index += direction)
        {
            if (!unavailable.Contains(steps[index].AnchorKey))
            {
                return index;
            }
        }

        return -1;
    }
}
