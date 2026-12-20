// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Rules;

/// <summary>Where a rule speaks. Mirrors the <c>scope</c> enum in <c>rules.schema.json</c>.</summary>
public enum RuleScope
{
    Home,
    Health,
    Process,
    Storage,
    Startup,
    Memory,
    Cleaner,
    Audio,
    Debloat,
    Toolbar,
    Downloads,
    Documents,
}

public enum RuleSeverity
{
    Info,
    Warning,
    Critical,
}

public enum RuleOperator
{
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
}

/// <summary>
/// What FPM may offer when a rule fires. <see cref="None"/> is an observation only; no value here
/// performs an action on its own (law L17: rules advise, SafetyGuard still has the final veto).
/// </summary>
public enum RuleSuggestedAction
{
    None,
    OpenPage,
    ReviewPlan,
    EndProcess,
    DisableStartup,
    Boost,
}

/// <summary>
/// An opt-in audio action a rule may request when it fires. The rule still needs
/// <see cref="Rule.ActsAutomatically"/> true and Audio Guard enabled for the action to run (L16, L17).
/// </summary>
public enum RuleAudioAction
{
    None,
    MuteSpeaker,
    UnmuteSpeaker,
    Notify,
    CapSpeaker,
}

/// <summary>One comparison against one fact.</summary>
public sealed record RuleCondition(
    string Fact,
    RuleOperator Operator,
    FactValue Value,
    double Hysteresis);

/// <summary>
/// The condition tree. Exactly one side is used per rule: <see cref="All"/> when every condition
/// must hold, <see cref="Any"/> when one is enough.
/// </summary>
public sealed record RuleExpression(
    IReadOnlyList<RuleCondition> All,
    IReadOnlyList<RuleCondition> Any)
{
    public bool IsAll => All.Count > 0;

    public IReadOnlyList<RuleCondition> Conditions => IsAll ? All : Any;
}

/// <summary>
/// One declarative rule. <paramref name="ForSeconds"/> requires the condition to hold continuously
/// before firing; <paramref name="CooldownSeconds"/> keeps a fired rule quiet afterwards.
/// </summary>
public sealed record Rule(
    string Id,
    RuleScope Scope,
    RuleSeverity Severity,
    bool Enabled,
    int ForSeconds,
    int CooldownSeconds,
    RuleExpression When,
    string Explain,
    RuleSuggestedAction SuggestedAction,
    bool ActsAutomatically,
    RuleAudioAction AudioAction = RuleAudioAction.None);

/// <summary>A parsed rule file. <see cref="SchemaVersion"/> is checked by the loader.</summary>
public sealed record RuleDocument(int SchemaVersion, IReadOnlyList<Rule> Rules);

/// <summary>One fact as it was seen by the evaluation, for the "Why did this fire?" view.</summary>
public sealed record RuleEvidence(string Fact, string Operator, FactValue Threshold, FactValue? Actual, double Hysteresis)
{
    /// <summary>E.g. <c>ram.used.pct &gt;= 85 (measured 87.5)</c>.</summary>
    public string Describe() =>
        Actual is { } actual
            ? $"{Fact} {Operator} {Threshold} (measured {actual})"
            : $"{Fact} {Operator} {Threshold} (Unavailable)";
}

public enum RuleEvaluationStatus
{
    /// <summary>The rule fired and is now in cooldown.</summary>
    Fired,

    /// <summary>Disabled by the file or an override.</summary>
    Disabled,

    /// <summary>The condition does not hold.</summary>
    NotMatched,

    /// <summary>The condition holds but has not held long enough yet.</summary>
    Holding,

    /// <summary>The condition holds but the rule fired recently.</summary>
    Cooldown,

    /// <summary>A fact the rule needs was not supplied; the rule cannot answer honestly.</summary>
    Unavailable,
}

/// <summary>What one evaluation of one rule decided, with the facts behind it.</summary>
public sealed record RuleOutcome(
    Rule Rule,
    RuleEvaluationStatus Status,
    string Reason,
    IReadOnlyList<RuleEvidence> Evidence)
{
    public bool Fired => Status == RuleEvaluationStatus.Fired;

    public string RuleLabel => $"Rule: {Rule.Id}";
}
