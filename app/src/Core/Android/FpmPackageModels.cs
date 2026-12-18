// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Android;

/// <summary>
/// Source of the package list entry.
/// </summary>
public enum FpmPackageListSource
{
    /// <summary>Built-in FPM starter list (first-party, from Android public docs).</summary>
    BuiltIn,

    /// <summary>User-imported list from a community file they obtained themselves.</summary>
    Imported,

    /// <summary>Discovered on the connected device via `pm list packages`.</summary>
    Device,
}

/// <summary>
/// Safety tier for package removal (FPM's own ladder, inspired by UAD's idea).
/// </summary>
public enum FpmRemovalTier
{
    /// <summary>Known safe to disable/uninstall for most users (e.g., carrier bloat, optional Google apps).</summary>
    Safe,

    /// <summary>Advanced: may affect some features, review before acting.</summary>
    Advanced,

    /// <summary>Expert only: can cause instability if used incorrectly, requires typed confirmation.</summary>
    Expert,

    /// <summary>Critical system package - never offered for removal (handled by PackageDenylist).</summary>
    Critical,

    /// <summary>No recommendation available.</summary>
    Unlisted,
}

/// <summary>
/// One package entry in FPM's first-party list.
/// </summary>
public sealed record FpmPackageEntry(
    string Id,
    string Description,
    FpmRemovalTier Tier,
    FpmPackageListSource Source,
    IReadOnlyList<string> Dependencies = null!,
    IReadOnlyList<string> NeededBy = null!,
    IReadOnlyList<string> Labels = null!)
{
    public IReadOnlyList<string> Dependencies { get; } = Dependencies ?? Array.Empty<string>();

    public IReadOnlyList<string> NeededBy { get; } = NeededBy ?? Array.Empty<string>();

    public IReadOnlyList<string> Labels { get; } = Labels ?? Array.Empty<string>();

    public string TierText => Tier.ToString();

    public string SourceText => Source.ToString();
}

/// <summary>
/// A catalog of FPM package entries.
/// </summary>
public sealed record FpmPackageCatalog(
    IReadOnlyList<FpmPackageEntry> Packages,
    string Version,
    string Sha256)
{
    public IReadOnlyDictionary<string, FpmPackageEntry> ById { get; } =
        Packages.ToDictionary(package => package.Id, StringComparer.Ordinal);

    public int Count(FpmRemovalTier tier) => Packages.Count(package => package.Tier == tier);

    public int Count(FpmPackageListSource source) => Packages.Count(package => package.Source == source);
}

/// <summary>
/// Result of loading/parsing a package list.
/// </summary>
public sealed record FpmPackageLoadResult(
    FpmPackageLoadStatus Status,
    string Message,
    FpmPackageCatalog? Catalog);

/// <summary>
/// Status of a package list load operation.
/// </summary>
public enum FpmPackageLoadStatus
{
    Ready,
    Invalid,
    Failed,
}