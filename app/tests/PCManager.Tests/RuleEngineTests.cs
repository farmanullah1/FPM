// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

public sealed class RuleEngineTests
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
              "forSeconds": 300,
              "cooldownSeconds": 3600,
              "when": { "all": [ { "fact": "ram.used.pct", "op": ">=", "value": 85, "hysteresis": 5 } ] },
              "explain": "Memory use has stayed at or above 85% for 5 minutes.",
              "suggestedAction": "open-page"
            }
          ]
        }
        """;

    [Fact]
    public void The_shipped_starter_file_parses_and_every_fact_exists_in_code()
    {
        RuleDocument document = RuleFileLoader.Parse(File.ReadAllText(StarterPath()));

        Assert.Equal(1, document.SchemaVersion);
        Assert.Equal(14, document.Rules.Count);
        Assert.All(document.Rules, rule =>
            Assert.All(rule.When.Conditions, condition => Assert.True(RuleFactCatalog.Contains(condition.Fact))));

        // Every shipped rule must also evaluate end to end against a synthetic snapshot.
        var engine = new RuleEngine(document.Rules);
        IReadOnlyList<RuleOutcome> outcomes = engine.Evaluate(
            Facts(
                ("ram.used.pct", FactValue.FromNumber(92)),
                ("disk.system.free.pct", FactValue.FromNumber(4)),
                ("startup.enabled.count", FactValue.FromNumber(22)),
                ("proc.path.in_temp_or_appdata", FactValue.FromFlag(true)),
                ("proc.signature.valid", FactValue.FromFlag(false)),
                ("battery.pct", FactValue.FromNumber(12)),
                ("battery.charging", FactValue.FromFlag(false)),
                ("downloads.bandwidth.bps", FactValue.FromNumber(20_000_000)),
                ("audio.earphones.connected", FactValue.FromFlag(true)),
                ("audio.bluetooth.default", FactValue.FromFlag(true)),
                ("audio.battery.earphones.pct", FactValue.FromNumber(10)),
                ("audio.pcsaver.active", FactValue.FromFlag(true)),
                ("audio.lid.closed", FactValue.FromFlag(true)),
                ("audio.session.locked", FactValue.FromFlag(true)),
                ("audio.quiet.hours.active", FactValue.FromFlag(true)),
                ("audio.capture.sessions.count", FactValue.FromNumber(1))),
            T0);

        Assert.Equal(14, outcomes.Count);
        Assert.All(outcomes, outcome => Assert.NotEqual(RuleEvaluationStatus.Unavailable, outcome.Status));
        Assert.All(
            outcomes.Where(outcome =>
                outcome.Rule.Enabled &&
                outcome.Rule.ForSeconds == 0 &&
                outcome.Rule.Id != "audio.earphones-disconnected"),
            outcome => Assert.Equal(RuleEvaluationStatus.Fired, outcome.Status));
        Assert.All(
            outcomes.Where(outcome => !outcome.Rule.Enabled),
            outcome => Assert.Equal(RuleEvaluationStatus.Disabled, outcome.Status));
        Assert.Equal(
            RuleEvaluationStatus.Holding,
            outcomes.Single(outcome => outcome.Rule.Id == "memory.high-sustained").Status);

        IReadOnlyList<RuleOutcome> disconnected = engine.Evaluate(
            Facts(
                ("audio.earphones.connected", FactValue.FromFlag(false)),
                ("audio.bluetooth.default", FactValue.FromFlag(true)),
                ("audio.battery.earphones.pct", FactValue.FromNumber(80)),
                ("audio.pcsaver.active", FactValue.FromFlag(false)),
                ("audio.lid.closed", FactValue.FromFlag(false)),
                ("audio.session.locked", FactValue.FromFlag(false)),
                ("audio.quiet.hours.active", FactValue.FromFlag(false)),
                ("audio.capture.sessions.count", FactValue.FromNumber(0))),
            T0.AddSeconds(1));
        Assert.Equal(
            RuleEvaluationStatus.Fired,
            disconnected.Single(outcome => outcome.Rule.Id == "audio.earphones-disconnected").Status);
    }

    [Fact]
    public void A_rule_that_names_a_fact_no_code_produces_is_rejected()
    {
        string json = MemoryRule.Replace("ram.used.pct", "ram.made.up", StringComparison.Ordinal);

        RuleFileException error = Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
        Assert.Contains("no FPM code produces", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void Ordering_a_text_fact_is_rejected()
    {
        string json = MemoryRule.Replace(
            "\"fact\": \"ram.used.pct\", \"op\": \">=\", \"value\": 85",
            "\"fact\": \"battery.charging\", \"op\": \">\", \"value\": true",
            StringComparison.Ordinal);

        RuleFileException error = Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
        Assert.Contains("ordering only works on numbers", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void An_unknown_property_is_rejected_instead_of_ignored()
    {
        string json = MemoryRule.Replace(
            "\"cooldownSeconds\": 3600,",
            "\"cooldownSeconds\": 3600, \"automaticallyDelete\": true,",
            StringComparison.Ordinal);

        Assert.Throws<RuleFileException>(() => RuleFileLoader.Parse(json));
    }

    [Fact]
    public void A_long_condition_holds_then_fires_after_its_window()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        var facts = Facts(("ram.used.pct", FactValue.FromNumber(90)));

        RuleOutcome first = Assert.Single(engine.Evaluate(facts, T0));
        Assert.Equal(RuleEvaluationStatus.Holding, first.Status);

        RuleOutcome notYet = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(299)));
        Assert.Equal(RuleEvaluationStatus.Holding, notYet.Status);

        RuleOutcome fired = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(301)));
        Assert.Equal(RuleEvaluationStatus.Fired, fired.Status);
        Assert.Equal(RuleSuggestedAction.OpenPage, fired.Rule.SuggestedAction);
        Assert.Contains(fired.Evidence, e => e.Describe().Contains("measured 90", StringComparison.Ordinal));
    }

    [Fact]
    public void A_fired_rule_stays_quiet_for_its_cooldown_and_then_fires_again()
    {
        var engine = new RuleEngine(RuleFileLoader.Parse(MemoryRule).Rules);
        var facts = Facts(("ram.used.pct", FactValue.FromNumber(95)));

        Assert.Equal(RuleEvaluationStatus.Holding, Assert.Single(engine.Evaluate(facts, T0)).Status);
        Assert.Equal(RuleEvaluationStatus.Fired, Assert.Single(engine.Evaluate(facts, T0.AddSeconds(310))).Status);

        RuleOutcome cooling = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(600)));
        Assert.Equal(RuleEvaluationStatus.Cooldown, cooling.Status);

        RuleOutcome later = Assert.Single(engine.Evaluate(facts, T0.AddSeconds(4000)));
        Assert.Equal(RuleEvaluationStatus.Fired, later.Status);
    }

    [Fact]
    public void Hysteresis_keeps_a_rule_firing_just_below_its_threshold()
    {
        const string json = """
            {
              "schemaVersion": 1,
              "rules": [
                {
                  "id": "memory.band",
                  "scope": "memory",
                  "severity": "warning",
                  "enabled": true,
                  "when": { "all": [ { "fact": "ram.used.pct", "op": ">=", "value": 85, "hysteresis": 5 } ] },
                  "explain": "Memory is inside the hysteresis band."
                }
              ]
            }
            """;

        var engine = new RuleEngine(RuleFileLoader.Parse(json).Rules);

        Assert.Equal(RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(86))), T0)).Status);
        Assert.Equal(RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(82))), T0.AddSeconds(1))).Status);
        Assert.Equal(RuleEvaluationStatus.NotMatched,
            Assert.Single(engine.Evaluate(Facts(("ram.used.pct", FactValue.FromNumber(79))), T0.AddSeconds(2))).Status);
    }

    [Fact]
    public void An_any_rule_fires_on_one_condition_and_reports_a_missing_fact_honestly()
    {
        const string json = """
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

        var engine = new RuleEngine(RuleFileLoader.Parse(json).Rules);

        RuleOutcome fired = Assert.Single(engine.Evaluate(
            Facts(("battery.pct", FactValue.FromNumber(35)), ("battery.charging", FactValue.FromFlag(false))), T0));
        Assert.Equal(RuleEvaluationStatus.Fired, fired.Status);

        RuleOutcome quiet = Assert.Single(engine.Evaluate(
            Facts(("battery.pct", FactValue.FromNumber(80)), ("battery.charging", FactValue.FromFlag(true))),
            T0.AddSeconds(1)));
        Assert.Equal(RuleEvaluationStatus.NotMatched, quiet.Status);

        RuleOutcome unavailable = Assert.Single(engine.Evaluate(
            Facts(("battery.pct", FactValue.FromNumber(80))), T0.AddSeconds(2)));
        Assert.Equal(RuleEvaluationStatus.Unavailable, unavailable.Status);
        Assert.Contains(unavailable.Evidence, e => e.Describe().Contains("Unavailable", StringComparison.Ordinal));
    }

    [Fact]
    public void A_disabled_rule_reports_why_and_never_fires()
    {
        const string json = """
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

        var engine = new RuleEngine(RuleFileLoader.Parse(json).Rules);
        RuleOutcome outcome = Assert.Single(
            engine.Evaluate(Facts(("disk.system.free.pct", FactValue.FromNumber(2))), T0));

        Assert.Equal(RuleEvaluationStatus.Disabled, outcome.Status);
        Assert.False(outcome.Fired);
    }

    [Fact]
    public void Overrides_disable_a_rule_and_move_its_threshold_without_touching_the_file()
    {
        RuleDocument shipped = RuleFileLoader.Parse(MemoryRule);

        RuleDocument changed = RuleOverrides.Apply(
            shipped,
            """{ "rules": [ { "id": "memory.high-sustained", "thresholds": { "ram.used.pct": 95 } } ] }""",
            out IReadOnlyList<string> warnings);

        Assert.Empty(warnings);
        Assert.Equal(95, changed.Rules[0].When.Conditions[0].Value.Number);
        Assert.Equal(85, shipped.Rules[0].When.Conditions[0].Value.Number);
    }

    [Fact]
    public void A_bad_override_is_ignored_with_a_visible_warning()
    {
        RuleDocument shipped = RuleFileLoader.Parse(MemoryRule);

        RuleDocument unchanged = RuleOverrides.Apply(
            shipped,
            """{ "rules": [ { "id": "no.such.rule", "enabled": false } ] }""",
            out IReadOnlyList<string> warnings);

        Assert.Single(warnings);
        Assert.Contains("no rule is named", warnings[0], StringComparison.Ordinal);
        Assert.True(unchanged.Rules[0].Enabled);

        RuleDocument broken = RuleOverrides.Apply(shipped, "{ not json", out IReadOnlyList<string> jsonWarnings);
        Assert.Single(jsonWarnings);
        Assert.Contains("not valid JSON", jsonWarnings[0], StringComparison.Ordinal);
        Assert.True(broken.Rules[0].Enabled);
    }

    private static Dictionary<string, FactValue> Facts(params (string Name, FactValue Value)[] pairs) =>
        pairs.ToDictionary(p => p.Name, p => p.Value, StringComparer.Ordinal);

    private static string StarterPath()
    {
        DirectoryInfo? directory = new(AppContext.BaseDirectory);

        while (directory is not null &&
               !File.Exists(Path.Combine(directory.FullName, "app", "PCManager.sln")))
        {
            directory = directory.Parent;
        }

        string root = directory?.FullName
            ?? throw new DirectoryNotFoundException("Could not find the repository root.");

        return Path.Combine(root, "app", "src", "PCManager", "Assets", "rules", "starter.rules.json");
    }
}
