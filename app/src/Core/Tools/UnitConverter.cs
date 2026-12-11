// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Tools;

public sealed record UnitDefinition(string Id, string Label, double ToBase, double FromBase = 0)
{
    public double FactorFromBase => FromBase > 0 ? FromBase : ToBase;
}

public sealed record UnitCategory(string Id, string Label, IReadOnlyList<UnitDefinition> Units);

/// <summary>Offline conversion tables for the AI Tools unit converter.</summary>
public static class UnitConverter
{
    public static IReadOnlyList<UnitCategory> Categories { get; } = new UnitCategory[]
    {
        new("length", "Length", new UnitDefinition[]
        {
            new("m", "Metres", 1),
            new("km", "Kilometres", 1000),
            new("cm", "Centimetres", 0.01),
            new("in", "Inches", 0.0254),
            new("ft", "Feet", 0.3048),
            new("mi", "Miles", 1609.344),
        }),
        new("mass", "Mass", new UnitDefinition[]
        {
            new("kg", "Kilograms", 1),
            new("g", "Grams", 0.001),
            new("lb", "Pounds", 0.45359237),
            new("oz", "Ounces", 0.028349523125),
        }),
        new("temperature", "Temperature", new UnitDefinition[]
        {
            new("c", "Celsius", 1),
            new("f", "Fahrenheit", 1),
            new("k", "Kelvin", 1),
        }),
        new("data", "Data size", new UnitDefinition[]
        {
            new("b", "Bytes", 1),
            new("kb", "Kilobytes", 1024),
            new("mb", "Megabytes", 1024d * 1024),
            new("gb", "Gigabytes", 1024d * 1024 * 1024),
            new("tb", "Terabytes", 1024d * 1024 * 1024 * 1024),
        }),
        new("speed", "Speed", new UnitDefinition[]
        {
            new("ms", "Metres / second", 1),
            new("kmh", "Kilometres / hour", 1d / 3.6),
            new("mph", "Miles / hour", 0.44704),
            new("kn", "Knots", 0.514444444),
        }),
    };

    public static bool TryConvert(
        string categoryId,
        string fromId,
        string toId,
        double value,
        out double result,
        out string error)
    {
        result = 0;
        error = string.Empty;

        if (!double.IsFinite(value))
        {
            error = "Enter a finite number.";
            return false;
        }

        UnitCategory? category = Categories.FirstOrDefault(item =>
            item.Id.Equals(categoryId, StringComparison.OrdinalIgnoreCase));
        UnitDefinition? from = category?.Units.FirstOrDefault(item =>
            item.Id.Equals(fromId, StringComparison.OrdinalIgnoreCase));
        UnitDefinition? to = category?.Units.FirstOrDefault(item =>
            item.Id.Equals(toId, StringComparison.OrdinalIgnoreCase));

        if (category is null || from is null || to is null)
        {
            error = "Choose a supported category and both units.";
            return false;
        }

        if (category.Id == "temperature")
        {
            double celsius = from.Id switch
            {
                "c" => value,
                "f" => (value - 32) * 5 / 9,
                "k" => value - 273.15,
                _ => value,
            };

            result = to.Id switch
            {
                "c" => celsius,
                "f" => (celsius * 9 / 5) + 32,
                "k" => celsius + 273.15,
                _ => celsius,
            };
            return true;
        }

        result = value * from.ToBase / to.ToBase;
        return true;
    }
}