// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core;
using PCManager.Core.Android;

namespace PCManager.Services.Android;

/// <summary>
/// FPM's first-party package list provider. Loads the built-in starter list and supports
/// importing user-provided lists. No network access - the user obtains community lists
/// themselves and imports them explicitly (V9-93).
/// </summary>
public sealed class FpmPackageListProvider : IPackageListProvider
{
    private readonly string _dataFolder;
    private FpmPackageCatalog? _current;
    private readonly object _gate = new();

    public FpmPackageListProvider() : this(null)
    {
    }

    public FpmPackageListProvider(string? dataFolder)
    {
        _dataFolder = string.IsNullOrWhiteSpace(dataFolder) ? AppInfo.DataFolder : dataFolder;
    }

    /// <summary>Where a validated user-imported list is stored inside FPM's data folder.</summary>
    public string ImportedListPath =>
        Path.Combine(_dataFolder, "android", "lists", "imported-uad-list.json");

    public FpmPackageCatalog? Current
    {
        get
        {
            lock (_gate)
            {
                return _current;
            }
        }
    }

    public async Task<FpmPackageLoadResult> LoadBuiltInAsync(CancellationToken cancellationToken = default)
    {
        cancellationToken.ThrowIfCancellationRequested();

        var result = FpmPackageCatalogLoader.LoadEmbedded();

        if (result.Status == FpmPackageLoadStatus.Ready && result.Catalog is not null)
        {
            lock (_gate)
            {
                _current = result.Catalog;
            }
        }

        return result;
    }

    public async Task<FpmPackageLoadResult> LoadFromFileAsync(string path, CancellationToken cancellationToken = default)
    {
        cancellationToken.ThrowIfCancellationRequested();

        var result = FpmPackageCatalogLoader.LoadFromFile(path);

        if (result.Status == FpmPackageLoadStatus.Ready && result.Catalog is not null)
        {
            try
            {
                string destination = ImportedListPath;
                Directory.CreateDirectory(Path.GetDirectoryName(destination)!);
                string sourceFull = Path.GetFullPath(path);
                string destinationFull = Path.GetFullPath(destination);
                if (!string.Equals(sourceFull, destinationFull, StringComparison.OrdinalIgnoreCase))
                {
                    File.Copy(sourceFull, destinationFull, overwrite: true);
                }

                result = result with
                {
                    Message = result.Message + "; saved a copy to the FPM data folder",
                };
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            {
                return new FpmPackageLoadResult(
                    FpmPackageLoadStatus.Failed,
                    "Package list validated but could not be stored: " + ex.Message,
                    null);
            }

            lock (_gate)
            {
                _current = result.Catalog;
            }
        }

        return result;
    }

    public FpmPackageCatalog CreateFromDevicePackages(IReadOnlyList<string> packageIds)
    {
        return FpmPackageCatalogLoader.CreateFromDevicePackages(packageIds);
    }
}