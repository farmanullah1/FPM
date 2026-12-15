// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Persistence;
using PCManager.Services.Settings;
using Xunit;

namespace PCManager.Tests;

[CollectionDefinition("Settings", DisableParallelization = true)]
public sealed class SettingsCollection
{
}

/// <summary>
/// Card V9-74: a file written by an older FPM is upgraded after a backup, a file from a newer FPM is
/// never rewritten, and a failed upgrade leaves the original bytes in place.
/// </summary>
[Collection("Settings")]
public sealed class SchemaMigrationTests : IDisposable
{
    private readonly string _root = Path.Combine(
        Path.GetTempPath(),
        "fpm-schema-" + Guid.NewGuid().ToString("N"));

    public SchemaMigrationTests() => Directory.CreateDirectory(_root);

    public void Dispose()
    {
        AppInfo.UseDataFolder(null);

        try
        {
            Directory.Delete(_root, recursive: true);
        }
        catch (IOException)
        {
            // A locked file must not fail the run.
        }
    }

    [Theory]
    [InlineData("{}", 0)]
    [InlineData("{\"schemaVersion\":1}", 1)]
    [InlineData("{\"schemaVersion\":99}", 99)]
    [InlineData("{\"SchemaVersion\":2}", 2)]
    [InlineData("", 0)]
    [InlineData("not json", -1)]
    [InlineData("[1,2]", -1)]
    public void The_version_is_read_or_reported_as_unreadable(string json, int expected)
    {
        Assert.Equal(expected, SchemaMigrations.ReadVersion(json));
    }

    [Fact]
    public void A_successful_upgrade_keeps_a_backup_of_the_original_bytes()
    {
        string path = Path.Combine(_root, "store.json");
        File.WriteAllText(path, "{\"value\":1}");

        bool upgraded = SchemaMigrations.TryUpgrade(
            path,
            1,
            p => File.WriteAllText(p, "{\"schemaVersion\":2,\"value\":1}"),
            out string? backup);

        Assert.True(upgraded);
        Assert.NotNull(backup);
        Assert.Equal("{\"value\":1}", File.ReadAllText(backup!));
        Assert.Contains("schemaVersion", File.ReadAllText(path), StringComparison.Ordinal);
    }

    [Fact]
    public void A_failed_upgrade_restores_the_original_and_still_leaves_the_backup()
    {
        string path = Path.Combine(_root, "store.json");
        const string original = "{\"value\":1}";
        File.WriteAllText(path, original);

        bool upgraded = SchemaMigrations.TryUpgrade(
            path,
            1,
            p =>
            {
                File.WriteAllText(p, "half-written");
                throw new InvalidOperationException("migration failed");
            },
            out string? backup);

        Assert.False(upgraded);
        Assert.Equal(original, File.ReadAllText(path));
        Assert.NotNull(backup);
        Assert.Equal(original, File.ReadAllText(backup!));
    }

    [Fact]
    public void A_legacy_settings_file_is_read_and_stamped_with_the_current_version()
    {
        AppInfo.UseDataFolder(_root);
        File.WriteAllText(AppInfo.SettingsFile, "{\"SmartBoostThresholdPercent\":66}");

        var service = new SettingsService();

        Assert.Equal(66, service.Current.SmartBoostThresholdPercent);
        Assert.Equal(SchemaMigrations.CurrentVersion, service.Current.SchemaVersion);
        Assert.Null(service.LoadNotice);
        Assert.Contains("\"SchemaVersion\": 1", File.ReadAllText(AppInfo.SettingsFile), StringComparison.Ordinal);
        // The backup is named for the version it came from: a 1.0 file has no field, i.e. version 0.
        Assert.True(File.Exists(AppInfo.SettingsFile + ".v0.bak"));
    }

    [Fact]
    public void A_settings_file_from_a_newer_fpm_is_never_rewritten()
    {
        AppInfo.UseDataFolder(_root);
        const string newer = "{\"schemaVersion\":99,\"SmartBoostThresholdPercent\":66}";
        File.WriteAllText(AppInfo.SettingsFile, newer);

        var service = new SettingsService();

        Assert.Equal(75, service.Current.SmartBoostThresholdPercent);
        Assert.NotNull(service.LoadNotice);
        Assert.Contains("newer FPM", service.LoadNotice!, StringComparison.Ordinal);
        Assert.Equal(newer, File.ReadAllText(AppInfo.SettingsFile));
    }

    [Fact]
    public void A_corrupt_settings_file_falls_back_to_defaults_and_says_so()
    {
        AppInfo.UseDataFolder(_root);
        File.WriteAllText(AppInfo.SettingsFile, "{ this is not json");

        var service = new SettingsService();

        Assert.Equal(75, service.Current.SmartBoostThresholdPercent);
        Assert.NotNull(service.LoadNotice);
        Assert.Equal("{ this is not json", File.ReadAllText(AppInfo.SettingsFile));
    }
}
