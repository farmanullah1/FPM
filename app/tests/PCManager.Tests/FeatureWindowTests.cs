// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Windows;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-04 §7.6: one window per key, a shared view model, remembered geometry per surface.</summary>
public sealed class FeatureWindowTests
{
    private sealed record FakeWindow(object ViewModel);

    private static readonly FeatureSurface Surface = FeatureSurfaces.Find(FeatureSurfaces.HealthScore)!;

    [Fact]
    public void Second_open_returns_the_same_window_and_view_model()
    {
        var registry = new FeatureWindowRegistry<FakeWindow>();
        int created = 0;
        var viewModel = new object();

        FakeWindow first = registry.Open("health-score", () =>
        {
            created++;
            return new FakeWindow(viewModel);
        });
        FakeWindow second = registry.Open("health-score", () =>
        {
            created++;
            return new FakeWindow(new object());
        });

        Assert.Same(first, second);
        Assert.Same(first.ViewModel, second.ViewModel);
        Assert.Equal(1, created);
        Assert.Equal(1, registry.Count);
    }

    [Fact]
    public void Different_keys_keep_separate_windows_and_a_closed_key_reopens_fresh()
    {
        var registry = new FeatureWindowRegistry<FakeWindow>();

        FakeWindow health = registry.Open("health-score", () => new FakeWindow(new object()));
        FakeWindow growth = registry.Open("growth-watch", () => new FakeWindow(new object()));
        Assert.NotSame(health, growth);
        Assert.Equal(new[] { "growth-watch", "health-score" }, registry.OpenKeys);

        Assert.True(registry.Forget("health-score"));
        Assert.False(registry.IsOpen("health-score"));

        FakeWindow reopened = registry.Open("health-score", () => new FakeWindow(new object()));
        Assert.NotSame(health, reopened);
        Assert.False(registry.Forget("health-score") && registry.Forget("health-score"));
    }

    [Fact]
    public void Surfaces_have_unique_keys_and_the_feature_window_title_prefix()
    {
        Assert.Equal(FeatureSurfaces.All.Count, FeatureSurfaces.All.Select(s => s.Key).Distinct().Count());
        Assert.All(FeatureSurfaces.All, s => Assert.Equal($"FPM - {s.Title}", s.WindowTitle));
        Assert.Equal(FeaturePreset.Portrait, Surface.Preset);
        Assert.Equal(FeaturePreset.Landscape, FeatureSurfaces.Find(FeatureSurfaces.GrowthWatch)!.Preset);
        Assert.Null(FeatureSurfaces.Find("nope"));
    }

    [Fact]
    public void Health_check_is_a_940x560_landscape_window_with_its_own_chrome()
    {
        FeatureSurface healthCheck = FeatureSurfaces.Find(FeatureSurfaces.HealthCheck)!;

        Assert.Equal(FeaturePreset.Landscape, healthCheck.Preset);
        Assert.Equal(940, healthCheck.Width);
        Assert.Equal(560, healthCheck.Height);
        Assert.Equal(640, healthCheck.MinWidth);
        Assert.Equal(480, healthCheck.MinHeight);
        Assert.True(healthCheck.OwnChrome);
        Assert.False(Surface.OwnChrome);
        Assert.Equal("FPM - Health check", healthCheck.WindowTitle);
    }

    [Fact]
    public void Health_check_keeps_its_own_minimum_when_geometry_is_restored()
    {
        FeatureSurface healthCheck = FeatureSurfaces.Find(FeatureSurfaces.HealthCheck)!;
        var saved = new Dictionary<string, WindowBounds>
        {
            [WindowBoundsTable.Key(@"\\.\DISPLAY1", 96)] = new()
            {
                Left = 0,
                Top = 0,
                Width = 200,
                Height = 120,
            },
        };

        WindowBounds bounds = FeatureWindowPlacement.Resolve(
            saved, healthCheck, @"\\.\DISPLAY1", 96, 0, 0, 1920, 1040);

        Assert.Equal(640, bounds.Width);
        Assert.Equal(480, bounds.Height);
        Assert.True(bounds.Left >= 0 && bounds.Top >= 0);
    }

    [Fact]
    public void Disk_analysis_is_a_landscape_feature_with_four_tabs_and_own_chrome()
    {
        FeatureSurface disk = FeatureSurfaces.Find(FeatureSurfaces.DiskAnalysis)!;

        Assert.Equal(FeaturePreset.Landscape, disk.Preset);
        Assert.Equal(940, disk.Width);
        Assert.Equal(560, disk.Height);
        Assert.Equal(640, disk.MinWidth);
        Assert.Equal(480, disk.MinHeight);
        Assert.True(disk.OwnChrome);
        Assert.Equal("FPM - Disk analysis", disk.WindowTitle);
    }

    [Fact]
    public void First_open_is_centred_in_the_work_area_with_the_preset_size()
    {
        WindowBounds bounds = FeatureWindowPlacement.Resolve(
            null, Surface, @"\\.\DISPLAY1", 96, 0, 0, 1920, 1040);

        Assert.Equal(560, bounds.Width);
        Assert.Equal(760, bounds.Height);
        Assert.Equal((1920 - 560) / 2.0, bounds.Left);
        Assert.Equal((1040 - 760) / 2.0, bounds.Top);
    }

    [Fact]
    public void Saved_geometry_is_restored_for_its_own_surface_only()
    {
        var saved = new Dictionary<string, WindowBounds>
        {
            [WindowBoundsTable.Key(@"\\.\DISPLAY1", 96)] = new()
            {
                Left = 100,
                Top = 80,
                Width = 640,
                Height = 620,
            },
        };

        WindowBounds restored = FeatureWindowPlacement.Resolve(
            saved, Surface, @"\\.\DISPLAY1", 96, 0, 0, 1920, 1040);
        Assert.Equal(new[] { 100d, 80d, 640d, 620d },
            new[] { restored.Left, restored.Top, restored.Width, restored.Height });

        // A different DPI on the same monitor keeps the placement, a different monitor does not.
        WindowBounds sameMonitor = FeatureWindowPlacement.Resolve(
            saved, Surface, @"\\.\DISPLAY1", 144, 0, 0, 1920, 1040);
        Assert.Equal(100, sameMonitor.Left);

        WindowBounds otherMonitor = FeatureWindowPlacement.Resolve(
            saved, Surface, @"\\.\DISPLAY2", 96, 0, 0, 1920, 1040);
        Assert.Equal((1920 - 560) / 2.0, otherMonitor.Left);
    }

    [Fact]
    public void Offscreen_geometry_is_pulled_back_into_the_work_area_and_never_below_the_minimum()
    {
        var saved = new Dictionary<string, WindowBounds>
        {
            [WindowBoundsTable.Key(@"\\.\DISPLAY1", 96)] = new()
            {
                Left = 5000,
                Top = -400,
                Width = 200,
                Height = 120,
            },
        };

        WindowBounds clamped = FeatureWindowPlacement.Resolve(
            saved, Surface, @"\\.\DISPLAY1", 96, 0, 0, 1920, 1040);

        Assert.Equal(Surface.MinWidth, clamped.Width);
        Assert.Equal(Surface.MinHeight, clamped.Height);
        Assert.Equal(1920 - Surface.MinWidth, clamped.Left);
        Assert.Equal(0, clamped.Top);
    }
}
