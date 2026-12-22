// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-02: matcher and disabled-rule golden vectors (second behaviour file).
/// </summary>
public sealed partial class RuleGoldenVectorExporterTests
{
    [Fact]
    public void RuleEngine_matcher_vectors_match_committed_golden_file()
        => ExportOrCompare("engine-matchers.json", BuildMatcherVectors());

    private static string BuildMatcherVectors()
    {
        var vectors = new JsonArray();

        // 6. Any rule: fired on one condition (battery.charging == false)
        vectors.Add(EngineSequenceVector(
            "engine-any-rule-fired-on-one-condition",
            AnyRule,
            [(Facts(("battery.pct", FactValue.FromNumber(35)), ("battery.charging", FactValue.FromFlag(false))), T0)],
            nameof(RuleGoldenTests.Engine_any_rule_fired_on_one_condition)));

        // 7. Any rule: not matched when all conditions false
        vectors.Add(EngineSequenceVector(
            "engine-any-rule-not-matched-when-all-false",
            AnyRule,
            [(Facts(("battery.pct", FactValue.FromNumber(80)), ("battery.charging", FactValue.FromFlag(true))), T0.AddSeconds(1))],
            nameof(RuleGoldenTests.Engine_any_rule_not_matched_when_all_false)));

        // 8. Any rule: unavailable when a needed fact is missing
        vectors.Add(EngineSequenceVector(
            "engine-any-rule-unavailable-when-fact-missing",
            AnyRule,
            [(Facts(("battery.pct", FactValue.FromNumber(80))), T0.AddSeconds(2))],
            nameof(RuleGoldenTests.Engine_any_rule_unavailable_when_fact_missing)));

        // 9. Disabled rule: never fires
        vectors.Add(EngineSequenceVector(
            "engine-disabled-rule-never-fires",
            DisabledRule,
            [(Facts(("disk.system.free.pct", FactValue.FromNumber(2))), T0)],
            nameof(RuleGoldenTests.Engine_disabled_rule_never_fires)));

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }
}
