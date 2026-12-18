// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Settings;

/// <summary>
/// V8-18: the Settings page is a small set of collapsible sections. Each section owns the words
/// that make every control inside it reachable from the settings search box.
/// </summary>
public static class SettingsSections
{
    public const string General = "general";
    public const string Performance = "performance";
    public const string Rules = "rules";
    public const string Appearance = "appearance";
    public const string Features = "features";
    public const string DesktopToolbar = "desktop-toolbar";
    public const string Cleanup = "cleanup";
    public const string Notifications = "notifications";
    public const string Privacy = "privacy";
    public const string Help = "help";
    public const string About = "about";

    public static IReadOnlyList<Section> All { get; } = new[]
    {
        new Section(
            General,
            "General",
            "start with windows startup sign-in run key restore toolbar at sign-in remember last page launch language english urdu " +
            "splash screen close button tray"),
        new Section(
            Performance,
            "Performance",
            "smart boost memory threshold automatic trim temporary files temp consent ask safe only never " +
            "application usage duration usage tracking performance"),
        new Section(
            Rules,
            "Rules",
            "rules thresholds alerts memory disk startup battery process signature enable disable test now reset " +
            "why did this fire condition fact"),
        new Section(
            Appearance,
            "Appearance",
            "theme system light dark sunlit obsidian appearance reduce motion battery temperature fahrenheit celsius units"),
        new Section(
            Features,
            "Features",
            "windows debloat android debloat opt-in feature text selection toolbar agents preview capture & act " +
            "downloads videos torrents local api mcp server yt-dlp ffmpeg " +
            "hardware sensors temperature admin driver d-043"),
        new Section(
            DesktopToolbar,
            "Desktop toolbar",
            "desktop toolbar floating toolbar show toolbar virtual desktops follows me follow desktop pill toolbar"),
        new Section(
            Cleanup,
            "Cleanup",
            "quarantine retention maximum size quarantine instead of delete restore point cleanup defaults cleanup history " +
            "protected paths whitelist excluded scan delete undo center recovery schedule dry run"),
        new Section(
            Notifications,
            "Notifications",
            "notifications quiet mode quiet hours full screen presentation focus alerts"),
        new Section(
            Privacy,
            "Privacy & data",
            "privacy data logs diagnostics settings file export import portable backup clear history growth " +
            "snapshots working set memory threads handles uptime"),
        new Section(
            Help,
            "Help",
            "help guided tour take the tour again coach marks pin taskbar readiness check data folder log folder " +
            "keyboard shortcuts shortcuts links support"),
        new Section(
            About,
            "About & data",
            "about version build date commit channel licence license gpl third-party notices project repository releases " +
            "report an issue links disclaimer"),
    };

    /// <summary>True when every whitespace-separated token is present in the title or keywords.</summary>
    public static bool Matches(string sectionKey, string? query)
    {
        Section? section = All.FirstOrDefault(item =>
            string.Equals(item.Key, sectionKey, StringComparison.Ordinal));

        if (section is null)
        {
            return false;
        }

        return Matches(section, query);
    }

    public static bool Matches(Section section, string? query)
    {
        if (string.IsNullOrWhiteSpace(query))
        {
            return true;
        }

        string haystack = (section.Title + " " + section.Keywords).ToLowerInvariant();
        string[] tokens = query
            .ToLowerInvariant()
            .Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);

        return tokens.All(haystack.Contains);
    }

    public sealed record Section(string Key, string Title, string Keywords);
}
