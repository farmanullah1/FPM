// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Android;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class AndroidPackageRowTests
{
    [Fact]
    public void Row_exposes_metadata_and_selection_change()
    {
        var package = new AndroidPackage(
            "com.example.app",
            PackageState.Enabled,
            true,
            new FpmPackageEntry(
                "com.example.app",
                "Example package",
                FpmRemovalTier.Advanced,
                FpmPackageListSource.BuiltIn,
                Array.Empty<string>(),
                Array.Empty<string>(),
                Array.Empty<string>()));
        var row = new AndroidPackageRow(package);
        bool changed = false;
        row.SelectionChanged += () => changed = true;

        row.IsSelected = true;

        Assert.True(changed);
        Assert.Equal("com.example.app", row.Id);
        Assert.Equal("BuiltIn", row.ListText);
        Assert.Equal("Advanced", row.TierText);
        Assert.Equal("Enabled", row.StateText);
        Assert.Equal("Example package", row.Description);
    }

    [Theory]
    [InlineData("com.android.systemui")]
    [InlineData("com.android.settings")]
    public void Critical_rows_are_denied(string id)
    {
        var row = new AndroidPackageRow(
            new AndroidPackage(id, PackageState.Enabled, true, null));

        Assert.True(row.Package.IsDenylisted());
    }

    [Fact]
    public void Expert_metadata_is_denied()
    {
        var package = new AndroidPackage(
            "com.example.expert",
            PackageState.Enabled,
            false,
            new FpmPackageEntry(
                "com.example.expert",
                "Expert package",
                FpmRemovalTier.Expert,
                FpmPackageListSource.BuiltIn,
                Array.Empty<string>(),
                Array.Empty<string>(),
                Array.Empty<string>()));

        Assert.True(package.IsDenylisted());
    }
}