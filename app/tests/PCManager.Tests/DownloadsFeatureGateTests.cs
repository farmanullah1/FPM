// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

public sealed class DownloadsFeatureGateTests
{
    [Fact]
    public void Downloads_features_are_off_by_default()
    {
        var settings = new AppSettings();

        Assert.False(settings.DownloadsVideosEnabled);
        Assert.False(settings.DownloadsTorrentsEnabled);
        Assert.False(settings.DownloadsLocalApiEnabled);
        Assert.False(settings.DownloadsMcpEnabled);
        Assert.False(settings.DownloadsVideosExplainerSeen);
        Assert.False(settings.DownloadsTorrentsExplainerSeen);
        Assert.False(settings.DownloadsLocalApiExplainerSeen);
        Assert.False(settings.DownloadsMcpExplainerSeen);
        Assert.False(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsTorrentsEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsLocalApiEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsMcpEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(settings));
    }

    [Fact]
    public void Downloads_disabled_cli_refusal_names_settings_and_exits_three()
    {
        var settings = new AppSettings();

        Assert.Equal(3, DownloadsFeatureGate.DisabledExitCode);
        Assert.Equal("Downloads features are turned off in Settings → Features → Downloads.",
            DownloadsFeatureGate.DisabledMessage);
        Assert.False(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsTorrentsEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsLocalApiEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsMcpEnabled(settings));
    }

    [Fact]
    public void Downloads_each_feature_enables_independently()
    {
        var settings = new AppSettings { DownloadsVideosEnabled = true };

        Assert.True(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsTorrentsEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsLocalApiEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsMcpEnabled(settings));
        Assert.True(DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(settings));

        settings = new AppSettings { DownloadsTorrentsEnabled = true };
        Assert.True(DownloadsFeatureGate.IsTorrentsEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.True(DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(settings));

        settings = new AppSettings { DownloadsLocalApiEnabled = true };
        Assert.True(DownloadsFeatureGate.IsLocalApiEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.True(DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(settings));

        settings = new AppSettings { DownloadsMcpEnabled = true };
        Assert.True(DownloadsFeatureGate.IsMcpEnabled(settings));
        Assert.False(DownloadsFeatureGate.IsVideosEnabled(settings));
        Assert.True(DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(settings));
    }

    [Fact]
    public void Settings_view_wires_every_downloads_explainer_and_command()
    {
        string root = RepoRoot();
        string xaml = File.ReadAllText(
            Path.Combine(root, "app", "src", "PCManager", "Views", "SettingsFeaturesView.xaml"));

        foreach (string feature in new[] { "Videos", "Torrents", "LocalApi", "Mcp" })
        {
            Assert.Contains($"IsDownloads{feature}Enabled", xaml);
            Assert.Contains($"IsDownloads{feature}ExplainerOpen", xaml);
            Assert.Contains($"TurnOnDownloads{feature}Command", xaml);
            Assert.Contains($"CancelDownloads{feature}Command", xaml);
        }

        string resx = File.ReadAllText(
            Path.Combine(root, "app", "src", "PCManager", "Properties", "Strings.resx"));
        Assert.DoesNotContain("bundled yt-dlp", resx, StringComparison.OrdinalIgnoreCase);
        Assert.Contains("does not bundle", resx, StringComparison.OrdinalIgnoreCase);
    }

    private static string RepoRoot()
    {
        DirectoryInfo? directory = new(AppContext.BaseDirectory);

        while (directory is not null &&
               !File.Exists(Path.Combine(directory.FullName, "app", "PCManager.sln")))
        {
            directory = directory.Parent;
        }

        return directory?.FullName
            ?? throw new DirectoryNotFoundException("Could not locate the repository root.");
    }
}
