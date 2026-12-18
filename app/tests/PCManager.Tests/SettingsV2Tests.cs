// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Settings;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-18: every Settings control is reachable from the section catalog, and About reads real build data.</summary>
public sealed class SettingsV2Tests
{
    [Theory]
    [InlineData("start with windows", SettingsSections.General)]
    [InlineData("remember last page", SettingsSections.General)]
    [InlineData("restore toolbar at sign-in", SettingsSections.General)]
    [InlineData("splash screen", SettingsSections.General)]
    [InlineData("close button", SettingsSections.General)]
    [InlineData("language", SettingsSections.General)]
    [InlineData("smart boost", SettingsSections.Performance)]
    [InlineData("temporary files", SettingsSections.Performance)]
    [InlineData("usage tracking", SettingsSections.Performance)]
    [InlineData("theme", SettingsSections.Appearance)]
    [InlineData("reduce motion", SettingsSections.Appearance)]
    [InlineData("battery", SettingsSections.Appearance)]
    [InlineData("temperature", SettingsSections.Appearance)]
    [InlineData("text selection toolbar", SettingsSections.Features)]
    [InlineData("windows debloat", SettingsSections.Features)]
    [InlineData("android debloat", SettingsSections.Features)]
    [InlineData("agents preview", SettingsSections.Features)]
    [InlineData("downloads videos", SettingsSections.Features)]
    [InlineData("torrents", SettingsSections.Features)]
    [InlineData("local api", SettingsSections.Features)]
    [InlineData("mcp server", SettingsSections.Features)]
    [InlineData("hardware sensors", SettingsSections.Features)]
    [InlineData("show toolbar", SettingsSections.DesktopToolbar)]
    [InlineData("virtual desktops", SettingsSections.DesktopToolbar)]
    [InlineData("quarantine", SettingsSections.Cleanup)]
    [InlineData("quarantine instead of delete", SettingsSections.Cleanup)]
    [InlineData("restore point", SettingsSections.Cleanup)]
    [InlineData("whitelist", SettingsSections.Cleanup)]
    [InlineData("protected paths", SettingsSections.Cleanup)]
    [InlineData("quiet hours", SettingsSections.Notifications)]
    [InlineData("full screen", SettingsSections.Notifications)]
    [InlineData("diagnostics", SettingsSections.Privacy)]
    [InlineData("settings file", SettingsSections.Privacy)]
    [InlineData("privacy", SettingsSections.Privacy)]
    [InlineData("readiness check", SettingsSections.Help)]
    [InlineData("shortcuts", SettingsSections.Help)]
    [InlineData("version", SettingsSections.About)]
    [InlineData("commit", SettingsSections.About)]
    [InlineData("build date", SettingsSections.About)]
    [InlineData("channel", SettingsSections.About)]
    [InlineData("releases", SettingsSections.About)]
    [InlineData("report an issue", SettingsSections.About)]
    [InlineData("third-party notices", SettingsSections.About)]
    public void Search_reaches_the_section_that_owns_the_setting(string query, string expectedKey)
    {
        Assert.True(SettingsSections.Matches(expectedKey, query));
    }

    [Fact]
    public void Search_requires_every_token_and_ignores_case()
    {
        Assert.True(SettingsSections.Matches(SettingsSections.Performance, "SMART boost"));
        Assert.False(SettingsSections.Matches(SettingsSections.Performance, "smart quarantine"));
        Assert.False(SettingsSections.Matches(SettingsSections.General, "smart boost"));
    }

    [Fact]
    public void Every_section_has_searchable_keywords_and_a_unique_key()
    {
        Assert.Equal(
            SettingsSections.All.Count,
            SettingsSections.All.Select(section => section.Key).Distinct(StringComparer.Ordinal).Count());

        foreach (SettingsSections.Section section in SettingsSections.All)
        {
            Assert.False(string.IsNullOrWhiteSpace(section.Title));
            Assert.False(string.IsNullOrWhiteSpace(section.Keywords));
            Assert.True(SettingsSections.Matches(section, section.Title));
        }
    }

    [Fact]
    public void Version_has_no_build_metadata_and_commit_is_real_or_explicitly_unavailable()
    {
        Assert.DoesNotContain('+', AppInfo.Version);
        Assert.True(
            AppInfo.Commit == "Unavailable" || AppInfo.Commit.Length >= 7,
            $"Unexpected commit value: {AppInfo.Commit}");
        Assert.True(AppInfo.CommitShort.Length <= 7);
        Assert.Equal(AppInfo.Commit == "Unavailable", AppInfo.CommitShort == "Unavailable");
    }
}
