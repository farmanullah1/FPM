// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-02: override and loader-rejection golden vectors (third behaviour file).
/// </summary>
public sealed partial class RuleGoldenVectorExporterTests
{
    [Fact]
    public void RuleEngine_override_and_loader_vectors_match_committed_golden_file()
        => ExportOrCompare("engine-overrides-loader.json", BuildOverrideLoaderVectors());

    private static string BuildOverrideLoaderVectors()
    {
        var vectors = new JsonArray();

        // 10. Override: disable rule and move threshold
        vectors.Add(OverrideVector(
            "override-disable-move-threshold-without-touching-file",
            MemoryRule,
            """{ "rules": [ { "id": "memory.high-sustained", "thresholds": { "ram.used.pct": 95 } } ] }""",
            nameof(RuleGoldenTests.Overrides_disable_rule_move_threshold_without_touching_file)));

        // 11. Override: bad override ignored with visible warning
        vectors.Add(OverrideVector(
            "override-bad-override-ignored-with-visible-warning",
            MemoryRule,
            """{ "rules": [ { "id": "no.such.rule", "enabled": false } ] }""",
            nameof(RuleGoldenTests.Overrides_bad_override_ignored_with_visible_warning)));

        // 12. Loader: unknown fact rejected
        vectors.Add(LoaderVector(
            "loader-unknown-fact-rejected",
            MemoryRule.Replace("ram.used.pct", "ram.made.up", StringComparison.Ordinal),
            "no FPM code produces",
            nameof(RuleGoldenTests.Loader_unknown_fact_rejected)));

        // 13. Loader: ordering text fact rejected
        vectors.Add(LoaderVector(
            "loader-ordering-text-fact-rejected",
            MemoryRule.Replace(
                "\"fact\": \"ram.used.pct\", \"op\": \">=\", \"value\": 85",
                "\"fact\": \"battery.charging\", \"op\": \">\", \"value\": true",
                StringComparison.Ordinal),
            "ordering only works on numbers",
            nameof(RuleGoldenTests.Loader_ordering_text_fact_rejected)));

        // 14. Loader: unknown property rejected
        vectors.Add(LoaderVector(
            "loader-unknown-property-rejected-instead-of-ignored",
            MemoryRule.Replace(
                "\"cooldownSeconds\": 60,",
                "\"cooldownSeconds\": 60, \"automaticallyDelete\": true,",
                StringComparison.Ordinal),
            "unknown property",
            nameof(RuleGoldenTests.Loader_unknown_property_rejected_instead_of_ignored)));

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject OverrideVector(
        string name, string shippedJson, string overridesJson, string source)
    {
        var shipped = RuleFileLoader.Parse(shippedJson);
        var changed = RuleOverrides.Apply(shipped, overridesJson, out var warnings);

        var rulesArray = new JsonArray();
        foreach (var rule in changed.Rules)
        {
            rulesArray.Add(new JsonObject
            {
                ["id"] = rule.Id,
                ["enabled"] = rule.Enabled,
                ["forSeconds"] = rule.ForSeconds,
                ["cooldownSeconds"] = rule.CooldownSeconds,
                ["when"] = WhenObject(rule.When),
            });
        }

        var warningsArray = new JsonArray();
        foreach (var warning in warnings)
        {
            warningsArray.Add(warning);
        }

        return Vector(
            name,
            new JsonObject
            {
                ["operation"] = "apply",
                ["shipped"] = JsonNode.Parse(shippedJson)!,
                ["overrides"] = JsonNode.Parse(overridesJson)!,
            },
            new JsonObject { ["rules"] = rulesArray, ["warnings"] = warningsArray },
            source);
    }

    private static JsonObject LoaderVector(
        string name, string json, string errorSubstring, string source)
    {
        RuleFileException? error = null;
        try
        {
            RuleFileLoader.Parse(json);
        }
        catch (RuleFileException ex)
        {
            error = ex;
        }

        return Vector(
            name,
            new JsonObject { ["operation"] = "parse", ["json"] = json },
            new JsonObject
            {
                ["error"] = error?.Message ?? "no error thrown",
                ["errorContains"] = error != null && error.Message.Contains(errorSubstring, StringComparison.Ordinal),
            },
            source);
    }

    private static JsonObject WhenObject(RuleExpression when)
    {
        if (when.IsAll)
        {
            return new JsonObject { ["all"] = ConditionsArray(when.All) };
        }
        return new JsonObject { ["any"] = ConditionsArray(when.Any) };
    }

    private static JsonArray ConditionsArray(IReadOnlyList<RuleCondition> conditions)
    {
        var array = new JsonArray();
        foreach (var c in conditions)
        {
            array.Add(new JsonObject
            {
                ["fact"] = c.Fact,
                ["op"] = OperatorSymbol(c.Operator),
                ["value"] = FactValueToJson(c.Value),
                ["hysteresis"] = c.Hysteresis,
            });
        }
        return array;
    }

    private static string OperatorSymbol(RuleOperator op) => op switch
    {
        RuleOperator.Greater => ">",
        RuleOperator.GreaterOrEqual => ">=",
        RuleOperator.Less => "<",
        RuleOperator.LessOrEqual => "<=",
        RuleOperator.Equal => "==",
        _ => "!=",
    };
}
