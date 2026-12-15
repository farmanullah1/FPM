// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Core.Rules;

/// <summary>Small strict-read helpers shared by the rule loader and the override loader.</summary>
internal static class RuleJson
{
    internal static void RejectUnknown(JsonElement element, string owner, params string[] known)
    {
        foreach (JsonProperty property in element.EnumerateObject())
        {
            if (!known.Contains(property.Name, StringComparer.Ordinal))
            {
                throw new RuleFileException($"{owner} has an unknown property \"{property.Name}\".");
            }
        }
    }

    internal static string RequiredString(JsonElement element, string name, string owner)
    {
        if (!element.TryGetProperty(name, out JsonElement property) ||
            property.ValueKind != JsonValueKind.String)
        {
            throw new RuleFileException($"{owner} needs a string \"{name}\".");
        }

        return property.GetString()!;
    }

    internal static int OptionalNonNegativeInt(JsonElement element, string name, string ruleId)
    {
        if (!element.TryGetProperty(name, out JsonElement property))
        {
            return 0;
        }

        if (property.ValueKind != JsonValueKind.Number ||
            !property.TryGetInt32(out int value) || value < 0)
        {
            throw new RuleFileException(
                $"Rule \"{ruleId}\": \"{name}\" must be a whole number of seconds, zero or more.");
        }

        return value;
    }

    internal static FactValue? ReadFactValue(JsonElement element) => element.ValueKind switch
    {
        JsonValueKind.Number => FactValue.FromNumber(element.GetDouble()),
        JsonValueKind.String => FactValue.FromText(element.GetString()!),
        JsonValueKind.True => FactValue.FromFlag(true),
        JsonValueKind.False => FactValue.FromFlag(false),
        _ => null,
    };
}
