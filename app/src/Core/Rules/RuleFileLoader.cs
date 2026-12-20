// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.RegularExpressions;

namespace PCManager.Core.Rules;

/// <summary>A rule file that does not meet the schema.</summary>
public sealed class RuleFileException(string message) : Exception(message);

/// <summary>
/// Reads rule files exactly as <c>Assets/rules/rules.schema.json</c> describes them: unknown
/// properties, unknown enum values, unknown fact names and id typos are rejected instead of being
/// dropped quietly, so a broken rule cannot look like a rule that simply did not match.
/// </summary>
public static partial class RuleFileLoader
{
    public const int SupportedSchemaVersion = 1;

    private static readonly Dictionary<string, RuleScope> Scopes = new(StringComparer.Ordinal)
    {
        ["home"] = RuleScope.Home,
        ["health"] = RuleScope.Health,
        ["process"] = RuleScope.Process,
        ["storage"] = RuleScope.Storage,
        ["startup"] = RuleScope.Startup,
        ["memory"] = RuleScope.Memory,
        ["cleaner"] = RuleScope.Cleaner,
        ["audio"] = RuleScope.Audio,
        ["debloat"] = RuleScope.Debloat,
        ["toolbar"] = RuleScope.Toolbar,
        ["downloads"] = RuleScope.Downloads,
        ["documents"] = RuleScope.Documents,
    };

    private static readonly Dictionary<string, RuleSeverity> Severities = new(StringComparer.Ordinal)
    {
        ["info"] = RuleSeverity.Info,
        ["warning"] = RuleSeverity.Warning,
        ["critical"] = RuleSeverity.Critical,
    };

    private static readonly Dictionary<string, RuleOperator> Operators = new(StringComparer.Ordinal)
    {
        [">"] = RuleOperator.Greater,
        [">="] = RuleOperator.GreaterOrEqual,
        ["<"] = RuleOperator.Less,
        ["<="] = RuleOperator.LessOrEqual,
        ["=="] = RuleOperator.Equal,
        ["!="] = RuleOperator.NotEqual,
    };

    private static readonly Dictionary<string, RuleSuggestedAction> Actions = new(StringComparer.Ordinal)
    {
        ["none"] = RuleSuggestedAction.None,
        ["open-page"] = RuleSuggestedAction.OpenPage,
        ["review-plan"] = RuleSuggestedAction.ReviewPlan,
        ["end-process"] = RuleSuggestedAction.EndProcess,
        ["disable-startup"] = RuleSuggestedAction.DisableStartup,
        ["boost"] = RuleSuggestedAction.Boost,
    };

    [GeneratedRegex("^[a-z][a-z0-9_.]*$")]
    private static partial Regex FactNamePattern();

    [GeneratedRegex("^[a-z][a-z0-9_.-]*$")]
    private static partial Regex RuleIdPattern();

    /// <summary>Parses a shipped rule file. Throws <see cref="RuleFileException"/> with the reason.</summary>
    public static RuleDocument Parse(string json)
    {
        JsonDocument document;

        try
        {
            document = JsonDocument.Parse(json);
        }
        catch (JsonException ex)
        {
            throw new RuleFileException($"The rule file is not valid JSON: {ex.Message}");
        }

        using (document)
        {
            JsonElement root = document.RootElement;

            if (root.ValueKind != JsonValueKind.Object)
            {
                throw new RuleFileException("The rule file must be a JSON object.");
            }

            RuleJson.RejectUnknown(root, "rule file", "schemaVersion", "rules");

            if (!root.TryGetProperty("schemaVersion", out JsonElement version) ||
                version.ValueKind != JsonValueKind.Number ||
                version.GetInt32() != SupportedSchemaVersion)
            {
                throw new RuleFileException($"schemaVersion must be {SupportedSchemaVersion}.");
            }

            if (!root.TryGetProperty("rules", out JsonElement rules) || rules.ValueKind != JsonValueKind.Array)
            {
                throw new RuleFileException("The rule file needs a \"rules\" array.");
            }

            var parsed = new List<Rule>();
            var ids = new HashSet<string>(StringComparer.Ordinal);

            foreach (JsonElement element in rules.EnumerateArray())
            {
                Rule rule = ParseRule(element);

                if (!ids.Add(rule.Id))
                {
                    throw new RuleFileException($"Duplicate rule id \"{rule.Id}\".");
                }

                parsed.Add(rule);
            }

            return new RuleDocument(SupportedSchemaVersion, parsed);
        }
    }

