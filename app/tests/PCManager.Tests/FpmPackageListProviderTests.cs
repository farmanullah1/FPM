// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Android;
using PCManager.Services.Android;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Tests for FPM's first-party package list provider (V9-93).
/// </summary>
public sealed class FpmPackageListProviderTests
{
    [Fact]
    public async Task LoadEmbedded_returns_built_in_catalog()
    {
        var provider = new FpmPackageListProvider();
        var result = await provider.LoadBuiltInAsync();

        Assert.True(result.Status == FpmPackageLoadStatus.Ready, $"Expected Ready but got {result.Status}: {result.Message}");
        Assert.NotNull(result.Catalog);
        Assert.True(result.Catalog!.Packages.Count > 100); // substantial built-in list
        Assert.Equal("1.0.0", result.Catalog.Version);
        Assert.Equal(FpmPackageListSource.BuiltIn, result.Catalog.Packages[0].Source);
    }

    [Fact]
    public async Task LoadFromFile_invalid_path_returns_failed()
    {
        var provider = new FpmPackageListProvider();
        var result = await provider.LoadFromFileAsync(@"C:\nonexistent\file.json");

        Assert.Equal(FpmPackageLoadStatus.Failed, result.Status);
        Assert.Contains("not found", result.Message);
    }

    [Fact]
    public async Task LoadFromFile_invalid_json_returns_invalid()
    {
        var provider = new FpmPackageListProvider();
        var tempFile = Path.Combine(Path.GetTempPath(), "fpm_test_invalid.json");
        File.WriteAllText(tempFile, "{ not valid json");

        try
        {
            var result = await provider.LoadFromFileAsync(tempFile);

            Assert.Equal(FpmPackageLoadStatus.Invalid, result.Status);
            Assert.Contains("JSON parse error", result.Message);
        }
        finally
        {
            File.Delete(tempFile);
        }
    }

    [Fact]
    public async Task LoadFromFile_valid_json_returns_catalog_with_imported_source()
    {
        var dataDir = Path.Combine(Path.GetTempPath(), "fpm_test_import_" + Guid.NewGuid().ToString("N"));
        var provider = new FpmPackageListProvider(dataDir);
        var json = """
            {
              "version": "1.0.0",
              "sha256": "test",
              "packages": [
                {
                  "id": "com.example.imported",
                  "description": "Imported package",
                  "tier": "Safe",
                  "source": "BuiltIn",
                  "dependencies": [],
                  "labels": ["test"]
                }
              ]
            }
            """;
        var tempFile = Path.Combine(Path.GetTempPath(), "fpm_test_import.json");
        File.WriteAllText(tempFile, json);

        try
        {
            var result = await provider.LoadFromFileAsync(tempFile);

            Assert.Equal(FpmPackageLoadStatus.Ready, result.Status);
            Assert.NotNull(result.Catalog);
            Assert.Single(result.Catalog!.Packages);
            Assert.Equal("com.example.imported", result.Catalog.Packages[0].Id);
            Assert.Equal(FpmPackageListSource.Imported, result.Catalog.Packages[0].Source);
            Assert.True(File.Exists(provider.ImportedListPath));
            Assert.Equal(json, File.ReadAllText(provider.ImportedListPath));
        }
        finally
        {
            File.Delete(tempFile);
            if (Directory.Exists(dataDir))
            {
                Directory.Delete(dataDir, true);
            }
        }
    }

