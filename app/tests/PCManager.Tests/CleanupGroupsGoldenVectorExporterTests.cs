// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: cleanup grouping and selection golden vectors from the C# oracle.</summary>
public sealed class CleanupGroupsGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public void Group_vectors_match_committed_golden_file()
    {
        CleanupCandidate[] rows =
        [
            Row("windows.temp", "Windows cleanup", CleanupTier.Safe, 2048, 1, false),
            Row("ai.cache", "AI & IDE cleanup", CleanupTier.Safe, 4096, 2, false),
            Row("windows.update", "Windows cleanup", CleanupTier.Caution, 1024, 3, false),
            Row("browser.edge", "Browser & app cache", CleanupTier.Safe, 8192, 4, false),
            Row("misc.unknown", "Other cache", CleanupTier.Safe, 1024, 5, false),
            Row("windows.zero", "Windows cleanup", CleanupTier.Safe, 0, 6, false),
            Row("logs.crash", "Logs & crash reports", CleanupTier.Caution, 512, 7, false),
            Row("dev.cache", "Developer cache", CleanupTier.Safe, 512, 8, false)
        ];
        var expectedGroups = new JsonArray();
        foreach (CleanupGroup group in CleanupGroups.Build(rows))
        {
            expectedGroups.Add(new JsonObject
            {
                ["key"] = group.Key,
                ["title"] = group.Title,
                ["iconKey"] = group.IconKey,
                ["bytes"] = group.Bytes,
                ["sizeText"] = group.SizeText,
                ["countText"] = group.CountText,
                ["tier"] = group.Tier.ToString(),
                ["tierText"] = group.TierText,
                ["rowNumbers"] = new JsonArray(group.Rows.Select(row => (JsonNode)row.Number).ToArray())
            });
        }
        var groupsVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "groups-order-and-worst-tier",
            ["input"] = new JsonObject
            {
                ["rows"] = new JsonArray(rows.Select(CleanupProfilesGoldenVectorExporterTests.RowJson).ToArray())
            },
            ["expected"] = new JsonObject { ["groups"] = expectedGroups },
            ["source"] = "CleanupLogicTests.Groups_follow_section_order_and_report_worst_tier"
        };

        CleanupCandidate[] summaryRows =
        [
            Row("a.one", "Windows cleanup", CleanupTier.Safe, 2048, 1, true),
            Row("a.two", "Windows cleanup", CleanupTier.Safe, 1024, 2, true),
            Row("a.zero", "Windows cleanup", CleanupTier.Safe, 0, 3, true),
            Row("a.off", "Windows cleanup", CleanupTier.Safe, 4096, 4, false)
        ];
        CleanupSelection all = CleanupGroups.Summarize(summaryRows);
        CleanupSelection filtered = CleanupGroups.Summarize(summaryRows, row => row.Rule.Id == "a.two");
        CleanupSelection empty = CleanupGroups.Summarize([], _ => true);
        var summaryVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "summarize-and-filter",
            ["input"] = new JsonObject
            {
                ["rows"] = new JsonArray(summaryRows.Select(CleanupProfilesGoldenVectorExporterTests.RowJson).ToArray()),
                ["filterRuleIds"] = CleanupGoldenSupport.StringArray(["a.two"]),
                ["emptyRows"] = new JsonArray()
            },
            ["expected"] = new JsonObject
            {
                ["all"] = SelectionJson(all),
                ["filtered"] = SelectionJson(filtered),
                ["empty"] = SelectionJson(empty)
            },
            ["source"] = "CleanupLogicTests.Summarize_returns_selected_rows_and_summary_text"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "cleanup-groups.json",
            CleanupGoldenSupport.Serialize(new JsonArray(groupsVector, summaryVector)));
    }

    private static JsonObject SelectionJson(CleanupSelection selection) => new()
    {
        ["count"] = selection.Count,
        ["bytes"] = selection.Bytes,
        ["sizeText"] = selection.SizeText,
        ["summaryText"] = selection.SummaryText,
        ["isEmpty"] = selection.IsEmpty
    };

    private static CleanupCandidate Row(
        string id,
        string category,
        CleanupTier tier,
        long bytes,
        int number,
        bool selected) =>
        CleanupProfilesGoldenVectorExporterTests.Row(id, category, tier, bytes, number, selected, false);
}
