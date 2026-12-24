// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: cleanup profile and mode golden vectors from the C# oracle.</summary>
public sealed class CleanupProfilesGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public void Profile_vectors_match_committed_golden_files()
    {
        var profiles = new JsonArray();
        foreach (CleanupProfile profile in CleanupProfileCatalog.All)
        {
            profiles.Add(new JsonObject
            {
                ["id"] = profile.Id,
                ["name"] = profile.Name,
                ["hint"] = profile.Hint,
                ["kind"] = profile.Kind.ToString()
            });
        }
        var modes = new JsonArray();
        foreach (CleanupMode mode in CleanupModes.All)
        {
            modes.Add(ModeJson(mode));
        }
        var catalogVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "catalog-and-modes",
            ["input"] = new JsonObject(),
            ["expected"] = new JsonObject
            {
                ["profiles"] = profiles,
                ["modes"] = modes,
                ["selectableIds"] = CleanupGoldenSupport.StringArray(CleanupModes.Selectable.Select(mode => mode.Id)),
                ["oneId"] = CleanupModes.One.Id
            },
            ["source"] = "CleanupLogicTests.Profiles_and_modes_list_the_catalog_in_order"
        };

        (CleanupProfileKind Kind, string RuleId, CleanupTier Tier, bool Running)[] cases =
        [
            (CleanupProfileKind.QuickClean, "browser.chrome", CleanupTier.Safe, false),
            (CleanupProfileKind.QuickClean, "windows.logs", CleanupTier.Caution, false),
            (CleanupProfileKind.QuickClean, "windows.patchcache", CleanupTier.OptIn, false),
            (CleanupProfileKind.DeveloperClean, "dev.npm", CleanupTier.Safe, false),
            (CleanupProfileKind.DeveloperClean, "ai.cursor", CleanupTier.Safe, false),
            (CleanupProfileKind.DeveloperClean, "dev.pnpm", CleanupTier.Caution, false),
            (CleanupProfileKind.DeveloperClean, "browser.chrome", CleanupTier.Safe, false),
            (CleanupProfileKind.AiWorkspaceClean, "ai.cursor", CleanupTier.Safe, false),
            (CleanupProfileKind.AiWorkspaceClean, "browser.chrome", CleanupTier.Safe, false),
            (CleanupProfileKind.AiWorkspaceClean, "ai.cursor", CleanupTier.Safe, true),
            (CleanupProfileKind.BrowserClean, "browser.firefox", CleanupTier.Safe, false),
            (CleanupProfileKind.BrowserClean, "dev.npm", CleanupTier.Safe, false),
            (CleanupProfileKind.WindowsClean, "windows.update-cache", CleanupTier.Safe, false),
            (CleanupProfileKind.WindowsClean, "windows.logs", CleanupTier.Caution, false),
            (CleanupProfileKind.WindowsClean, "windows.patchcache", CleanupTier.OptIn, false),
            (CleanupProfileKind.WindowsClean, "dev.npm", CleanupTier.Safe, false),
            (CleanupProfileKind.DeepReview, "windows.logs", CleanupTier.Caution, false),
            (CleanupProfileKind.DeepReview, "windows.patchcache", CleanupTier.OptIn, false),
            (CleanupProfileKind.DeepReview, "browser.chrome", CleanupTier.Safe, true)
        ];
        var caseArray = new JsonArray();
        var resultArray = new JsonArray();
        foreach (var item in cases)
        {
            CleanupCandidate candidate = Candidate(item.RuleId, item.Tier, item.Running);
            caseArray.Add(new JsonObject
            {
                ["profile"] = item.Kind.ToString(),
                ["ruleId"] = item.RuleId,
                ["tier"] = item.Tier.ToString(),
                ["isRunning"] = item.Running
            });
            resultArray.Add(CleanupProfileCatalog.Includes(item.Kind, candidate));
        }
        var includesVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "includes-matrix",
            ["input"] = new JsonObject { ["cases"] = caseArray },
            ["expected"] = new JsonObject { ["results"] = resultArray },
            ["source"] = "CleanupLogicTests.Profile_includes_matrix_matches_profiles"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "cleanup-profiles.json",
            CleanupGoldenSupport.Serialize(new JsonArray(catalogVector, includesVector)));

        CleanupCandidate[] rows =
        [
            Row("windows.temp", "Windows cleanup", CleanupTier.Safe, 100, 0, false, false),
            Row("windows.update", "Windows cleanup", CleanupTier.Caution, 200, 1, true, false),
            Row("dev.nuget", "Developer cache", CleanupTier.Safe, 300, 2, true, false),
            Row("browser.chrome", "Browser & app cache", CleanupTier.Safe, 400, 3, false, false),
            Row("ai.cursor", "AI & IDE cleanup", CleanupTier.Safe, 500, 4, true, true),
            Row("dev.credentials", "Developer cache", CleanupTier.OptIn, 600, 5, false, false)
        ];
        string[] modeIds = ["one-click", "developer", "browsers", "windows", "CUSTOM", "from-health-check"];
        var applyCases = new JsonArray();
        var applyResults = new JsonArray();
        foreach (string modeId in modeIds)
        {
            CleanupMode? mode = CleanupModes.Find(modeId);
            Assert.NotNull(mode);
            CleanupCandidate[] copy = rows.Select(Clone).ToArray();
            int ticked = CleanupModes.Apply(mode!, copy);
            applyCases.Add(new JsonObject { ["modeId"] = modeId });
            applyResults.Add(new JsonObject
            {
                ["ticked"] = ticked,
                ["selected"] = new JsonArray(copy.Select(row => (JsonNode)row.IsSelected).ToArray())
            });
        }
        var applyVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "apply-modes",
            ["input"] = new JsonObject
            {
                ["rows"] = new JsonArray(rows.Select(RowJson).ToArray()),
                ["cases"] = applyCases
            },
            ["expected"] = new JsonObject { ["results"] = applyResults },
            ["source"] = "CleanupLogicTests.Modes_tick_only_their_profile_rows"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "cleanup-modes.json",
            CleanupGoldenSupport.Serialize(new JsonArray(applyVector)));
    }

    internal static JsonObject ModeJson(CleanupMode mode) => new()
    {
        ["id"] = mode.Id,
        ["label"] = mode.Label,
        ["hint"] = mode.Hint,
        ["profile"] = mode.Profile?.ToString(),
        ["isSelectable"] = mode.IsSelectable
    };

    internal static JsonObject RowJson(CleanupCandidate row) => new()
    {
        ["number"] = row.Number,
        ["ruleId"] = row.Rule.Id,
        ["category"] = row.Rule.Category,
        ["tier"] = row.Tier.ToString(),
        ["bytes"] = row.Bytes,
        ["isSelected"] = row.IsSelected,
        ["isRunning"] = row.IsRunning
    };

    internal static CleanupCandidate Row(
        string id,
        string category,
        CleanupTier tier,
        long bytes,
        int number,
        bool selected,
        bool running) => new()
    {
        Number = number,
        Rule = new CleanupRule
        {
            Id = id,
            Category = category,
            Application = "Test app",
            Name = id,
            Description = "Test",
            SafetyNote = "Test",
            RebuildImpact = "Test",
            Tier = tier
        },
        Bytes = bytes,
        IsSelected = selected,
        IsRunning = running
    };

    private static CleanupCandidate Candidate(string ruleId, CleanupTier tier, bool running) => new()
    {
        Rule = new CleanupRule
        {
            Id = ruleId,
            Category = "Test",
            Application = "Test",
            Name = ruleId,
            Description = "Test",
            SafetyNote = "Test",
            RebuildImpact = "Test",
            Tier = tier
        },
        IsRunning = running
    };

    private static CleanupCandidate Clone(CleanupCandidate row) => new()
    {
        Number = row.Number,
        Rule = row.Rule,
        Roots = row.Roots,
        Bytes = row.Bytes,
        FileCount = row.FileCount,
        FolderCount = row.FolderCount,
        OldestWriteUtc = row.OldestWriteUtc,
        NewestWriteUtc = row.NewestWriteUtc,
        IsSelected = row.IsSelected,
        IsRunning = row.IsRunning
    };
}
