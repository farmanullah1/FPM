// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;

namespace PCManager.Core.Rules;

/// <summary>What a fact holds. The rule engine never guesses a type: a mismatch is "not matched".</summary>
public enum FactKind
{
    Number,
    Text,
    Flag,
}

/// <summary>
/// One typed fact value, e.g. <c>ram.used.pct = 87.5</c>. Producing code fills these from real
/// measurements; nothing in the rule layer reads the machine itself (V9 §7a: no I/O inside rules).
/// </summary>
public readonly struct FactValue : IEquatable<FactValue>
{
    private FactValue(FactKind kind, double number, string? text, bool flag)
    {
        Kind = kind;
        Number = number;
        Text = text;
        Flag = flag;
    }

    public FactKind Kind { get; }

    public double Number { get; }

    public string? Text { get; }

    public bool Flag { get; }

    public static FactValue FromNumber(double value) => new(FactKind.Number, value, null, false);

    public static FactValue FromText(string value) =>
        new(FactKind.Text, 0, value ?? string.Empty, false);

    public static FactValue FromFlag(bool value) => new(FactKind.Flag, 0, null, value);

    public bool Equals(FactValue other) =>
        Kind == other.Kind &&
        (Kind == FactKind.Number
            ? Number.Equals(other.Number)
            : Kind == FactKind.Text
                ? string.Equals(Text, other.Text, StringComparison.Ordinal)
                : Flag == other.Flag);

    public override bool Equals(object? obj) => obj is FactValue other && Equals(other);

    public override int GetHashCode() => Kind switch
    {
        FactKind.Number => Number.GetHashCode(),
        FactKind.Text => Text?.GetHashCode() ?? 0,
        _ => Flag.GetHashCode(),
    };

    /// <summary>Human form for "Why did this fire?" — the value exactly as FPM measured it.</summary>
    public override string ToString() => Kind switch
    {
        FactKind.Number => Number.ToString("0.##", CultureInfo.InvariantCulture),
        FactKind.Text => Text ?? string.Empty,
        _ => Flag ? "true" : "false",
    };
}
