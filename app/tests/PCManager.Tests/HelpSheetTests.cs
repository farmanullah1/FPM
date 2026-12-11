// SPDX-License-Identifier: GPL-3.0-or-later
using System.Reflection;
using PCManager.Core.Help;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class HelpSheetTests
{
    [Fact]
    public void Every_page_key_has_a_non_empty_help_topic()
    {
        string[] keys = typeof(PageKeys)
            .GetFields(BindingFlags.Public | BindingFlags.Static)
            .Where(field => field.IsLiteral && field.FieldType == typeof(string))
            .Select(field => (string)field.GetRawConstantValue()!)
            .ToArray();

        Assert.NotEmpty(keys);

        foreach (string key in keys)
        {
            Assert.True(HelpCatalog.TryGet(key, out HelpTopic topic), $"No help topic for {key}.");
            Assert.False(string.IsNullOrWhiteSpace(topic.Title));
            Assert.False(string.IsNullOrWhiteSpace(topic.Summary));
            Assert.NotEmpty(topic.Points);
            Assert.All(topic.Points, point => Assert.False(string.IsNullOrWhiteSpace(point)));
        }
    }

    [Fact]
    public void Unknown_page_gets_an_honest_fallback()
    {
        Assert.False(HelpCatalog.TryGet("not-a-page", out HelpTopic topic));
        Assert.Equal("FPM help", topic.Title);
        Assert.Contains("shortcuts", topic.Summary, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public void Whats_new_reads_only_the_unreleased_added_block()
    {
        const string markdown = """
            # Changelog

            ## [Unreleased]

            ### Fixed
            - Fixed an old bug.

            ### Added
            - **Tour and help (V8-19)**: Nine coach marks and a page help sheet.
              The tour skips hidden anchors.
            - **Pin help**: Windows has no supported API.

            ### Changed
            - Something else.

            ## [1.0.0]
            ### Added
            - **Old release**: This must not appear.
            """;

        IReadOnlyList<WhatsNewEntry> entries = WhatsNewReader.Read(markdown);

        Assert.Equal(2, entries.Count);
        Assert.Equal("Tour and help (V8-19)", entries[0].Title);
        Assert.Contains("Nine coach marks", entries[0].Details);
        Assert.Contains("skips hidden anchors", entries[0].Details);
        Assert.Equal("Pin help", entries[1].Title);
        Assert.DoesNotContain(entries, entry => entry.Title.Contains("Old release", StringComparison.Ordinal));
    }

    [Fact]
    public void Whats_new_limits_the_sheet_and_handles_missing_files()
    {
        string markdown = "## [Unreleased]\n### Added\n"
            + string.Concat(Enumerable.Range(1, 10).Select(index => $"- **Item {index}**: Detail {index}.\n"));

        Assert.Equal(WhatsNewReader.MaximumEntries, WhatsNewReader.Read(markdown).Count);
        Assert.Empty(WhatsNewReader.ReadFile(Path.Combine(Path.GetTempPath(), Guid.NewGuid() + ".md")));
        Assert.Empty(WhatsNewReader.Read(string.Empty));

        string longEntry = "## [Unreleased]\n### Added\n- **Long**: " + new string('x', 500) + "\n";
        string details = WhatsNewReader.Read(longEntry)[0].Details;
        Assert.True(details.Length <= 300);
        Assert.EndsWith("...", details);
    }

    [Fact]
    public void Help_sheet_switches_between_page_help_and_whats_new()
    {
        var sheet = new HelpSheetViewModel();

        sheet.OpenPage(PageKeys.Process);
        Assert.True(sheet.IsOpen);
        Assert.False(sheet.IsWhatsNew);
        Assert.Equal("Process", sheet.Title);
        Assert.NotEmpty(sheet.Items);

        sheet.Close();
        Assert.False(sheet.IsOpen);

        sheet.OpenWhatsNew(new[] { new WhatsNewEntry("One", "First detail.") });
        Assert.True(sheet.IsOpen);
        Assert.True(sheet.IsWhatsNew);
        Assert.Equal("One", sheet.Items[0].Heading);
        Assert.Equal("First detail.", sheet.Items[0].Text);
        Assert.Equal("One", sheet.Items[0].ToString());
    }
}
