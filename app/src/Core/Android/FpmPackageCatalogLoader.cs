// SPDX-License-Identifier: GPL-3.0-or-later
using System.Reflection;
using PCManager.Core.Android;

namespace PCManager.Core.Android;

/// <summary>
/// Loads FPM's first-party package catalog. The embedded list is built from Android public
/// documentation and contains protected packages (via PackageDenylist) plus documented safe-to-disable
/// system apps. User-imported lists are loaded from files the user obtains themselves.
/// </summary>
public static class FpmPackageCatalogLoader
{
    private const string EmbeddedResourceName = "PCManager.Core.Android.fpm_packages.json";

    /// <summary>Loads the embedded FPM starter list.</summary>
    public static FpmPackageLoadResult LoadEmbedded()
    {
        try
        {
            var assembly = typeof(FpmPackageCatalogLoader).Assembly;
            using var stream = assembly.GetManifestResourceStream(EmbeddedResourceName);

            if (stream is null)
            {
                return new FpmPackageLoadResult(
                    FpmPackageLoadStatus.Failed,
                    $"Embedded resource '{EmbeddedResourceName}' not found",
                    null);
            }

            using var reader = new StreamReader(stream);
            string json = reader.ReadToEnd();

            return LoadFromJson(json);
        }
        catch (Exception ex)
        {
            return new FpmPackageLoadResult(
                FpmPackageLoadStatus.Failed,
                $"Failed to load embedded package list: {ex.Message}",
                null);
        }
    }

    /// <summary>Loads a package list from a user-provided JSON file.</summary>
    public static FpmPackageLoadResult LoadFromFile(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return new FpmPackageLoadResult(
                FpmPackageLoadStatus.Failed,
                "Package list file not found",
                null);
        }

        try
        {
            string json = File.ReadAllText(path);
            var result = LoadFromJson(json);

            if (result.Status == FpmPackageLoadStatus.Ready && result.Catalog is not null)
            {
                // Mark all packages as imported
                var importedPackages = result.Catalog.Packages
                    .Select(p => p with { Source = FpmPackageListSource.Imported })
                    .ToArray();

                var updatedCatalog = new FpmPackageCatalog(
                    importedPackages,
                    result.Catalog.Version,
                    result.Catalog.Sha256);

                return new FpmPackageLoadResult(
                    FpmPackageLoadStatus.Ready,
                    $"Loaded {importedPackages.Length} package(s) from user file",
                    updatedCatalog);
            }

            return result;
        }
        catch (Exception ex)
        {
            return new FpmPackageLoadResult(
                FpmPackageLoadStatus.Failed,
                $"Failed to load package list from file: {ex.Message}",
                null);
        }
    }

    /// <summary>Creates a catalog from the device's `pm list packages` output (for discovery, not for recommendations).</summary>
    public static FpmPackageCatalog CreateFromDevicePackages(IReadOnlyList<string> packageIds)
    {
        var packages = packageIds
            .Where(id => !string.IsNullOrWhiteSpace(id))
            .Distinct(StringComparer.Ordinal)
            .Select(id => new FpmPackageEntry(
                id,
                "Discovered on device",
                FpmRemovalTier.Unlisted,
                FpmPackageListSource.Device))
            .OrderBy(p => p.Id, StringComparer.OrdinalIgnoreCase)
            .ToArray();

        return new FpmPackageCatalog(packages, "device", "device");
    }

    private static FpmPackageLoadResult LoadFromJson(string json)
    {
        if (!FpmPackageParser.TryParseAny(json, out var catalog, out var error))
        {
            return new FpmPackageLoadResult(FpmPackageLoadStatus.Invalid, error, null);
        }

        return new FpmPackageLoadResult(FpmPackageLoadStatus.Ready, "Package list loaded", catalog);
    }
}