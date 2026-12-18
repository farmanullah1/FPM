// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Android;

namespace PCManager.Core.Android;

/// <summary>
/// Parses FPM's first-party package list JSON format.
/// </summary>
public static class FpmPackageParser
{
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
                    pkg.Description ?? string.Empty,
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