// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Layout;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

public sealed class ResponsiveLayoutTests
{
    [Theory]
    [InlineData(360, LayoutMode.Compact)]
    [InlineData(439, LayoutMode.Compact)]
    [InlineData(440, LayoutMode.Standard)]
    [InlineData(460, LayoutMode.Standard)]
    [InlineData(640, LayoutMode.Standard)]
    [InlineData(641, LayoutMode.Mid)]
    [InlineData(959, LayoutMode.Mid)]
    [InlineData(960, LayoutMode.Expanded)]
    [InlineData(1280, LayoutMode.Expanded)]
    public void Every_width_lands_in_exactly_one_layout(double width, LayoutMode expected)
        => Assert.Equal(expected, ResponsiveLayout.ModeFor(width));

    [Theory]
    [InlineData(LayoutMode.Compact, 0)]
    [InlineData(LayoutMode.Standard, 64)]
    [InlineData(LayoutMode.Mid, 64)]
    [InlineData(LayoutMode.Expanded, 220)]
    public void Rail_width_follows_the_layout(LayoutMode mode, double expected)
        => Assert.Equal(expected, ResponsiveLayout.RailWidthFor(mode));

    [Fact]
    public void Only_compact_uses_the_bottom_bar()
    {
        Assert.True(ResponsiveLayout.UsesBottomBar(LayoutMode.Compact));
        Assert.False(ResponsiveLayout.UsesBottomBar(LayoutMode.Standard));
        Assert.False(ResponsiveLayout.UsesBottomBar(LayoutMode.Mid));
        Assert.False(ResponsiveLayout.UsesBottomBar(LayoutMode.Expanded));
    }

    [Fact]
    public void Default_window_is_460_by_680()
    {
        Assert.Equal(460, ResponsiveLayout.DefaultWidth);
        Assert.Equal(680, ResponsiveLayout.DefaultHeight);
        Assert.Equal(LayoutMode.Standard, ResponsiveLayout.ModeFor(ResponsiveLayout.DefaultWidth));
    }

    [Fact]
    public void New_settings_start_at_the_v8_window_size()
    {
        var settings = new AppSettings();

        Assert.Equal(ResponsiveLayout.DefaultWidth, settings.MainWindowWidth);
        Assert.Equal(ResponsiveLayout.DefaultHeight, settings.MainWindowHeight);
    }
}
