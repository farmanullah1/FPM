// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Rules;

/// <summary>
/// Compares one condition against a fact snapshot. Pure: the same facts plus the same latch always
/// decide the same way, and nothing here can delete, write or read the machine.
/// </summary>
public static class RuleConditionMatcher
{
    /// <summary>
    /// <paramref name="latched"/> is true when this condition held on the previous evaluation, which
    /// is what hysteresis needs: the rule releases only once the fact has moved back past the
    /// threshold by the stated margin, instead of flickering around it.
    /// </summary>
    public static bool IsSatisfied(
        RuleCondition condition,
        IReadOnlyDictionary<string, FactValue> facts,
        bool latched,
        out FactValue? actual)
    {
        actual = facts.TryGetValue(condition.Fact, out FactValue value) ? value : null;

        if (actual is not { } measured)
        {
            return false;
        }

        double threshold = condition.Value.Number;
        double margin = latched ? condition.Hysteresis : 0;

        return condition.Operator switch
        {
            RuleOperator.Greater => measured.Kind == FactKind.Number && measured.Number > threshold - margin,
            RuleOperator.GreaterOrEqual => measured.Kind == FactKind.Number && measured.Number >= threshold - margin,
            RuleOperator.Less => measured.Kind == FactKind.Number && measured.Number < threshold + margin,
            RuleOperator.LessOrEqual => measured.Kind == FactKind.Number && measured.Number <= threshold + margin,
            RuleOperator.Equal => measured.Equals(condition.Value),
            RuleOperator.NotEqual => !measured.Equals(condition.Value),
            _ => false,
        };
    }

    /// <summary>Readable form of the operator, shared by the UI and the tests.</summary>
    public static string Symbol(RuleOperator op) => op switch
    {
        RuleOperator.Greater => ">",
        RuleOperator.GreaterOrEqual => ">=",
        RuleOperator.Less => "<",
        RuleOperator.LessOrEqual => "<=",
        RuleOperator.Equal => "==",
        _ => "!=",
    };
}
