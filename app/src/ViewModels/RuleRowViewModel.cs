// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Rules;

namespace PCManager.ViewModels;

/// <summary>
/// One row of the Rules page (card V9-05). The row knows the shipped value and the current value, so
/// "changed" is a comparison rather than a flag that can drift.
/// </summary>
public sealed partial class RuleRowViewModel : ObservableObject
{
    private readonly Action _changed;

    public RuleRowViewModel(Rule rule, Rule shipped, Action changed)
    {
        ArgumentNullException.ThrowIfNull(rule);
        ArgumentNullException.ThrowIfNull(shipped);
        _changed = changed ?? throw new ArgumentNullException(nameof(changed));

        Rule = rule;
        ShippedEnabled = shipped.Enabled;

        RuleCondition? numeric = rule.When.Conditions.Count == 1 &&
                                 rule.When.Conditions[0].Value.Kind == FactKind.Number
            ? rule.When.Conditions[0]
            : null;

        HasThreshold = numeric is not null;
        ThresholdFact = numeric?.Fact ?? string.Empty;
        ShippedThreshold = numeric?.Value.Number ?? 0;
        ThresholdValue = ShippedThreshold;

        _enabled = rule.Enabled;
        _thresholdText = HasThreshold
            ? ShippedThreshold.ToString("0.##", CultureInfo.InvariantCulture)
            : string.Empty;
    }

    public Rule Rule { get; }

    public string Id => Rule.Id;

    public string ScopeText => Rule.Scope.ToString();

    public string SeverityText => Rule.Severity.ToString();

    /// <summary>"Memory · Warning" — the list is ordered by scope, so each row names its own.</summary>
    public string ScopeAndSeverity => $"{ScopeText} · {SeverityText}";

    public string Explain => Rule.Explain;

    public bool ShippedEnabled { get; }

    public bool HasThreshold { get; }

    public string ThresholdFact { get; }

    public double ShippedThreshold { get; }

    public double ThresholdValue { get; private set; }

    public bool IsChanged => Enabled != ShippedEnabled ||
                             (HasThreshold && !ThresholdValue.Equals(ShippedThreshold));

    /// <summary>The condition in words, e.g. <c>ram.used.pct &gt;= 85</c>.</summary>
    public string ConditionText => string.Join(
        " and ",
        Rule.When.Conditions.Select(condition =>
            $"{condition.Fact} {OperatorText(condition.Operator)} {condition.Value}"));

    [ObservableProperty]
    private bool _enabled;

    [ObservableProperty]
    private string _thresholdText;

    [ObservableProperty]
    private string _resultText = string.Empty;

    [ObservableProperty]
    private string _thresholdError = string.Empty;

    partial void OnEnabledChanged(bool value)
    {
        OnPropertyChanged(nameof(IsChanged));
        _changed();
    }

    partial void OnThresholdTextChanged(string value)
    {
        if (!HasThreshold)
        {
            return;
        }

        if (!double.TryParse(value, NumberStyles.Float, CultureInfo.InvariantCulture, out double parsed) ||
            parsed < 0)
        {
            ThresholdError = "Enter a number, zero or more.";
            return;
        }

        ThresholdError = string.Empty;
        ThresholdValue = parsed;
        OnPropertyChanged(nameof(IsChanged));
        _changed();
    }

    private static string OperatorText(RuleOperator value) => value switch
    {
        RuleOperator.Greater => ">",
        RuleOperator.GreaterOrEqual => ">=",
        RuleOperator.Less => "<",
        RuleOperator.LessOrEqual => "<=",
        RuleOperator.Equal => "==",
        _ => "!=",
    };
}
