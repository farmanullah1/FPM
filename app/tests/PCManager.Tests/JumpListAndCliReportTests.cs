// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using PCManager.Core.Navigation;
using PCManager.Core.Windows;
using Xunit;

namespace PCManager.Tests;

public sealed class JumpListAndCliReportTests
{
    [Fact]
    public void JumpListCatalog_ExposesTasks_AndResolvesStartupFlags()
    {
        Assert.Equal(5, JumpListCatalog.Tasks.Count);
        Assert.Contains(JumpListCatalog.Tasks, t => t.Arguments.Contains("--health-check"));
        Assert.Contains(JumpListCatalog.Tasks, t => t.Arguments.Contains("--deep-cleanup"));
        Assert.Contains(JumpListCatalog.Tasks, t => t.Arguments.Contains("--files"));
        Assert.Contains(JumpListCatalog.Tasks, t => t.Arguments.Contains("--tips"));
        Assert.Contains(JumpListCatalog.Tasks, t => t.Arguments.Contains("--toolbar-only"));

        Assert.Equal(FeatureSurfaces.HealthCheck, JumpListCatalog.ResolveStartupSurface(["--health-check"]));
        Assert.Equal(FeatureSurfaces.DeepCleanup, JumpListCatalog.ResolveStartupSurface(["--deep-cleanup"]));
        Assert.Equal(FeatureSurfaces.Files, JumpListCatalog.ResolveStartupSurface(["--files"]));
        Assert.Equal(FeatureSurfaces.Tips, JumpListCatalog.ResolveStartupSurface(["--tips"]));
        Assert.Null(JumpListCatalog.ResolveStartupSurface(["--no-splash"]));

        Assert.Equal("--health-check", JumpListCatalog.ResolveCliFlag(FeatureSurfaces.HealthCheck));
        Assert.Equal("--deep-cleanup", JumpListCatalog.ResolveCliFlag(FeatureSurfaces.DeepCleanup));
        Assert.Equal("--files", JumpListCatalog.ResolveCliFlag(FeatureSurfaces.Files));
        Assert.Equal("--tips", JumpListCatalog.ResolveCliFlag(FeatureSurfaces.Tips));
        Assert.Null(JumpListCatalog.ResolveCliFlag("unknown"));
    }

    [Fact]
    public void JumpListCatalog_RoundTripsAllowListedPipeMessages_AndRejectsUnknownSurfaces()
    {
        string show = JumpListCatalog.BuildShowPipeMessage(null);
        Assert.Equal("SHOW", show);
        Assert.True(JumpListCatalog.TryParseShowPipeMessage(show, out string? plainSurface));
        Assert.Null(plainSurface);

        string health = JumpListCatalog.BuildShowPipeMessage(FeatureSurfaces.HealthCheck);
        Assert.True(JumpListCatalog.TryParseShowPipeMessage(health, out string? parsedHealth));
        Assert.Equal(FeatureSurfaces.HealthCheck, parsedHealth);

        Assert.False(JumpListCatalog.TryParseShowPipeMessage("SHOW:arbitrary", out _));
        Assert.False(JumpListCatalog.TryParseShowPipeMessage("EXIT", out _));
    }

    [Fact]
    public void CleanupCliFormatter_FormatsScanJsonAndMarkdown()
    {
        var scan = new CleanupScanResult
        {
            Items =
            [
                new CleanupCandidate
                {
                    Number = 1,
                    Bytes = 4096,
                    FileCount = 2,
                    Roots = [@"C:\Temp"],
                    Rule = new CleanupRule
                    {
                        Id = "windows.user-temp",
                        Category = "Windows cleanup",
                        Application = "Windows",
                        Name = "User temp",
                        Description = "Temp files",
                        SafetyNote = "Safe",
                        RebuildImpact = "Recreated",
                        Tier = CleanupTier.Safe
                    }
                }
            ]
        };

        string json = CleanupCliFormatter.FormatScanJson(scan);
        using JsonDocument doc = JsonDocument.Parse(json);
        Assert.Equal(1, doc.RootElement.GetProperty("itemCount").GetInt32());
        Assert.Equal(4096L, doc.RootElement.GetProperty("totalBytes").GetInt64());
        Assert.Equal("windows.user-temp", doc.RootElement.GetProperty("items")[0].GetProperty("id").GetString());

        string md = CleanupCliFormatter.FormatScanMarkdown(scan);
        Assert.Contains("# FPM Cleanup Scan", md);
        Assert.Contains("| 1 | Safe | Windows cleanup | User temp |", md);
    }

    [Fact]
    public void CleanupCliFormatter_FormatsReportJsonAndMarkdown()
    {
        var report = new CleanupReport
        {
            Summary = "Cleaned 1 item",
            BytesDeleted = 2048,
            FilesDeleted = 1,
            Items =
            [
                new CleanupItemResult
                {
                    Number = 1,
                    Name = "User temp",
                    PathText = @"C:\Temp\a.tmp",
                    Outcome = CleanupItemOutcome.Deleted,
                    BytesDeleted = 2048,
                    Message = "Deleted 1 file."
                }
            ]
        };

        string json = CleanupCliFormatter.FormatReportJson(report);
        using JsonDocument doc = JsonDocument.Parse(json);
        Assert.Equal("Cleaned 1 item", doc.RootElement.GetProperty("summary").GetString());
        Assert.Equal("DELETED", doc.RootElement.GetProperty("items")[0].GetProperty("outcome").GetString());
        Assert.Equal("User temp", doc.RootElement.GetProperty("items")[0].GetProperty("name").GetString());

        string md = CleanupCliFormatter.FormatReportMarkdown(report);
        Assert.Contains("# FPM Cleanup Report", md);
        Assert.Contains("| 1 | DELETED | User temp |", md);
    }

    [Fact]
    public void NotificationBalloonRoute_MapsEachProducerToOwningSurface()
    {
        NotificationBalloonTarget boost = NotificationBalloonRoute.Resolve(NotificationKind.Boost);
        Assert.Equal("home", boost.PageKey);
        Assert.Null(boost.FeatureSurfaceKey);

        NotificationBalloonTarget health = NotificationBalloonRoute.Resolve(NotificationKind.HealthCheck);
        Assert.Equal(FeatureSurfaces.HealthCheck, health.FeatureSurfaceKey);

        NotificationBalloonTarget cleanup = NotificationBalloonRoute.Resolve(NotificationKind.Cleanup);
        Assert.Equal(FeatureSurfaces.DeepCleanup, cleanup.FeatureSurfaceKey);
    }
}
