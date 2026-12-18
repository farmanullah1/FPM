// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Android;

namespace PCManager.Services.Android;

/// <summary>
/// FPM's first-party package list provider. Loads the built-in starter list and supports
/// importing user-provided lists. No network access - the user obtains community lists
/// themselves and imports them explicitly (V9-93).
/// </summary>
public sealed class FpmPackageListProvider : IPackageListProvider
{
    private FpmPackageCatalog? _current;
    private readonly object _gate = new();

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