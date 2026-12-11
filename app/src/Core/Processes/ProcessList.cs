// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.Core.Processes;

/// <summary>
/// §7.4 Process page: the measured running processes split into the apps a person is using and the
/// background processes without a window, plus the search/sort the page shares between its tabs.
/// Pure reads, so the grouping can be tested without a desktop.
/// </summary>
public static class ProcessList
{
    /// <summary>"End these apps if needed" shows the heaviest eight; "All apps" shows the rest too.</summary>
    public const int SuggestedCount = 8;

    /// <summary>A non-system process with a window: only these are ever offered an End button.</summary>
    public static bool IsUserApp(ProcessInfo process)
    {
        ArgumentNullException.ThrowIfNull(process);
        return !process.IsSystem && process.HasMainWindow;
    }

    /// <summary>A non-system process without a window: the Background tab.</summary>
    public static bool IsBackground(ProcessInfo process)
    {
        ArgumentNullException.ThrowIfNull(process);
        return !process.IsSystem && !process.HasMainWindow;
    }

    public static IReadOnlyList<ProcessInfo> Foreground(IEnumerable<ProcessInfo> processes) =>
        Sort(processes.Where(IsUserApp));

    public static IReadOnlyList<ProcessInfo> Background(IEnumerable<ProcessInfo> processes) =>
        Sort(processes.Where(IsBackground));

    /// <summary>The heaviest apps, in the same order as the All apps list.</summary>
    public static IReadOnlyList<ProcessInfo> Suggested(IEnumerable<ProcessInfo> apps) =>
        apps.Take(SuggestedCount).ToArray();

    public static IReadOnlyList<ProcessInfo> FilterAndSort(
        IEnumerable<ProcessInfo> processes,
        string? search,
        string? sort)
    {
        ArgumentNullException.ThrowIfNull(processes);

        IEnumerable<ProcessInfo> filtered = processes;

        if (!string.IsNullOrWhiteSpace(search))
        {
            filtered = filtered.Where(process =>
                process.Name.Contains(search.Trim(), StringComparison.OrdinalIgnoreCase));
        }

        return sort switch
        {
            "CPU" => filtered
                .OrderByDescending(process => process.CpuPercent)
                .ThenBy(process => process.Name, StringComparer.OrdinalIgnoreCase)
                .ToArray(),
            "Name" => filtered
                .OrderBy(process => process.Name, StringComparer.OrdinalIgnoreCase)
                .ToArray(),
            _ => Sort(filtered),
        };
    }

    /// <summary>§7.4 subtitle: how many apps are running and how much memory they hold.</summary>
    public static string FootprintText(IReadOnlyCollection<ProcessInfo> apps)
    {
        ArgumentNullException.ThrowIfNull(apps);

        long bytes = apps.Sum(app => app.MemoryBytes);
        string count = apps.Count == 1 ? "1 app" : $"{apps.Count} apps";
        return $"{count} · {ByteFormatter.Format(bytes)} in use";
    }

    private static IReadOnlyList<ProcessInfo> Sort(IEnumerable<ProcessInfo> processes) =>
        processes
            .OrderByDescending(process => process.MemoryBytes)
            .ThenBy(process => process.Name, StringComparer.OrdinalIgnoreCase)
            .ToArray();
}
