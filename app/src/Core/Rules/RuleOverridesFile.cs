// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.Json.Serialization;
using PCManager.Core.Persistence;

namespace PCManager.Core.Rules;

/// <summary>
/// One user change to a shipped rule. Every field is optional: a null means "keep what the file
/// ships", so an override never has to restate the whole rule (card V9-05).
/// </summary>
public sealed record RuleOverrideEntry(
    string Id,
    bool? Enabled = null,
    int? ForSeconds = null,
    int? CooldownSeconds = null,
    IReadOnlyDictionary<string, FactValue>? Thresholds = null);

/// <summary>
/// Reads and writes <c>%LOCALAPPDATA%\FPM\rules\overrides.json</c>. The file is the same shape
/// <see cref="RuleOverrides.Apply"/> consumes, so what the Rules page saves is exactly what the
/// engine reads back.
/// </summary>
public static class RuleOverridesFile
{
    public const string FileName = "overrides.json";

    private static readonly JsonSerializerOptions Options = new()
    {
        WriteIndented = true,
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

    public static string PathFor(string dataFolder) =>
        Path.Combine(dataFolder, "rules", FileName);

    /// <summary>
    /// Reads the override file. A file from a newer FPM, or one that is not the expected shape, is
    /// reported in <paramref name="warnings"/> and treated as empty — it is never rewritten blindly.
    /// </summary>
    public static IReadOnlyList<RuleOverrideEntry> Load(string? json, out IReadOnlyList<string> warnings)
    {
        var messages = new List<string>();
        warnings = messages;

        if (string.IsNullOrWhiteSpace(json))
        {
            return Array.Empty<RuleOverrideEntry>();
        }

        int version = SchemaMigrations.ReadVersion(json);

        if (version > SchemaMigrations.CurrentVersion)
        {
            messages.Add($"Overrides ignored: the file was written by a newer FPM (schema {version}).");
            return Array.Empty<RuleOverrideEntry>();
        }

        try
        {
            using JsonDocument document = JsonDocument.Parse(json);
            JsonElement root = document.RootElement;

            if (root.ValueKind != JsonValueKind.Object ||
                !root.TryGetProperty("rules", out JsonElement rules) ||
                rules.ValueKind != JsonValueKind.Array)
            {
                messages.Add("Overrides ignored: the file needs a \"rules\" array.");
                return Array.Empty<RuleOverrideEntry>();
            }

            var entries = new List<RuleOverrideEntry>();

            foreach (JsonElement rule in rules.EnumerateArray())
            {
                if (rule.ValueKind != JsonValueKind.Object ||
                    !rule.TryGetProperty("id", out JsonElement id) ||
                    id.ValueKind != JsonValueKind.String)
                {
                    messages.Add("Override ignored: an entry has no string \"id\".");
                    continue;
                }

                entries.Add(new RuleOverrideEntry(
                    id.GetString()!,
                    ReadBool(rule, "enabled"),
                    ReadInt(rule, "forSeconds"),
                    ReadInt(rule, "cooldownSeconds"),
                    ReadThresholds(rule, messages)));
            }

            return entries;
        }
        catch (JsonException ex)
        {
            messages.Add($"Overrides ignored: the file is not valid JSON ({ex.Message}).");
            return Array.Empty<RuleOverrideEntry>();
        }
    }

    /// <summary>Serialises the entries in the versioned shape the loader and the engine both accept.</summary>
    public static string Save(IEnumerable<RuleOverrideEntry> entries)
    {
        ArgumentNullException.ThrowIfNull(entries);

        var document = new Document();

        foreach (RuleOverrideEntry entry in entries)
        {
            document.Rules.Add(new EntryDto
            {
                Id = entry.Id,
                Enabled = entry.Enabled,
                ForSeconds = entry.ForSeconds,
                CooldownSeconds = entry.CooldownSeconds,
                Thresholds = entry.Thresholds?.ToDictionary(
                    pair => pair.Key,
                    pair => ToJsonValue(pair.Value),
                    StringComparer.Ordinal),
            });
        }

        return JsonSerializer.Serialize(document, Options);
    }

    private static object ToJsonValue(FactValue value) => value.Kind switch
    {
        FactKind.Number => value.Number,
        FactKind.Text => value.Text ?? string.Empty,
        _ => value.Flag,
    };

    private static bool? ReadBool(JsonElement rule, string name) =>
        rule.TryGetProperty(name, out JsonElement value) &&
        value.ValueKind is JsonValueKind.True or JsonValueKind.False
            ? value.GetBoolean()
            : null;

    private static int? ReadInt(JsonElement rule, string name) =>
        rule.TryGetProperty(name, out JsonElement value) &&
        value.ValueKind == JsonValueKind.Number &&
        value.TryGetInt32(out int parsed) &&
        parsed >= 0
            ? parsed
            : null;

    private static IReadOnlyDictionary<string, FactValue>? ReadThresholds(
        JsonElement rule,
        List<string> messages)
    {
        if (!rule.TryGetProperty("thresholds", out JsonElement thresholds))
        {
            return null;
        }

        if (thresholds.ValueKind != JsonValueKind.Object)
        {
            messages.Add("Override ignored: \"thresholds\" must be an object.");
            return null;
        }

        var values = new Dictionary<string, FactValue>(StringComparer.Ordinal);

        foreach (JsonProperty property in thresholds.EnumerateObject())
        {
            FactValue? value = RuleJson.ReadFactValue(property.Value);

            if (value is { } parsed)
            {
                values[property.Name] = parsed;
            }
            else
            {
                messages.Add($"Override ignored: the threshold \"{property.Name}\" has an unknown type.");
            }
        }

        return values;
    }

    private sealed class Document
    {
        [JsonPropertyName("schemaVersion")]
        public int SchemaVersion { get; set; } = SchemaMigrations.CurrentVersion;

        [JsonPropertyName("rules")]
        public List<EntryDto> Rules { get; } = new();
    }

    private sealed class EntryDto
    {
        [JsonPropertyName("id")]
        public string Id { get; set; } = string.Empty;

        [JsonPropertyName("enabled")]
        public bool? Enabled { get; set; }

        [JsonPropertyName("forSeconds")]
        public int? ForSeconds { get; set; }

        [JsonPropertyName("cooldownSeconds")]
        public int? CooldownSeconds { get; set; }

        [JsonPropertyName("thresholds")]
        public Dictionary<string, object>? Thresholds { get; set; }
    }
}
