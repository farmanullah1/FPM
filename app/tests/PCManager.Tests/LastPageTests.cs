// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Models;
using PCManager.Core.Navigation;
using Xunit;

namespace PCManager.Tests;

/// <summary>SH-07: the remembered page restores only when the setting is on and the key exists.</summary>
public sealed class LastPageTests
{
    [Fact]
    public void Returns_the_key_when_remembering_and_the_page_exists()
    {
        Assert.Equal("storage", LastPage.Resolve(true, "storage", new[] { "home", "storage" }));
    }

    [Fact]
    public void Returns_null_when_the_setting_is_off()
    {
        Assert.Null(LastPage.Resolve(false, "storage", new[] { "home", "storage" }));
    }

    [Fact]
    public void Returns_null_for_an_unknown_or_missing_key()
    {
        Assert.Null(LastPage.Resolve(true, "debloat", new[] { "home", "storage" }));
        Assert.Null(LastPage.Resolve(true, null, new[] { "home" }));
        Assert.Null(LastPage.Resolve(true, "  ", new[] { "home" }));
    }

    [Fact]
    public void Settings_round_trip_keeps_the_setting_and_the_key()
    {
        var settings = new AppSettings { RememberLastPage = false, LastPageKey = "apps" };

        string json = JsonSerializer.Serialize(settings);
        AppSettings back = JsonSerializer.Deserialize<AppSettings>(json)!;

        Assert.False(back.RememberLastPage);
        Assert.Equal("apps", back.LastPageKey);
    }

    [Fact]
    public void Settings_default_to_remembering_home()
    {
        var settings = new AppSettings();

        Assert.True(settings.RememberLastPage);
        Assert.Equal(LastPage.Home, settings.LastPageKey);
    }
}
