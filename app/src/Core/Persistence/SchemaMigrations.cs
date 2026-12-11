// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Core.Persistence;

/// <summary>
/// Versioning for the JSON files FPM keeps on disk (card V9-74). A file written before the field
/// existed has no <c>schemaVersion</c> and is treated as version 1; a file from a newer FPM is never
/// rewritten, because guessing at an unknown shape is how user data gets lost.
/// </summary>
public static class SchemaMigrations
{
    /// <summary>The shape this build writes.</summary>
    public const int CurrentVersion = 1;

    /// <summary>
    /// Reads <c>schemaVersion</c> (either casing). Returns <c>0</c> for a file that predates the
    /// field — a 1.0 file, which must be migrated — and <c>-1</c> when the text is not readable JSON.
    /// </summary>
    public static int ReadVersion(string json)
    {
        if (string.IsNullOrWhiteSpace(json))
        {
            return 0;
        }

        try
        {
            using JsonDocument document = JsonDocument.Parse(json);

            if (document.RootElement.ValueKind != JsonValueKind.Object)
            {
                return -1;
            }

            foreach (JsonProperty property in document.RootElement.EnumerateObject())
            {
                if (!string.Equals(property.Name, "schemaVersion", StringComparison.OrdinalIgnoreCase))
                {
                    continue;
                }

                return property.Value.ValueKind == JsonValueKind.Number &&
                       property.Value.TryGetInt32(out int version)
                    ? version
                    : -1;
            }

            return 0;
        }
        catch (JsonException)
        {
            return -1;
        }
    }

    /// <summary>
    /// Copies the file to <c>&lt;name&gt;.v&lt;from&gt;.bak</c> and then runs <paramref name="upgrade"/>.
    /// If the upgrade throws, the original bytes are written back and the method returns false, so a
    /// failed migration leaves the old data exactly as it was.
    /// </summary>
    public static bool TryUpgrade(
        string path,
        int fromVersion,
        Action<string> upgrade,
        out string? backupPath)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(path);
        ArgumentNullException.ThrowIfNull(upgrade);

        backupPath = null;

        if (!File.Exists(path))
        {
            return false;
        }

        byte[] original = File.ReadAllBytes(path);
        string backup = $"{path}.v{fromVersion}.bak";

        try
        {
            File.WriteAllBytes(backup, original);
            backupPath = backup;
        }
        catch (Exception)
        {
            // Without a backup the migration must not run at all.
            return false;
        }

        try
        {
            upgrade(path);
            return true;
        }
        catch (Exception)
        {
            try
            {
                File.WriteAllBytes(path, original);
            }
            catch (Exception)
            {
                // The backup still holds the original bytes.
            }

            return false;
        }
    }
}
