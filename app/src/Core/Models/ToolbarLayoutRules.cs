// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Models;

/// <summary>V8-13c toolbar layout rules, kept independent of WPF.</summary>
public static class ToolbarLayoutRules
{
    public const int MaximumLines = 3;

    public static int EnabledLineCount(IEnumerable<ToolboxLayoutEntry> layout) =>
        layout.Count(entry =>
            entry.Enabled &&
            entry.Kind is ToolboxLayoutKind.Metric &&
            !entry.Id.Equals("metric_ram", StringComparison.OrdinalIgnoreCase));

    public static bool CanEnableMetric(
        IEnumerable<ToolboxLayoutEntry> layout,
        ToolboxLayoutEntry entry)
    {
        if (entry.Id.Equals("metric_ram", StringComparison.OrdinalIgnoreCase))
        {
            return true;
        }

        if (entry.Kind != ToolboxLayoutKind.Metric)
        {
            return true;
        }

        return EnabledLineCount(layout) < MaximumLines ||
               layout.Any(item =>
                   item.Enabled &&
                   item.Id.Equals(entry.Id, StringComparison.OrdinalIgnoreCase));
    }

    public static string BuildPreview(IEnumerable<ToolboxLayoutEntry> layout)
    {
        ToolboxLayoutEntry[] enabled = layout.Where(entry => entry.Enabled).ToArray();
        ToolboxLayoutEntry[] lines = enabled
            .Where(entry =>
                entry.Kind == ToolboxLayoutKind.Metric &&
                !entry.Id.Equals("metric_ram", StringComparison.OrdinalIgnoreCase))
            .Take(MaximumLines)
            .ToArray();
        ToolboxLayoutEntry[] tools = enabled
            .Where(entry => entry.Kind != ToolboxLayoutKind.Metric)
            .Take(6)
            .ToArray();

        string lineText = lines.Length == 0
            ? "No extra metric lines"
            : string.Join(" · ", lines.Select(entry => entry.Title));
        string toolText = tools.Length == 0
            ? "No tools"
            : $"{tools.Length} tool(s)";

        return $"RAM ring · {lineText} · {toolText}";
    }
}
