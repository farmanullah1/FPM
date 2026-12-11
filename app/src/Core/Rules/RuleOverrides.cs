// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Core.Rules;

/// <summary>
/// Applies the user override file (<c>%LOCALAPPDATA%\FPM\rules\overrides.json</c>) to the shipped
/// rules. A malformed or unknown entry is ignored and named in the warnings so the Rules page can
/// show why, instead of the change vanishing without a trace.
/// </summary>
public static class RuleOverrides
{
    public static RuleDocument Apply(
        RuleDocument shipped,
        string? overridesJson,
        out IReadOnlyList<string> warnings)
    {
        ArgumentNullException.ThrowIfNull(shipped);

        var messages = new List<string>();
        warnings = messages;

        if (string.IsNullOrWhiteSpace(overridesJson))
        {
            return shipped;
        }

        JsonDocument document;

        try
        {
            document = JsonDocument.Parse(overridesJson);
        }
        catch (JsonException ex)
        {
            messages.Add($"Overrides ignored: the file is not valid JSON ({ex.Message}).");
            return shipped;
        }

        using (document)
        {
            JsonElement root = document.RootElement;

            int version = Persistence.SchemaMigrations.ReadVersion(overridesJson);

            if (version > Persistence.SchemaMigrations.CurrentVersion)
            {
                messages.Add(
                    $"Overrides ignored: the file was written by a newer FPM (schema {version}).");
                return shipped;
            }

            if (root.ValueKind != JsonValueKind.Object ||
                !root.TryGetProperty("rules", out JsonElement entries) ||
                entries.ValueKind != JsonValueKind.Array)
            {
                messages.Add("Overrides ignored: the file needs a \"rules\" array.");
                return shipped;
            }

            var updated = shipped.Rules.ToList();

            foreach (JsonElement entry in entries.EnumerateArray())
            {
                if (entry.ValueKind != JsonValueKind.Object ||
                    !entry.TryGetProperty("id", out JsonElement idElement) ||
                    idElement.ValueKind != JsonValueKind.String)
                {
                    messages.Add("Override ignored: an entry has no string \"id\".");
                    continue;
                }

                string id = idElement.GetString()!;
                int index = updated.FindIndex(r => string.Equals(r.Id, id, StringComparison.Ordinal));

                if (index < 0)
                {
                    messages.Add($"Override ignored: no rule is named \"{id}\".");
                    continue;
                }

                updated[index] = ApplyEntry(updated[index], entry, messages);
            }

            return new RuleDocument(shipped.SchemaVersion, updated);
        }
    }

    private static Rule ApplyEntry(Rule rule, JsonElement entry, List<string> messages)
    {
        bool enabled = rule.Enabled;
        int forSeconds = rule.ForSeconds;
        int cooldown = rule.CooldownSeconds;
        RuleExpression when = rule.When;

        if (entry.TryGetProperty("enabled", out JsonElement enabledElement))
        {
            if (enabledElement.ValueKind is JsonValueKind.True or JsonValueKind.False)
            {
                enabled = enabledElement.GetBoolean();
            }
            else
            {
                messages.Add($"Override for \"{rule.Id}\": \"enabled\" must be true or false.");
            }
        }

        if (entry.TryGetProperty("forSeconds", out JsonElement forElement))
        {
            if (forElement.ValueKind == JsonValueKind.Number &&
                forElement.TryGetInt32(out int forValue) && forValue >= 0)
            {
                forSeconds = forValue;
            }
            else
            {
                messages.Add($"Override for \"{rule.Id}\": \"forSeconds\" must be zero or more.");
            }
        }

        if (entry.TryGetProperty("cooldownSeconds", out JsonElement cooldownElement))
        {
            if (cooldownElement.ValueKind == JsonValueKind.Number &&
                cooldownElement.TryGetInt32(out int cooldownValue) && cooldownValue >= 0)
            {
                cooldown = cooldownValue;
            }
            else
            {
                messages.Add($"Override for \"{rule.Id}\": \"cooldownSeconds\" must be zero or more.");
            }
        }

        if (entry.TryGetProperty("thresholds", out JsonElement thresholds))
        {
            if (thresholds.ValueKind == JsonValueKind.Object)
            {
                when = ApplyThresholds(rule, thresholds, messages);
            }
            else
            {
                messages.Add($"Override for \"{rule.Id}\": \"thresholds\" must be an object.");
            }
        }

        return rule with
        {
            Enabled = enabled,
            ForSeconds = forSeconds,
            CooldownSeconds = cooldown,
            When = when,
        };
    }

    private static RuleExpression ApplyThresholds(Rule rule, JsonElement thresholds, List<string> messages)
    {
        var target = rule.When.Conditions.ToList();

        foreach (JsonProperty property in thresholds.EnumerateObject())
        {
            int index = target.FindIndex(c => string.Equals(c.Fact, property.Name, StringComparison.Ordinal));

            if (index < 0)
            {
                messages.Add($"Override for \"{rule.Id}\": the rule does not use the fact \"{property.Name}\".");
                continue;
            }

            FactValue? value = RuleJson.ReadFactValue(property.Value);

            if (value is not { } parsed || target[index].Value.Kind != parsed.Kind)
            {
                messages.Add($"Override for \"{rule.Id}\": the value for \"{property.Name}\" has the wrong type.");
                continue;
            }

            target[index] = target[index] with { Value = parsed };
        }

        return rule.When.IsAll
            ? new RuleExpression(target, [])
            : new RuleExpression([], target);
    }
}
