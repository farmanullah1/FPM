// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Elevation;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: elevated cleanup target golden vectors from the C# oracle.</summary>
public sealed class CleanupElevatedGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private const string WindowsToken = "{WINDOWS}";

    [Fact]
    public void Elevated_vectors_match_committed_golden_file()
    {
        static string Tokenize(string value) => value.Replace(
            Environment.GetFolderPath(Environment.SpecialFolder.Windows),
            WindowsToken,
            StringComparison.OrdinalIgnoreCase);

        var all = new JsonArray();
        foreach (ElevatedCleanTarget target in ElevatedCleanTargets.All)
        {
            all.Add(TargetJson(target, Tokenize));
        }
        string?[] ruleIds = ["windows.system-temp", "WINDOWS.UPDATE-CACHE", "windows.unknown", null];
        var lookups = new JsonArray();
        foreach (string? ruleId in ruleIds)
        {
            bool found = ElevatedCleanTargets.TryGet(ruleId, out ElevatedCleanTarget target);
            JsonObject entry = TargetJson(target, Tokenize);
            entry["found"] = found;
            entry["inputRuleId"] = ruleId;
            lookups.Add(entry);
        }
        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "targets-and-lookups",
            ["input"] = new JsonObject
            {
                ["windowsFolder"] = WindowsToken,
                ["ruleIds"] = new JsonArray(ruleIds.Select(ruleId =>
                    ruleId is null ? null : (JsonNode)ruleId).ToArray())
            },
            ["expected"] = new JsonObject
            {
                ["all"] = all,
                ["lookups"] = lookups
            },
            ["source"] = "CleanupLogicTests.Elevated_targets_are_fixed_and_ordered"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "elevated-targets.json",
            CleanupGoldenSupport.Serialize(new JsonArray(vector)));
    }

    private static JsonObject TargetJson(ElevatedCleanTarget target, Func<string, string> tokenize) => new()
    {
        ["ruleId"] = target.RuleId,
        ["displayName"] = target.DisplayName,
        ["roots"] = CleanupGoldenSupport.StringArray(target.Roots.Select(tokenize)),
        ["minimumAgeMinutes"] = (long)target.MinimumAge.TotalMinutes,
        ["stopUpdateServices"] = target.StopUpdateServices
    };
}