    private static Rule ParseRule(JsonElement element)
    {
        if (element.ValueKind != JsonValueKind.Object)
        {
            throw new RuleFileException("Every entry of \"rules\" must be an object.");
        }

        string id = RuleJson.RequiredString(element, "id", "a rule");

        if (!RuleIdPattern().IsMatch(id))
        {
            throw new RuleFileException($"Rule id \"{id}\" must match ^[a-z][a-z0-9_.-]*$.");
        }

        RuleJson.RejectUnknown(element, $"rule \"{id}\"",
            "id", "scope", "severity", "enabled", "forSeconds", "cooldownSeconds",
            "when", "explain", "suggestedAction", "actsAutomatically", "audioAction");

        string scopeText = RuleJson.RequiredString(element, "scope", id);
        if (!Scopes.TryGetValue(scopeText, out RuleScope scope))
        {
            throw new RuleFileException($"Rule \"{id}\" has an unknown scope \"{scopeText}\".");
        }

        string severityText = RuleJson.RequiredString(element, "severity", id);
        if (!Severities.TryGetValue(severityText, out RuleSeverity severity))
        {
            throw new RuleFileException($"Rule \"{id}\" has an unknown severity \"{severityText}\".");
        }

        if (!element.TryGetProperty("enabled", out JsonElement enabledElement) ||
            enabledElement.ValueKind is not (JsonValueKind.True or JsonValueKind.False))
        {
            throw new RuleFileException($"Rule \"{id}\" needs a boolean \"enabled\".");
        }

        string explain = RuleJson.RequiredString(element, "explain", id);
        if (explain.Length < 10)
        {
            throw new RuleFileException($"Rule \"{id}\" needs an \"explain\" of at least 10 characters.");
        }

        int forSeconds = RuleJson.OptionalNonNegativeInt(element, "forSeconds", id);
        int cooldown = RuleJson.OptionalNonNegativeInt(element, "cooldownSeconds", id);

        RuleSuggestedAction action = RuleSuggestedAction.None;
        if (element.TryGetProperty("suggestedAction", out JsonElement actionElement))
        {
            string text = actionElement.ValueKind == JsonValueKind.String ? actionElement.GetString()! : string.Empty;

            if (!Actions.TryGetValue(text, out action))
            {
                throw new RuleFileException($"Rule \"{id}\" has an unknown suggestedAction \"{text}\".");
            }
        }

        bool actsAutomatically = element.TryGetProperty("actsAutomatically", out JsonElement autoElement) &&
                                 autoElement.ValueKind == JsonValueKind.True;

        RuleAudioAction audioAction = RuleAudioAction.None;
        if (element.TryGetProperty("audioAction", out JsonElement audioElement))
        {
            string text = audioElement.ValueKind == JsonValueKind.String
                ? audioElement.GetString()!
                : string.Empty;
            audioAction = text switch
            {
                "mute-speaker" => RuleAudioAction.MuteSpeaker,
                "unmute-speaker" => RuleAudioAction.UnmuteSpeaker,
                "notify" => RuleAudioAction.Notify,
                "cap-speaker" => RuleAudioAction.CapSpeaker,
                _ => throw new RuleFileException($"Rule \"{id}\" has an unknown audioAction \"{text}\"."),
            };
        }

        return new Rule(
            id,
            scope,
            severity,
            enabledElement.GetBoolean(),
            forSeconds,
            cooldown,
            ParseWhen(element, id),
            explain,
            action,
            actsAutomatically,
            audioAction);
    }

