// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class CommandPaletteTests
{
    [Fact]
    public void Empty_query_preserves_the_full_catalog_order()
    {
        CommandPaletteEntry[] entries =
        {
            Entry("Open Memory", "Navigation"),
            Entry("Boost memory now", "Action"),
            Entry("Open Settings", "Navigation"),
        };

        IReadOnlyList<CommandPaletteEntry> result =
            MainViewModel.FilterPalette(entries, "  ");

        Assert.Equal(entries.Select(entry => entry.Title),
            result.Select(entry => entry.Title));
    }

    [Fact]
    public void Search_is_case_insensitive_across_title_and_category()
    {
        CommandPaletteEntry[] entries =
        {
            Entry("Open Memory", "Navigation"),
            Entry("Export settings", "Action"),
            Entry("Open Settings", "Navigation"),
        };

        Assert.Equal(new[] { "Open Memory" },
            MainViewModel.FilterPalette(entries, "memory").Select(entry => entry.Title));
        Assert.Equal(new[] { "Export settings" },
            MainViewModel.FilterPalette(entries, "action").Select(entry => entry.Title));
    }

    [Fact]
    public void Title_prefix_ranks_before_title_substring_and_category_match()
    {
        CommandPaletteEntry[] entries =
        {
            Entry("Open cleanup reports folder", "Action"),
            Entry("Open Memory", "Navigation"),
            Entry("Run memory relief", "Action"),
        };

        IReadOnlyList<CommandPaletteEntry> result =
            MainViewModel.FilterPalette(entries, "open");

        Assert.Equal("Open cleanup reports folder", result[0].Title);
        Assert.Equal("Open Memory", result[1].Title);
        Assert.DoesNotContain(result, entry => entry.Title == "Run memory relief");
    }

    [Fact]
    public void Unknown_query_returns_no_rows_without_fabricating_commands()
    {
        CommandPaletteEntry[] entries =
        {
            Entry("Open Memory", "Navigation"),
            Entry("Export settings", "Action"),
        };

        Assert.Empty(MainViewModel.FilterPalette(entries, "not-a-command"));
    }

    private static CommandPaletteEntry Entry(string title, string category) =>
        new(title, category, string.Empty, () => { });
}
