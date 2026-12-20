// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Windows;

/// <summary>Shape preset for a feature window (§7.6).</summary>
public enum FeaturePreset
{
    Portrait,
    Landscape
}

/// <summary>
/// One feature surface that can live in a <c>FeatureWindow</c>: a stable key, its header copy and
/// the preset that decides its first size. Kept in Core so the rules can be tested without a desktop.
/// </summary>
public sealed record FeatureSurface(
    string Key,
    string Title,
    string Subtitle,
    string IconKey,
    FeaturePreset Preset,
    bool OwnChrome = false,
    double MinWidth = 420,
    double MinHeight = 400)
{
    public double Width => Preset == FeaturePreset.Portrait ? 560 : 940;

    public double Height => Preset == FeaturePreset.Portrait ? 760 : 560;

    /// <summary>SH-05: feature windows read "FPM - {Feature}".</summary>
    public string WindowTitle => $"FPM - {Title}";
}

/// <summary>The feature windows FPM ships today. Adding one here is the only registration needed.</summary>
public static class FeatureSurfaces
{
    public const string HealthCheck = "health-check";

    public const string DeepCleanup = "deep-cleanup";

    public const string HealthScore = "health-score";

    public const string GrowthWatch = "growth-watch";

    /// <summary>§7.4: the Process page's Pop-out; the same view and view model as the page.</summary>
    public const string Process = "process";

    public const string Startup = "startup";

    public const string DiskAnalysis = "disk-analysis";

    public const string Troubleshoot = "troubleshoot";

    public const string Files = "files";

    /// <summary>V9-82: the Downloads page's Pop-out.</summary>
    public const string Downloads = "downloads";

    public const string DeepUninstall = "deep-uninstall";

    public const string AppUpdates = "app-updates";

    /// <summary>HM-01: every local tip in one window.</summary>
    public const string Tips = "tips";

    /// <summary>V9-12: the Audio Guard page's Pop-out.</summary>
    public const string AudioGuard = "audio-guard";

    public static IReadOnlyList<FeatureSurface> All { get; } = new[]
    {
        // §7.1: landscape, its own rail and header, so the shared feature header is not used.
        new FeatureSurface(
            HealthCheck,
            "Health check",
            "Seven read-only checks across this PC",
            "HealthCheck",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 640,
            MinHeight: 480),
        // §7.3: portrait, its own header with the drive chip and the mode chooser.
        new FeatureSurface(
            DeepCleanup,
            "Deep cleanup",
            "Scan, review, then one confirm",
            "DeepCleanup",
            FeaturePreset.Portrait,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 640),
        new FeatureSurface(
            HealthScore,
            "Health score",
            "Every deduction, and what fixes it",
            "HealthCheck",
            FeaturePreset.Portrait),
        // HM-01: the tip card's "more tips" link lands here; FPM's own copy, no external page.
        new FeatureSurface(
            Tips,
            "Tips",
            "Twelve things worth knowing about this PC",
            "Tips",
            FeaturePreset.Portrait),
        new FeatureSurface(
            GrowthWatch,
            "Growth watch",
            "Free-space snapshots and forecasts",
            "Storage",
            FeaturePreset.Landscape),
        // §7.4: the Process page brings its own header and tabs, so the shared header is not used.
        new FeatureSurface(
            Process,
            "Process",
            "Apps, background and memory",
            "ProcessList",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        new FeatureSurface(
            Startup,
            "Startup",
            "Apps that start with Windows",
            "StartupApps",
            FeaturePreset.Portrait,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        new FeatureSurface(
            Troubleshoot,
            "Troubleshoot",
            "Explain, preview, confirm and run",
            "Shield",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 640,
            MinHeight: 480),
        new FeatureSurface(
            DiskAnalysis,
            "Disk analysis",
            "Map, treemap, growth and drive health",
            "DiskAnalysis",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 640,
            MinHeight: 480),
        new FeatureSurface(
            Files,
            "Files",
            "Downloads, large files and duplicates",
            "Storage",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        // V9-82: the queue, its own header and list, so the shared feature header is not used.
        new FeatureSurface(
            Downloads,
            "Downloads",
            "Queue, speed and finished files",
            "Storage",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        // V9-12: the off-by-default Audio Guard page, its own header like Files and Downloads.
        new FeatureSurface(
            AudioGuard,
            "Audio Guard",
            "Earphone guard, battery and rules",
            "Protection",
            FeaturePreset.Landscape,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        new FeatureSurface(
            DeepUninstall,
            "Deep uninstall",
            "Uninstall and review leftovers",
            "DeepUninstall",
            FeaturePreset.Portrait,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
        new FeatureSurface(
            AppUpdates,
            "App updates",
            "winget upgrade check",
            "WindowsUpdate",
            FeaturePreset.Portrait,
            OwnChrome: true,
            MinWidth: 460,
            MinHeight: 480),
    };

    public static FeatureSurface? Find(string key) =>
        All.FirstOrDefault(surface => string.Equals(surface.Key, key, StringComparison.Ordinal));
}

/// <summary>
/// Where a feature window opens. Saved placement is per monitor and DPI like the main window, but
/// keyed per surface so each window remembers its own size; the first open is centred on the owner.
/// </summary>
public static class FeatureWindowPlacement
{
    public static WindowBounds Default(
        FeatureSurface surface,
        double workLeft,
        double workTop,
        double workWidth,
        double workHeight)
    {
        double width = Math.Min(surface.Width, Math.Max(surface.MinWidth, workWidth));
        double height = Math.Min(surface.Height, Math.Max(surface.MinHeight, workHeight));

        return new WindowBounds
        {
            Left = workLeft + ((workWidth - width) / 2),
            Top = workTop + ((workHeight - height) / 2),
            Width = width,
            Height = height,
        };
    }

    /// <summary>
    /// Saved placement for this surface on this monitor, clamped into the work area; the centred
    /// default when nothing has been saved yet.
    /// </summary>
    public static WindowBounds Resolve(
        IReadOnlyDictionary<string, WindowBounds>? saved,
        FeatureSurface surface,
        string monitorDevice,
        uint dpi,
        double workLeft,
        double workTop,
        double workWidth,
        double workHeight)
    {
        WindowBounds desired = (saved is null ? null : WindowBoundsTable.Resolve(saved, monitorDevice, dpi))
            ?? Default(surface, workLeft, workTop, workWidth, workHeight);

        return WindowBoundsTable.Clamp(
            desired,
            workLeft,
            workTop,
            workWidth,
            workHeight,
            surface.MinWidth,
            surface.MinHeight);
    }
}
