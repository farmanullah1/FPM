// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using PCManager.Converters;
using PCManager.Localization;
using Xunit;

namespace PCManager.Tests;

[Collection("Localization")]
public sealed class LocalizationTests
{
    [Fact]
    public void English_resources_resolve_navigation_keys()
    {
        CultureInfo.CurrentUICulture = CultureInfo.GetCultureInfo("en-US");

        Assert.Equal("Home", AppLocalization.Get("Home"));
        Assert.Equal("Settings", AppLocalization.Get("Settings"));
    }

    [Fact]
    public void Urdu_resources_resolve_navigation_keys()
    {
        CultureInfo.CurrentUICulture = CultureInfo.GetCultureInfo("ur-PK");

        Assert.Equal("ہوم", AppLocalization.Get("Home"));
        Assert.Equal("ترتیبات", AppLocalization.Get("Settings"));
    }

    [Fact]
    public void Apply_switches_culture_and_rtl_at_runtime()
    {
        LocalizedStrings urdu = AppLocalization.Apply("ur");

        Assert.True(urdu.RightToLeft);
        Assert.Equal("ur", urdu.Language);
        Assert.Equal("ur-PK", CultureInfo.CurrentCulture.Name);
        Assert.Equal("ur-PK", CultureInfo.CurrentUICulture.Name);

        LocalizedStrings english = AppLocalization.Apply("en");

        Assert.False(english.RightToLeft);
        Assert.Equal("en-US", CultureInfo.CurrentUICulture.Name);
    }

    [Fact]
    public void Toast_converter_uses_the_selected_urdu_resources()
    {
        AppLocalization.Apply("ur");
        var converter = new ToastMessageConverter();

        string? converted = converter.Convert(
            "OneDrive will start with Windows.", typeof(string), null, CultureInfo.CurrentCulture) as string;

        Assert.NotNull(converted);
        Assert.Contains("ونڈوز", converted);
        Assert.DoesNotContain("will start", converted);

        AppLocalization.Apply("en");
    }
}

[CollectionDefinition("Localization")]
public sealed class LocalizationCollection
{
}