    private static RuleExpression ParseWhen(JsonElement rule, string ruleId)
    {
        if (!rule.TryGetProperty("when", out JsonElement when) || when.ValueKind != JsonValueKind.Object)
        {
            throw new RuleFileException($"Rule \"{ruleId}\" needs a \"when\" object.");
        }

        RuleJson.RejectUnknown(when, $"rule \"{ruleId}\" when", "all", "any");

        bool hasAll = when.TryGetProperty("all", out JsonElement allElement);
        bool hasAny = when.TryGetProperty("any", out JsonElement anyElement);

        if (hasAll == hasAny)
        {
            throw new RuleFileException($"Rule \"{ruleId}\" must use exactly one of \"all\" or \"any\".");
        }

        JsonElement list = hasAll ? allElement : anyElement;
        string keyword = hasAll ? "all" : "any";

        if (list.ValueKind != JsonValueKind.Array || list.GetArrayLength() == 0)
        {
            throw new RuleFileException($"Rule \"{ruleId}\" needs at least one condition in \"{keyword}\".");
        }

        var conditions = list.EnumerateArray().Select(c => ParseCondition(c, ruleId)).ToArray();

        return hasAll
            ? new RuleExpression(conditions, [])
            : new RuleExpression([], conditions);
    }

    private static RuleCondition ParseCondition(JsonElement element, string ruleId)
    {
        if (element.ValueKind != JsonValueKind.Object)
        {
            throw new RuleFileException($"Rule \"{ruleId}\" has a condition that is not an object.");
        }

        RuleJson.RejectUnknown(element, $"rule \"{ruleId}\" condition", "fact", "op", "value", "hysteresis");

        string fact = RuleJson.RequiredString(element, "fact", ruleId);

        if (!FactNamePattern().IsMatch(fact))
        {
            throw new RuleFileException($"Rule \"{ruleId}\": fact \"{fact}\" must match ^[a-z][a-z0-9_.]*$.");
        }

        if (!RuleFactCatalog.Contains(fact))
        {
            throw new RuleFileException(
                $"Rule \"{ruleId}\" uses the fact \"{fact}\", which no FPM code produces. Known facts: " +
                string.Join(", ", RuleFactCatalog.Names) + ".");
        }

        string opText = RuleJson.RequiredString(element, "op", ruleId);
        if (!Operators.TryGetValue(opText, out RuleOperator op))
        {
            throw new RuleFileException($"Rule \"{ruleId}\" uses an unknown operator \"{opText}\".");
        }

        if (!element.TryGetProperty("value", out JsonElement valueElement))
        {
            throw new RuleFileException($"Rule \"{ruleId}\" condition on \"{fact}\" needs a \"value\".");
        }

        FactValue value = RuleJson.ReadFactValue(valueElement) ??
            throw new RuleFileException(
                $"Rule \"{ruleId}\" condition on \"{fact}\" needs a number, string or boolean value.");

        if (value.Kind != FactKind.Number && op is not (RuleOperator.Equal or RuleOperator.NotEqual))
        {
            throw new RuleFileException(
                $"Rule \"{ruleId}\" compares \"{fact}\" with \"{opText}\"; ordering only works on numbers.");
        }

        double hysteresis = 0;
        if (element.TryGetProperty("hysteresis", out JsonElement hysteresisElement))
        {
            if (hysteresisElement.ValueKind != JsonValueKind.Number ||
                !hysteresisElement.TryGetDouble(out hysteresis) || hysteresis < 0)
            {
                throw new RuleFileException($"Rule \"{ruleId}\": \"hysteresis\" must be zero or more.");
            }
        }

        return new RuleCondition(fact, op, value, hysteresis);
    }
}
