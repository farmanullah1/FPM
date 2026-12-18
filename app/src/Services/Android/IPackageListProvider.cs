// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Android;

namespace PCManager.Services.Android;

/// <summary>
/// Provides access to FPM's first-party package catalog. Loads the built-in starter list
/// (from Android public docs + PackageDenylist) and supports importing user-provided lists.
/// No network access - the user obtains community lists themselves and imports them explicitly.
/// </summary>
public interface IPackageListProvider
{
    /// <summary>The currently loaded catalog, or null if not yet loaded.</summary>
    FpmPackageCatalog? Current { get; }

    /// <summary>Loads the built-in FPM starter list.</summary>
    Task<FpmPackageLoadResult> LoadBuiltInAsync(CancellationToken cancellationToken = default);

    /// <summary>Loads a package list from a user-provided JSON file.</summary>
    Task<FpmPackageLoadResult> LoadFromFileAsync(string path, CancellationToken cancellationToken = default);

    /// <summary>Creates a catalog from device package IDs (for discovery, not recommendations).</summary>
    FpmPackageCatalog CreateFromDevicePackages(IReadOnlyList<string> packageIds);
}