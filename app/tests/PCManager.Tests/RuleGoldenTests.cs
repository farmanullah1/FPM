// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-02: tests that prove the C# oracle behaviour shared with the
/// <c>fpm-rules</c> golden vectors (engine evaluation, overrides, loader rejection).
/// </summary>
public sealed class RuleGoldenTests
{
    private static readonly DateTimeOffset T0 = new(2026, 12, 11, 9, 0, 0, TimeSpan.Zero);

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
    public void Engine_memory_high_sustained_fires_immediately()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        var facts = Facts(("ram.used.pct", FactValue.FromNumber(90)));
        var outcome = Assert.Single(engine.Evaluate(facts, T0));
        Assert.Equal(RuleEvaluationStatus.Fired, outcome.Status);
    }

    [Fact]
    public void Engine_memory_high_sustained_cooldown_then_fires_again()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        var facts = Facts(("ram.used.pct", FactValue.FromNumber(95)));

        Assert.Equal(RuleEvaluationStatus.Fired, Assert.Single(engine.Evaluate(facts, T0)).Status);
        Assert.Equal(RuleEvaluationStatus.Cooldown, Assert.Single(engine.Evaluate(facts, T0.AddSeconds(10))).Status);
        Assert.Equal(RuleEvaluationStatus.Fired, Assert.Single(engine.Evaluate(facts, T0.AddSeconds(100))).Status);
    }

    [Fact]
    public void Engine_hysteresis_fired_below_threshold_after_previous_fire()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        Assert.Equal(RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(86))), T0)).Status);
        // After cooldown (60s), 82% is below threshold 85 but above release point 80: still fires
        Assert.Equal(RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(82))), T0.AddSeconds(100))).Status);
    }

    [Fact]
    public void Engine_hysteresis_not_matched_below_release_point()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        Assert.Equal(RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(86))), T0)).Status);
        // After cooldown, 79% is below release point 80: not matched
        Assert.Equal(RuleEvaluationStatus.NotMatched,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(79))), T0.AddSeconds(100))).Status);
    }

    [Fact]
    public void Engine_any_rule_fired_on_one_condition()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(AnyRule).Rules);
        var facts = Facts(("battery.pct", FactValue.FromNumber(35)), ("battery.charging", FactValue.FromFlag(false)));
        var outcome = Assert.Single(engine.Evaluate(facts, T0));
        Assert.Equal(RuleEvaluationStatus.Fired, outcome.Status);
    }

    [Fact]
    public void Engine_any_rule_not_matched_when_all_false()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(AnyRule).Rules);
        var facts = Facts(("battery.pct", FactValue.FromNumber(80)), ("battery.charging", FactValue.FromFlag(true)));
        var outcome = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(1)));
        Assert.Equal(RuleEvaluationStatus.NotMatched, outcome.Status);
    }

    [Fact]
    public void Engine_any_rule_unavailable_when_fact_missing()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(AnyRule).Rules);
        var facts = Facts(("battery.pct", FactValue.FromNumber(80)));
        var outcome = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(2)));
        Assert.Equal(RuleEvaluationStatus.Unavailable, outcome.Status);
    }

    [Fact]
    public void Engine_disabled_rule_never_fires()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(DisabledRule).Rules);
        var facts = Facts(("disk.system.free.pct", FactValue.FromNumber(2)));
        var outcome = Assert.Single(engine.Evaluate(facts, T0));
        Assert.Equal(RuleEvaluationStatus.Disabled, outcome.Status);
        Assert.False(outcome.Fired);
    }

    [Fact]
    public void Overrides_disable_rule_move_threshold_without_touching_file()
    {
        var shipped = RuleFileLoader.Parse(MemoryRule);
        var changed = RuleOverrides.Apply(
            shipped,
            """{ "rules": [ { "id": "memory.high-sustained", "thresholds": { "ram.used.pct": 95 } } ] }""",
            out var warnings);
        Assert.Empty(warnings);
        Assert.Equal(95, changed.Rules[0].When.Conditions[0].Value.Number);
        Assert.Equal(85, shipped.Rules[0].When.Conditions[0].Value.Number);
    }

    [Fact]
    public void Overrides_bad_override_ignored_with_visible_warning()
    {
        var shipped = RuleFileLoader.Parse(MemoryRule);
        var unchanged = RuleOverrides.Apply(
            shipped,
            """{ "rules": [ { "id": "no.such.rule", "enabled": false } ] }""",
            out var warnings);
        Assert.Single(warnings);
        Assert.Contains("no rule is named", warnings[0], StringComparison.Ordinal);
        Assert.True(unchanged.Rules[0].Enabled);
    }

    [Fact]
    public void Loader_unknown_fact_rejected()
    {
        var json = MemoryRule.Replace("ram.used.pct", "ram.made.up", StringComparison.Ordinal);
        var error = Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
        Assert.Contains("no FPM code produces", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void Loader_ordering_text_fact_rejected()
    {
        var json = MemoryRule.Replace(
            "\"fact\": \"ram.used.pct\", \"op\": \">=\", \"value\": 85",
            "\"fact\": \"battery.charging\", \"op\": \">\", \"value\": true",
            StringComparison.Ordinal);
        var error = Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
        Assert.Contains("ordering only works on numbers", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void Loader_unknown_property_rejected_instead_of_ignored()
    {
        var json = MemoryRule.Replace(
            "\"cooldownSeconds\": 60,",
            "\"cooldownSeconds\": 60, \"automaticallyDelete\": true,",
            StringComparison.Ordinal);
        var error = Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
        Assert.Contains("unknown property", error.Message, StringComparison.Ordinal);
    }

    private static Dictionary<string, FactValue> Facts(params (string Name, FactValue Value)[] pairs) =>
        pairs.ToDictionary(p => p.Name, p => p.Value, StringComparer.Ordinal);
}
