// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Windows;

namespace PCManager.Core.Models;

/// <summary>What a tray route opens.</summary>
public enum TrayRouteKind
{
    Page = 0,
    Window = 1,
}

/// <summary>One leaf in the tray menu, kept in Core so every surface can be tested without a desktop.</summary>
public sealed record TrayRoute(string Label, string Key, TrayRouteKind Kind, string IconKey);

/// <summary>
/// V8-20: the tray exposes every in-app page and every feature window that exists, not only the
/// routes that happened to be added first. Debloat remains conditional on its feature gate.
/// </summary>
public static class TrayRoutes
{
    public static IReadOnlyList<TrayRoute> Pages { get; } = new[]
    {
        new TrayRoute("Home", "home", TrayRouteKind.Page, "Home"),
        new TrayRoute("Protection", "protection", TrayRouteKind.Page, "Protection"),
        new TrayRoute("Storage", "storage", TrayRouteKind.Page, "Storage"),
        new TrayRoute("Apps", "apps", TrayRouteKind.Page, "Apps"),
        new TrayRoute("Process", "process", TrayRouteKind.Page, "ProcessList"),
        new TrayRoute("Memory (Process tab)", "memory", TrayRouteKind.Page, "Memory"),
        new TrayRoute("Startup", "startup", TrayRouteKind.Page, "StartupApps"),
        new TrayRoute("Files", "files", TrayRouteKind.Page, "Storage"),
        new TrayRoute("Downloads", "downloads", TrayRouteKind.Page, "Storage"),
        new TrayRoute("Deep uninstall", "deep-uninstall", TrayRouteKind.Page, "DeepUninstall"),
        new TrayRoute("App updates", "app-updates", TrayRouteKind.Page, "WindowsUpdate"),
        new TrayRoute("Troubleshoot", "troubleshoot", TrayRouteKind.Page, "Shield"),
        new TrayRoute("Restore", "restore", TrayRouteKind.Page, "Restore"),
        new TrayRoute("Agents", "agents", TrayRouteKind.Page, "Agents"),
        new TrayRoute("AI Tools", "toolbox", TrayRouteKind.Page, "Toolbar"),
        new TrayRoute("Debloat", "debloat", TrayRouteKind.Page, "Debloat"),
        new TrayRoute("Audio Guard", "audio-guard", TrayRouteKind.Page, "Protection"),
        new TrayRoute("Settings", "settings", TrayRouteKind.Page, "Settings"),
        new TrayRoute("Feedback", "feedback", TrayRouteKind.Page, "Feedback"),
    };

    public static IReadOnlyList<TrayRoute> Windows { get; } = FeatureSurfaces.All
        .Select(surface => new TrayRoute(
            surface.Title,
            surface.Key,
            TrayRouteKind.Window,
            surface.IconKey))
        .ToArray();

    public static IReadOnlyList<TrayRoute> All { get; } =
        Pages.Concat(Windows).ToArray();
}
