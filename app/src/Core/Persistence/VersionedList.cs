// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.Json.Serialization;

namespace PCManager.Core.Persistence;

/// <summary>
/// The on-disk shape for a list of records (card V9-74): <c>{ "schemaVersion": 1, "entries": [...] }</c>.
/// A 1.0 file is a bare array, which is read as version 0 and rewritten in the envelope on the next
/// save. A file from a newer FPM is reported as unreadable so the caller can refuse to overwrite it.
/// </summary>
public sealed class VersionedListDocument<T>
{
    [JsonPropertyName("schemaVersion")]
    public int SchemaVersion { get; set; } = SchemaMigrations.CurrentVersion;

    [JsonPropertyName("entries")]
    public List<T> Entries { get; set; } = new();
}

/// <summary>Reads and writes <see cref="VersionedListDocument{T}"/> without guessing at shapes.</summary>
public static class VersionedList
{
    /// <summary>
    /// <paramref name="Problem"/> is null on success, <c>"newer"</c> when the file was written by a
    /// newer FPM, and <c>"shape"</c> when the JSON is neither a list nor an envelope.
    /// </summary>
    public sealed record ReadResult<T>(bool Ok, int Version, List<T> Entries, string? Problem);

    public static ReadResult<T> Read<T>(string json, JsonSerializerOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);

        if (string.IsNullOrWhiteSpace(json))
        {
            return new ReadResult<T>(false, 0, new List<T>(), "shape");
        }

        try
        {
            using JsonDocument document = JsonDocument.Parse(json);
            JsonElement root = document.RootElement;

            if (root.ValueKind == JsonValueKind.Array)
            {
                List<T>? legacy = JsonSerializer.Deserialize<List<T>>(json, options);
                return new ReadResult<T>(true, 0, legacy ?? new List<T>(), null);
            }

            if (root.ValueKind != JsonValueKind.Object)
            {
                return new ReadResult<T>(false, 0, new List<T>(), "shape");
            }

            int version = SchemaMigrations.ReadVersion(json);

            if (version > SchemaMigrations.CurrentVersion)
            {
                return new ReadResult<T>(false, version, new List<T>(), "newer");
            }

            if (!root.TryGetProperty("entries", out JsonElement entries) ||
                entries.ValueKind != JsonValueKind.Array)
            {
                return new ReadResult<T>(false, version, new List<T>(), "shape");
            }

            List<T>? parsed = entries.Deserialize<List<T>>(options);
            return new ReadResult<T>(true, version, parsed ?? new List<T>(), null);
        }
        catch (JsonException)
        {
            return new ReadResult<T>(false, 0, new List<T>(), "shape");
        }
    }

    public static string Write<T>(IEnumerable<T> entries, JsonSerializerOptions options)
    {
        ArgumentNullException.ThrowIfNull(entries);
        ArgumentNullException.ThrowIfNull(options);

        return JsonSerializer.Serialize(
            new VersionedListDocument<T> { Entries = entries.ToList() },
            options);
    }
}
