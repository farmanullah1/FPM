// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-02: emits the rule engine golden vectors from the C# oracle and fails when a
/// committed file in <c>contracts/golden/fpm-rules/</c> differs. Set <c>FPM_EXPORT_GOLDEN=1</c>
/// to regenerate the files. The vectors are split over three behaviour files so each stays
/// under the 400-line limit: sequences, matchers, overrides and loader rejections.
/// </summary>
public sealed partial class RuleGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly DateTimeOffset T0 = new(2026, 12, 11, 9, 0, 0, TimeSpan.Zero);
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    private const string MemoryRule = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "memory.high-sustained",
              "scope": "memory",
              "severity": "warning",
              "enabled": true,
              "forSeconds": 0,
              "cooldownSeconds": 60,
              "when": { "all": [ { "fact": "ram.used.pct", "op": ">=", "value": 85, "hysteresis": 5 } ] },
              "explain": "Memory use has stayed at or above 85% for 5 minutes.",
              "suggestedAction": "open-page"
            }
          ]
        }
        """;

    private const string AnyRule = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "toolbar.unplugged-low",
              "scope": "toolbar",
              "severity": "info",
              "enabled": true,
              "when": {
                "any": [
                  { "fact": "battery.pct", "op": "<=", "value": 20 },
                  { "fact": "battery.charging", "op": "==", "value": false }
                ]
              },
              "explain": "Battery is low or the PC is not charging."
            }
          ]
        }
        """;

    private const string DisabledRule = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "storage.off",
              "scope": "storage",
              "severity": "warning",
              "enabled": false,
              "when": { "all": [ { "fact": "disk.system.free.pct", "op": "<=", "value": 10 } ] },
              "explain": "The system drive is nearly full."
            }
          ]
        }
        """;

    [Fact]
    public void RuleEngine_sequence_vectors_match_committed_golden_file()
        => ExportOrCompare("engine-sequences.json", BuildSequenceVectors());

    private static string BuildSequenceVectors()
    {
        var vectors = new JsonArray();

        // 1. Fires immediately at T0 (forSeconds=0)
        vectors.Add(EngineSequenceVector(
            "engine-memory-high-sustained-fires-immediately",
            MemoryRule,
            [(Facts(("ram.used.pct", FactValue.FromNumber(90))), T0)],
            nameof(RuleGoldenTests.Engine_memory_high_sustained_fires_immediately)));

        // 2. Cooldown: Fired, Cooldown, Fired again (same engine, forSeconds=0, cooldownSeconds=60)
        vectors.Add(EngineSequenceVector(
            "engine-memory-high-sustained-cooldown-then-fires-again",
            MemoryRule,
            [
                (Facts(("ram.used.pct", FactValue.FromNumber(95))), T0),
                (Facts(("ram.used.pct", FactValue.FromNumber(95))), T0.AddSeconds(10)),
                (Facts(("ram.used.pct", FactValue.FromNumber(95))), T0.AddSeconds(100)),
            ],
            nameof(RuleGoldenTests.Engine_memory_high_sustained_cooldown_then_fires_again)));

        // 4. Hysteresis: Fired at 86, then Fired at 82 (below 85 but above 80 due to hysteresis), after cooldown
        vectors.Add(EngineSequenceVector(
            "engine-hysteresis-fired-below-threshold-after-previous-fire",
            MemoryRule,
            [
                (Facts(("ram.used.pct", FactValue.FromNumber(86))), T0),
                (Facts(("ram.used.pct", FactValue.FromNumber(82))), T0.AddSeconds(100)),
            ],
            nameof(RuleGoldenTests.Engine_hysteresis_fired_below_threshold_after_previous_fire)));

        // 5. Hysteresis: Fired at 86, then NotMatched at 79 (below 85 - 5 = 80), after cooldown
        vectors.Add(EngineSequenceVector(
            "engine-hysteresis-not-matched-below-release-point",
            MemoryRule,
            [
                (Facts(("ram.used.pct", FactValue.FromNumber(86))), T0),
                (Facts(("ram.used.pct", FactValue.FromNumber(79))), T0.AddSeconds(100)),
            ],
            nameof(RuleGoldenTests.Engine_hysteresis_not_matched_below_release_point)));

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static void ExportOrCompare(string fileName, string generated)
    {
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-rules", fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }

        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private static JsonObject EngineSequenceVector(
        string name, string ruleJson, List<(Dictionary<string, FactValue> Facts, DateTimeOffset Now)> evaluations, string source)
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(ruleJson).Rules);

        var parsedRule = JsonNode.Parse(ruleJson)!;
        var ruleNode = parsedRule["rules"]!.AsArray()[0]!;

        var evalArray = new JsonArray();

        foreach (var (facts, now) in evaluations)
        {
            evalArray.Add(new JsonObject
            {
                ["facts"] = FactsObject(facts),
                ["now"] = now.ToUnixTimeSeconds(),
            });
        }

        var outcomeArray = EvaluateOutcomes(engine, evaluations);

        return Vector(
            name,
            new JsonObject
            {
                ["operation"] = "evaluate-sequence",
                ["rule"] = ruleNode.DeepClone(),
                ["evaluations"] = evalArray,
            },
            new JsonObject { ["outcomes"] = outcomeArray },
            source);
    }

    private static JsonArray EvaluateOutcomes(
        RuleEngine engine, List<(Dictionary<string, FactValue> Facts, DateTimeOffset Now)> evaluations)
    {
        var outcomeArray = new JsonArray();
        foreach (var (facts, now) in evaluations)
        {
            foreach (var outcome in engine.Evaluate(facts, now))
            {
                outcomeArray.Add(new JsonObject
                {
                    ["ruleId"] = outcome.Rule.Id,
                    ["status"] = outcome.Status.ToString(),
                    ["reason"] = outcome.Reason,
                    ["evidence"] = EvidenceArray(outcome.Evidence),
                });
            }
        }
        return outcomeArray;
    }

    private static JsonArray EvidenceArray(IReadOnlyList<RuleEvidence> evidence)
    {
        var array = new JsonArray();
        foreach (var e in evidence)
        {
            array.Add(new JsonObject
            {
                ["fact"] = e.Fact,
                ["operator"] = e.Operator,
                ["threshold"] = FactValueToJson(e.Threshold),
                ["actual"] = e.Actual is { } actual ? FactValueToJson(actual) : null,
                ["hysteresis"] = e.Hysteresis,
            });
        }
        return array;
    }

    private static JsonObject FactsObject(Dictionary<string, FactValue> facts)
    {
        var obj = new JsonObject();
        foreach (var (key, value) in facts)
        {
            obj[key] = FactValueToJson(value);
        }
        return obj;
    }

    private static JsonNode FactValueToJson(FactValue value) => value.Kind switch
    {
        FactKind.Number => (double)value.Number,
        FactKind.Text => value.Text ?? string.Empty,
        _ => value.Flag,
    };

    private static Dictionary<string, FactValue> Facts(params (string Name, FactValue Value)[] pairs) =>
        pairs.ToDictionary(p => p.Name, p => p.Value, StringComparer.Ordinal);

    private static JsonObject Vector(string name, JsonObject input, JsonObject expected, string source) =>
        new()
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = source,
        };

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string ContractsGoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
