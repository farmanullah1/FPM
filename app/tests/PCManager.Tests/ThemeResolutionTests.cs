// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Theme;
using Xunit;

namespace PCManager.Tests;

public sealed class ThemeResolutionTests
{
    [Theory]
    [InlineData(ThemeOption.System)]
    [InlineData(ThemeOption.Default)]
    public void System_follows_windows_in_both_directions(ThemeOption option)
    {
        Assert.True(ThemeResolution.IsDark(option, systemDark: true));
        Assert.False(ThemeResolution.IsDark(option, systemDark: false));
    }

    [Fact]
    public void An_explicit_choice_is_not_overridden_by_windows()
    {
        Assert.True(ThemeResolution.IsDark(ThemeOption.Dark, systemDark: false));
        Assert.False(ThemeResolution.IsDark(ThemeOption.Light, systemDark: true));
    }

    [Fact]
    public void Only_system_choices_are_eligible_for_live_follow()
    {
        Assert.True(ThemeResolution.FollowsSystem(ThemeOption.System, devOverride: null));
        Assert.True(ThemeResolution.FollowsSystem(ThemeOption.Default, devOverride: null));
        Assert.False(ThemeResolution.FollowsSystem(ThemeOption.Light, devOverride: null));
        Assert.False(ThemeResolution.FollowsSystem(ThemeOption.Dark, devOverride: null));
    }

    [Fact]
    public void A_dev_capture_override_wins_but_blocks_live_follow()
    {
        Assert.True(ThemeResolution.IsDark(ThemeOption.Light, systemDark: false, ThemeOption.Dark));
        Assert.False(ThemeResolution.IsDark(ThemeOption.Dark, systemDark: true, ThemeOption.Light));
        Assert.False(ThemeResolution.FollowsSystem(ThemeOption.System, ThemeOption.Light));
    }
}
