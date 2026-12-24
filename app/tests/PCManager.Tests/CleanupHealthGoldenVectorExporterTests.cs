// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Cleanup;
using PCManager.Core.Health;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: health-check cleanup handoff golden vectors from the C# oracle.</summary>
public sealed class CleanupHealthGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public void Health_vectors_match_committed_golden_file()
    {
        (HealthStage[] Stages, int Cards, long Bytes)[] requests =
        [
            ([HealthStage.Space], 1, 2048),
            ([], 0, 0),
            ([HealthStage.UsageTraces, HealthStage.Network], 2, 1536),
            ([HealthStage.Space, HealthStage.UsageTraces], 3, 1_048_576)
        ];
        var requestInput = new JsonArray();
        var requestOutput = new JsonArray();
        foreach ((HealthStage[] stages, int cards, long bytes) in requests)
        {
            var request = new HealthCleanupRequest(stages, cards, bytes);
            requestInput.Add(new JsonObject
            {
                ["stages"] = CleanupGoldenSupport.StringArray(stages.Select(stage => stage.ToString())),
                ["cards"] = cards,
                ["bytes"] = bytes
            });
            requestOutput.Add(new JsonObject
            {
                ["isEmpty"] = request.IsEmpty,
                ["includesSpace"] = request.Includes(HealthStage.Space),
                ["buttonText"] = request.ButtonText
            });
        }
        var actionable = new JsonObject();
        foreach (HealthStage stage in Enum.GetValues<HealthStage>())
        {
            actionable[stage.ToString()] = HealthCleanupSelection.IsActionable(stage);
        }
        var requestVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "requests-and-button-text",
            ["input"] = new JsonObject { ["requests"] = requestInput },
            ["expected"] = new JsonObject
            {
                ["requests"] = requestOutput,
                ["actionable"] = actionable
            },
            ["source"] = "CleanupLogicTests.Health_request_and_selection_match_oracle"
        };

        (HealthStage[] Stages, int Cards, long Bytes)[] requestCases =
        [
            ([HealthStage.Space], 1, 2048),
            ([HealthStage.UsageTraces], 1, 2048),
            ([HealthStage.Space, HealthStage.Network], 2, 4096)
        ];
        (CleanupTier Tier, long Bytes, bool Selected)[] rows =
        [
            (CleanupTier.Safe, 2048, false),
            (CleanupTier.Caution, 1024, false),
            (CleanupTier.OptIn, 4096, true),
            (CleanupTier.Safe, 0, false)
        ];
        var casesInput = new JsonArray();
        var casesOutput = new JsonArray();
        foreach ((HealthStage[] stages, int cards, long bytes) in requestCases)
        {
            var request = new HealthCleanupRequest(stages, cards, bytes);
            CleanupCandidate[] candidates = rows.Select(row => Candidate(row.Tier, row.Bytes, row.Selected)).ToArray();
            int ticked = HealthCleanupSelection.Apply(request, candidates);
            casesInput.Add(new JsonObject
            {
                ["request"] = new JsonObject
                {
                    ["stages"] = CleanupGoldenSupport.StringArray(stages.Select(stage => stage.ToString())),
                    ["cards"] = cards,
                    ["bytes"] = bytes
                },
                ["rows"] = new JsonArray(rows.Select(row => (JsonNode)new JsonObject
                {
                    ["tier"] = row.Tier.ToString(),
                    ["bytes"] = row.Bytes,
                    ["isSelected"] = row.Selected
                }).ToArray())
            });
            casesOutput.Add(new JsonObject
            {
                ["ticked"] = ticked,
                ["selected"] = new JsonArray(candidates.Select(row => (JsonNode)row.IsSelected).ToArray()),
                ["includes"] = new JsonArray(candidates.Select(row =>
                    (JsonNode)HealthCleanupSelection.Includes(request, row)).ToArray())
            });
        }
        var selectionVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "apply-selection",
            ["input"] = new JsonObject
            {
                ["rows"] = new JsonArray(rows.Select(row => (JsonNode)new JsonObject
                {
                    ["tier"] = row.Tier.ToString(),
                    ["bytes"] = row.Bytes,
                    ["isSelected"] = row.Selected
                }).ToArray()),
                ["cases"] = casesInput
            },
            ["expected"] = new JsonObject { ["results"] = casesOutput },
            ["source"] = "CleanupLogicTests.Health_request_and_selection_match_oracle"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "cleanup-health.json",
            CleanupGoldenSupport.Serialize(new JsonArray(requestVector, selectionVector)));
    }

    private static CleanupCandidate Candidate(CleanupTier tier, long bytes, bool selected) => new()
    {
        Rule = new CleanupRule
        {
            Id = "test.row",
            Category = "Test",
            Application = "Test",
            Name = "Test row",
            Description = "Test",
            SafetyNote = "Test",
            RebuildImpact = "Test",
            Tier = tier
        },
        Bytes = bytes,
        IsSelected = selected
    };
}
