// SPDX-License-Identifier: GPL-3.0-or-later
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using PCManager.Core.Android;

namespace PCManager.Core.Android;

/// <summary>
/// Parses FPM's first-party package list JSON format.
/// </summary>
public static class FpmPackageParser
{
    /// <summary>Plain fallback shown when an entry has no description text.</summary>
    public const string MissingDescription = "No description yet";

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
        AllowTrailingCommas = true,
        ReadCommentHandling = JsonCommentHandling.Skip,
    };

    /// <summary>
    /// Tries to parse JSON text into an <see cref="FpmPackageCatalog"/>.
    /// </summary>
    public static bool TryParse(string json, out FpmPackageCatalog? catalog, out string error)
    {
        catalog = null;
        error = string.Empty;

        if (string.IsNullOrWhiteSpace(json))
        {
            error = "Empty input";
            return false;
        }

        try
        {
            var dto = JsonSerializer.Deserialize<FpmPackageCatalogDto>(json, JsonOptions);

            if (dto is null || dto.Packages is null || dto.Packages.Count == 0)
            {
                error = "No packages found in JSON";
                return false;
            }

            if (string.IsNullOrWhiteSpace(dto.Version))
            {
                error = "Missing version field";
                return false;
            }

            var packages = new List<FpmPackageEntry>(dto.Packages.Count);
            var seenIds = new HashSet<string>(StringComparer.Ordinal);

            foreach (var pkg in dto.Packages)
            {
                if (string.IsNullOrWhiteSpace(pkg.Id))
                {
                    error = "Package entry missing Id";
                    return false;
                }

                if (!seenIds.Add(pkg.Id))
                {
                    error = $"Duplicate package Id: {pkg.Id}";
                    return false;
                }

                if (!Enum.TryParse<FpmRemovalTier>(pkg.Tier, true, out var tier))
                {
                    error = $"Invalid tier '{pkg.Tier}' for package {pkg.Id}";
                    return false;
                }

                if (!Enum.TryParse<FpmPackageListSource>(pkg.Source, true, out var source))
                {
                    error = $"Invalid source '{pkg.Source}' for package {pkg.Id}";
                    return false;
                }

                packages.Add(new FpmPackageEntry(
                    pkg.Id,
                    string.IsNullOrWhiteSpace(pkg.Description) ? MissingDescription : pkg.Description.Trim(),
                    tier,
                    source,
                    pkg.Dependencies?.ToArray() ?? Array.Empty<string>(),
                    pkg.NeededBy?.ToArray() ?? Array.Empty<string>(),
                    pkg.Labels?.ToArray() ?? Array.Empty<string>()));
            }

            catalog = new FpmPackageCatalog(packages, dto.Version, dto.Sha256 ?? string.Empty);
            return true;
        }
        catch (JsonException ex)
        {
            error = $"JSON parse error: {ex.Message}";
            return false;
        }
        catch (Exception ex)
        {
            error = $"Unexpected error: {ex.Message}";
            return false;
        }
    }

    /// <summary>
    /// Tries to parse either FPM's catalog object format or a user-supplied UAD package array.
    /// </summary>
    public static bool TryParseAny(string json, out FpmPackageCatalog? catalog, out string error)
    {
        if (string.IsNullOrWhiteSpace(json))
        {
            catalog = null;
            error = "Empty input";
            return false;
        }

        return json.TrimStart().StartsWith('[')
            ? TryParseUadList(json, out catalog, out error)
            : TryParse(json, out catalog, out error);
    }

    /// <summary>
    /// Parses a user-supplied UAD-format package array. Duplicate ids are normalized last-wins.
    /// Removal tiers map to FPM's own ladder. Unknown descriptions show "No description yet".
    /// </summary>
    public static bool TryParseUadList(string json, out FpmPackageCatalog? catalog, out string error)
    {
        catalog = null;
        error = string.Empty;

        try
        {
            using JsonDocument document = JsonDocument.Parse(json, new JsonDocumentOptions
            {
                AllowTrailingCommas = true,
                CommentHandling = JsonCommentHandling.Skip,
            });

            JsonElement root = document.RootElement;
            if (root.ValueKind != JsonValueKind.Array)
            {
                error = "The package list must be a JSON array.";
                return false;
            }

            if (root.GetArrayLength() == 0)
            {
                error = "No packages found in JSON";
                return false;
            }

            var packages = new Dictionary<string, FpmPackageEntry>(StringComparer.Ordinal);
            int row = 0;

            foreach (JsonElement item in root.EnumerateArray())
            {
                row++;
                if (item.ValueKind != JsonValueKind.Object)
                {
                    error = $"Row {row} is not a JSON object.";
                    return false;
                }

                if (!TryReadRequiredString(item, "id", out string id))
                {
                    error = $"Row {row} is missing a string 'id'.";
                    return false;
                }

                if (!TryReadRequiredString(item, "removal", out string removal))
                {
                    error = $"Package {id} is missing a string 'removal'.";
                    return false;
                }

                if (!TryMapTier(removal, out FpmRemovalTier tier))
                {
                    error = $"Package {id} has an unknown removal tier '{removal}'.";
                    return false;
                }

                if (!TryReadOptionalString(item, "description", out string? description, out string problem))
                {
                    error = $"Package {id} {problem}";
                    return false;
                }

                if (!TryReadStringArray(item, "dependencies", out string[] dependencies, out problem))
                {
                    error = $"Package {id} {problem}";
                    return false;
                }

                if (!TryReadStringArray(item, "neededBy", out string[] neededBy, out problem))
                {
                    error = $"Package {id} {problem}";
                    return false;
                }

                if (!TryReadStringArray(item, "labels", out string[] labels, out problem))
                {
                    error = $"Package {id} {problem}";
                    return false;
                }

                if (item.TryGetProperty("list", out JsonElement listElement) &&
                    listElement.ValueKind != JsonValueKind.String &&
                    listElement.ValueKind != JsonValueKind.Null)
                {
                    error = $"Package {id} has a non-string 'list'.";
                    return false;
                }

                packages[id] = new FpmPackageEntry(
                    id,
                    string.IsNullOrWhiteSpace(description) ? MissingDescription : description.Trim(),
                    tier,
                    FpmPackageListSource.Imported,
                    dependencies,
                    neededBy,
                    labels);
            }

            FpmPackageEntry[] ordered = packages.Values
                .OrderBy(package => package.Id, StringComparer.Ordinal)
                .ToArray();
            string sha256 = Convert.ToHexString(
                SHA256.HashData(Encoding.UTF8.GetBytes(json))).ToLowerInvariant();
            catalog = new FpmPackageCatalog(ordered, "uad-imported", sha256);
            return true;
        }
        catch (JsonException ex)
        {
            error = $"JSON parse error: {ex.Message}";
            return false;
        }
        catch (Exception ex)
        {
            error = $"Unexpected error: {ex.Message}";
            return false;
        }
    }

    private static bool TryReadRequiredString(JsonElement element, string name, out string value)
    {
        value = string.Empty;
        if (!element.TryGetProperty(name, out JsonElement property) ||
            property.ValueKind != JsonValueKind.String)
        {
            return false;
        }

        value = property.GetString()?.Trim() ?? string.Empty;
        return value.Length > 0;
    }

    private static bool TryReadOptionalString(
        JsonElement element,
        string name,
        out string? value,
        out string problem)
    {
        value = null;
        problem = string.Empty;
        if (!element.TryGetProperty(name, out JsonElement property) ||
            property.ValueKind == JsonValueKind.Null)
        {
            return true;
        }

        if (property.ValueKind != JsonValueKind.String)
        {
            problem = $"has a non-string '{name}'.";
            return false;
        }

        value = property.GetString();
        return true;
    }

    private static bool TryReadStringArray(
        JsonElement element,
        string name,
        out string[] values,
        out string problem)
    {
        values = Array.Empty<string>();
        problem = string.Empty;
        if (!element.TryGetProperty(name, out JsonElement property) ||
            property.ValueKind == JsonValueKind.Null)
        {
            return true;
        }

        if (property.ValueKind != JsonValueKind.Array)
        {
            problem = $"has a non-array '{name}'.";
            return false;
        }

        var list = new List<string>();
        foreach (JsonElement item in property.EnumerateArray())
        {
            if (item.ValueKind != JsonValueKind.String)
            {
                problem = $"has a non-string item in '{name}'.";
                return false;
            }

            string? text = item.GetString();
            if (text is not null)
            {
                list.Add(text);
            }
        }

        values = list.ToArray();
        return true;
    }

    private static bool TryMapTier(string removal, out FpmRemovalTier tier)
    {
        switch (removal.Trim().ToLowerInvariant())
        {
            case "recommended":
            case "safe":
                tier = FpmRemovalTier.Safe;
                return true;
            case "advanced":
                tier = FpmRemovalTier.Advanced;
                return true;
            case "expert":
                tier = FpmRemovalTier.Expert;
                return true;
            case "unsafe":
            case "critical":
                tier = FpmRemovalTier.Critical;
                return true;
            case "unlisted":
                tier = FpmRemovalTier.Unlisted;
                return true;
            default:
                tier = FpmRemovalTier.Unlisted;
                return false;
        }
    }

    /// <summary>Internal DTO for JSON deserialization.</summary>
    private sealed class FpmPackageCatalogDto
    {
        public string Version { get; set; } = string.Empty;
        public string Sha256 { get; set; } = string.Empty;
        public List<FpmPackageEntryDto> Packages { get; set; } = new();
    }

    private sealed class FpmPackageEntryDto
    {
        public string Id { get; set; } = string.Empty;
        public string Description { get; set; } = string.Empty;
        public string Tier { get; set; } = string.Empty;
        public string Source { get; set; } = string.Empty;
        public List<string> Dependencies { get; set; } = new();
        public List<string> NeededBy { get; set; } = new();
        public List<string> Labels { get; set; } = new();
    }
}