    [Fact]
    public async Task LoadFromFile_UAD_array_maps_tiers_dedupes_and_stores_copy()
    {
        var dataDir = Path.Combine(Path.GetTempPath(), "fpm_test_uad_" + Guid.NewGuid().ToString("N"));
        var provider = new FpmPackageListProvider(dataDir);
        var json = """
            [
              { "id": "com.example.a", "list": "Oem", "description": "First", "removal": "Recommended", "labels": ["oem"] },
              { "id": "com.example.a", "list": "Oem", "description": "Second", "removal": "Recommended" },
              { "id": "com.example.b", "list": "Aosp", "removal": "Unsafe" }
            ]
            """;
        var tempFile = Path.Combine(Path.GetTempPath(), "fpm_test_uad.json");
        File.WriteAllText(tempFile, json);

        try
        {
            var result = await provider.LoadFromFileAsync(tempFile);

            Assert.Equal(FpmPackageLoadStatus.Ready, result.Status);
            Assert.NotNull(result.Catalog);
            Assert.Equal(2, result.Catalog!.Packages.Count);
            Assert.All(result.Catalog.Packages, p => Assert.Equal(FpmPackageListSource.Imported, p.Source));
            Assert.Equal("Second", result.Catalog.ById["com.example.a"].Description);
            Assert.Equal(FpmRemovalTier.Safe, result.Catalog.ById["com.example.a"].Tier);
            Assert.Equal("No description yet", result.Catalog.ById["com.example.b"].Description);
            Assert.Equal(FpmRemovalTier.Critical, result.Catalog.ById["com.example.b"].Tier);
            Assert.True(File.Exists(provider.ImportedListPath));
            Assert.Equal(json, File.ReadAllText(provider.ImportedListPath));
            Assert.Contains("saved a copy", result.Message);
        }
        finally
        {
            File.Delete(tempFile);
            if (Directory.Exists(dataDir))
            {
                Directory.Delete(dataDir, true);
            }
        }
    }

    [Fact]
    public async Task LoadFromFile_UAD_array_invalid_tier_returns_invalid()
    {
        var dataDir = Path.Combine(Path.GetTempPath(), "fpm_test_uad_bad_" + Guid.NewGuid().ToString("N"));
        var provider = new FpmPackageListProvider(dataDir);
        var tempFile = Path.Combine(Path.GetTempPath(), "fpm_test_uad_bad.json");
        File.WriteAllText(tempFile, """[{"id":"com.example.c","description":"x","removal":"Bogus"}]""");

        try
        {
            var result = await provider.LoadFromFileAsync(tempFile);

            Assert.Equal(FpmPackageLoadStatus.Invalid, result.Status);
            Assert.Contains("unknown removal tier", result.Message);
            Assert.False(File.Exists(provider.ImportedListPath));
        }
        finally
        {
            File.Delete(tempFile);
            if (Directory.Exists(dataDir))
            {
                Directory.Delete(dataDir, true);
            }
        }
    }

    [Fact]
    public async Task LoadFromFile_UAD_array_missing_removal_returns_invalid()
    {
        var dataDir = Path.Combine(Path.GetTempPath(), "fpm_test_uad_missing_" + Guid.NewGuid().ToString("N"));
        var provider = new FpmPackageListProvider(dataDir);
        var tempFile = Path.Combine(Path.GetTempPath(), "fpm_test_uad_missing.json");
        File.WriteAllText(tempFile, """[{"id":"com.example.d"}]""");

        try
        {
            var result = await provider.LoadFromFileAsync(tempFile);

            Assert.Equal(FpmPackageLoadStatus.Invalid, result.Status);
            Assert.Contains("removal", result.Message);
        }
        finally
        {
            File.Delete(tempFile);
            if (Directory.Exists(dataDir))
            {
                Directory.Delete(dataDir, true);
            }
        }
    }

    [Fact]
    public void CreateFromDevicePackages_creates_catalog_with_device_source()
    {
        var provider = new FpmPackageListProvider();
        var devicePackages = new[] { "com.example.one", "com.example.two", "com.example.one" }; // duplicate
        var catalog = provider.CreateFromDevicePackages(devicePackages);

        Assert.Equal(2, catalog.Packages.Count); // deduplicated
        Assert.All(catalog.Packages, p => Assert.Equal(FpmPackageListSource.Device, p.Source));
        Assert.All(catalog.Packages, p => Assert.Equal(FpmRemovalTier.Unlisted, p.Tier));
    }
}