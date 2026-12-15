// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>O11 category/hidden filtering shared by the page and its tests.</summary>
public static class AiToolFilter
{
    public static IReadOnlyList<ToolboxTool> Filter(
        IEnumerable<ToolboxTool> tools,
        string? category,
        IEnumerable<string> hiddenIds)
    {
        var hidden = new HashSet<string>(hiddenIds, StringComparer.OrdinalIgnoreCase);
        string selected = string.IsNullOrWhiteSpace(category) ? "All" : category;
        return tools
            .Where(tool => !hidden.Contains(tool.Id))
            .Where(tool => string.Equals(selected, "All", StringComparison.OrdinalIgnoreCase) ||
                           string.Equals(tool.Category.ToString(), selected, StringComparison.OrdinalIgnoreCase))
            .ToList();
    }
}