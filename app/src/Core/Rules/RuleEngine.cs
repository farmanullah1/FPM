// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Rules;

/// <summary>
/// Evaluates rule files against fact snapshots. It holds only the bookkeeping rules need —
/// hysteresis latches, how long a condition has held, and when a rule last fired — and performs no
/// I/O, so a test can drive it with synthetic facts and the same inputs always decide the same way.
/// A rule can never widen a SafetyGuard limit: outcomes carry facts and advice only (law L17).
/// </summary>
public sealed class RuleEngine
{
    private readonly IReadOnlyList<Rule> _rules;
    private readonly Dictionary<string, RuleState> _states = new(StringComparer.Ordinal);

    public RuleEngine(IEnumerable<Rule> rules)
    {
        _rules = rules?.ToArray() ?? throw new ArgumentNullException(nameof(rules));
    }

    public IReadOnlyList<Rule> Rules => _rules;

    /// <summary>Evaluates every rule and returns one outcome each, fired or not, in file order.</summary>
    public IReadOnlyList<RuleOutcome> Evaluate(
        IReadOnlyDictionary<string, FactValue> facts,
        DateTimeOffset now)
    {
        ArgumentNullException.ThrowIfNull(facts);

        var outcomes = new List<RuleOutcome>(_rules.Count);

        foreach (Rule rule in _rules)
        {
            outcomes.Add(EvaluateRule(rule, facts, now));
        }

        return outcomes;
    }

    /// <summary>Forgets every latch, hold and cooldown (the Rules page's reset).</summary>
    public void Reset() => _states.Clear();

    private RuleOutcome EvaluateRule(Rule rule, IReadOnlyDictionary<string, FactValue> facts, DateTimeOffset now)
    {
        RuleState state = GetState(rule);
        IReadOnlyList<RuleCondition> conditions = rule.When.Conditions;
        var evidence = new List<RuleEvidence>(conditions.Count);
        bool[] satisfied = new bool[conditions.Count];
        FactValue?[] actuals = new FactValue?[conditions.Count];
        bool missing = false;

        for (int i = 0; i < conditions.Count; i++)
        {
            RuleCondition condition = conditions[i];
            satisfied[i] = RuleConditionMatcher.IsSatisfied(condition, facts, state.Latched[i], out FactValue? actual);
            actuals[i] = actual;
            missing |= actual is null;
        }

        for (int i = 0; i < conditions.Count; i++)
        {
            evidence.Add(new RuleEvidence(
                conditions[i].Fact,
                RuleConditionMatcher.Symbol(conditions[i].Operator),
                conditions[i].Value,
                actuals[i],
                conditions[i].Hysteresis));
        }

        if (!rule.Enabled)
        {
            return new RuleOutcome(rule, RuleEvaluationStatus.Disabled, "Disabled by the rule file or an override.", evidence);
        }

        bool matched = rule.When.IsAll ? satisfied.All(v => v) : satisfied.Any(v => v);

        if (missing && (rule.When.IsAll || !matched))
        {
            return new RuleOutcome(
                rule,
                RuleEvaluationStatus.Unavailable,
                "A fact this rule needs was not measured, so it cannot answer.",
                evidence);
        }

        // Hysteresis state follows the facts that were actually measured.
        for (int i = 0; i < conditions.Count; i++)
        {
            if (actuals[i] is not null)
            {
                state.Latched[i] = satisfied[i];
            }
        }

        if (!matched)
        {
            state.HeldSince = null;
            return new RuleOutcome(rule, RuleEvaluationStatus.NotMatched, "Condition is not met.", evidence);
        }

        if (rule.ForSeconds > 0)
        {
            state.HeldSince ??= now;

            if ((now - state.HeldSince.Value).TotalSeconds < rule.ForSeconds)
            {
                return new RuleOutcome(
                    rule,
                    RuleEvaluationStatus.Holding,
                    $"Condition has held for less than {rule.ForSeconds} s.",
                    evidence);
            }
        }

        if (state.LastFired is { } last && rule.CooldownSeconds > 0 &&
            (now - last).TotalSeconds < rule.CooldownSeconds)
        {
            return new RuleOutcome(
                rule,
                RuleEvaluationStatus.Cooldown,
                $"Fired {Describe(now - last)} ago; cooldown is {rule.CooldownSeconds} s.",
                evidence);
        }

        state.LastFired = now;
        return new RuleOutcome(rule, RuleEvaluationStatus.Fired, rule.Explain, evidence);
    }

    private static string Describe(TimeSpan span) => span.TotalMinutes >= 1
        ? $"{span.TotalMinutes:0} min"
        : $"{span.TotalSeconds:0} s";

    private RuleState GetState(Rule rule)
    {
        if (!_states.TryGetValue(rule.Id, out RuleState? state) ||
            state.Latched.Length != rule.When.Conditions.Count)
        {
            state = new RuleState(rule.When.Conditions.Count);
            _states[rule.Id] = state;
        }

        return state;
    }

    private sealed class RuleState(int conditionCount)
    {
        public bool[] Latched { get; } = new bool[conditionCount];

        public DateTimeOffset? HeldSince { get; set; }

        public DateTimeOffset? LastFired { get; set; }
    }
}
