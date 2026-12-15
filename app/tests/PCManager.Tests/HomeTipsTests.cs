// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>HM-01: twelve local tips, each usable, and none of them leaving the machine.</summary>
public sealed class HomeTipsTests
{
    [Fact]
    public void Catalog_has_twelve_tips()
    {
        Assert.Equal(12, HomeTips.All.Count);
    }

    [Fact]
    public void Every_tip_has_a_title_body_and_link()
    {
        Assert.All(HomeTips.All, tip =>
        {
            Assert.False(string.IsNullOrWhiteSpace(tip.Title));
            Assert.False(string.IsNullOrWhiteSpace(tip.Body));
            Assert.False(string.IsNullOrWhiteSpace(tip.LinkText));
        });
    }

    [Fact]
    public void Titles_are_unique_so_the_carousel_never_repeats()
    {
        var titles = HomeTips.All.Select(tip => tip.Title).ToArray();
        Assert.Equal(titles.Length, titles.Distinct(StringComparer.Ordinal).Count());
    }

    [Fact]
    public void No_tip_points_outside_the_app()
    {
        Assert.All(HomeTips.All, tip =>
        {
            string text = tip.Title + " " + tip.Body + " " + tip.LinkText;
            Assert.DoesNotContain("http", text, StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("microsoft.com", text, StringComparison.OrdinalIgnoreCase);
        });
    }

    [Fact]
    public void Every_action_is_reachable_from_a_link()
    {
        // The default case opens the Tips window, so only the explicit actions need coverage here.
        HomeTipAction[] covered = HomeTips.All.Select(tip => tip.Action).Distinct().ToArray();
        Assert.Contains(HomeTipAction.TipsWindow, covered);
        Assert.Contains(HomeTipAction.CleanupCenter, covered);
    }

    [Fact]
    public void Tips_are_shown_on_home_by_default()
    {
        Assert.True(new AppSettings().ShowHomeTips);
    }
}
