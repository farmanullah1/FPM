// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Help;

/// <summary>Short contextual help for one in-app page. No remote content and no fake claims.</summary>
public sealed record HelpTopic(string Title, string Summary, IReadOnlyList<string> Points);

/// <summary>
/// V8-19 §15: the "?" sheet content. Keys mirror <c>PageKeys</c>; the shell resolves the current
/// page's key so every page has help without a second navigation surface.
/// </summary>
public static class HelpCatalog
{
    private static readonly IReadOnlyDictionary<string, HelpTopic> Topics =
        new Dictionary<string, HelpTopic>(StringComparer.Ordinal)
        {
            ["home"] = new(
                "Home",
                "The everyday starting point: Boost, a read-only health check and the main cleanup routes.",
                new[]
                {
                    "Boost frees memory and can release safe temp files; it never runs on a timer unless Smart Boost is on.",
                    "Health check measures seven areas and explains each deduction. It only reads.",
                    "Every cleanup route opens a review first; nothing is removed from Home.",
                }),
            ["process"] = new(
                "Process",
                "Apps, background processes and memory in one list, with live measurements.",
                new[]
                {
                    "End asks the app to close first. The forced End task is offered only after it is still running.",
                    "Windows and FPM processes are protected and cannot be ended here.",
                    "CPU is sampled over time; a first reading may show as unavailable rather than zero.",
                }),
            ["protection"] = new(
                "Protection",
                "Defender, Windows Update and the typed Troubleshoot repairs, with real status readings.",
                new[]
                {
                    "Status banners name the item Windows reports, not a guessed state.",
                    "Troubleshoot shows the exact command before it runs and confirms elevated actions.",
                    "A declined UAC prompt is reported as skipped, not as success.",
                }),
            ["troubleshoot"] = new(
                "Troubleshoot",
                "Category cards for the documented typed repairs. Nothing runs from the page without a confirmation.",
                new[]
                {
                    "SFC, DISM, service restarts and the online disk scan use the closed helper protocol.",
                    "Long repairs report progress and stay cancellable where the tool allows it.",
                    "Results are recorded in FPM's app log, and each fix explains what it changes.",
                }),
            ["storage"] = new(
                "Storage",
                "Drive readings and the cleanup, Downloads, large-file, duplicate and disk-analysis routes.",
                new[]
                {
                    "Disk analysis is read-only and lazy-loads each tab.",
                    "Cleanup scans are read-only until the review and single Confirm.",
                    "An unreadable category or drive says Unavailable with its reason instead of showing zero.",
                }),
            ["apps"] = new(
                "Apps",
                "The hub for Process management, Deep uninstall, Startup apps and App updates.",
                new[]
                {
                    "Deep uninstall reads the real uninstall registry and asks before removing anything.",
                    "Startup entries keep an undo route for the last successful change.",
                    "App updates runs one typed winget command per ticked package after confirmation.",
                }),
            ["deep-uninstall"] = new(
                "Deep uninstall",
                "Installed apps with search, real size/date sorting and a details sheet.",
                new[]
                {
                    "Leftovers are reviewed after the uninstall; nothing is deleted automatically.",
                    "The publisher and signer come from the executable's real signature.",
                    "Last-used stays Unavailable until the local usage tracker is enabled and measured.",
                }),
            ["startup"] = new(
                "Startup",
                "Real startup entries, filters, boot duration and the New baseline.",
                new[]
                {
                    "Toggles revert on failure and keep an Undo toast for the last change.",
                    "New entries are measured against the baseline you established.",
                    "Per-app impact is not measured by Windows and stays marked unavailable.",
                }),
            ["files"] = new(
                "Files",
                "Downloads, large files and duplicate groups with one shared selection bar.",
                new[]
                {
                    "Large-file scans use the selected drive and the real size threshold.",
                    "Duplicate groups use full SHA-256 and keep the oldest copy.",
                    "The only removal route is the Recycle Bin review; a group's last copy is refused.",
                }),
            ["downloads"] = new(
                "Downloads",
                "The download engine's own queue, with the reason whenever it cannot be read.",
                new[]
                {
                    "FPM starts the engine itself; a missing engine names the file to reinstall, never an empty list.",
                    "Speed, size and state come from the engine every time the page is read.",
                    "A size the server never sent is shown as unavailable, not as 0 %.",
                }),
            ["app-updates"] = new(
                "App updates",
                "A read-only winget upgrade list, then one typed update per package you tick.",
                new[]
                {
                    "A missing or unreadable winget shows Unavailable, not an empty list.",
                    "Packages update only after the confirmation sheet.",
                    "No silent or background update runs.",
                }),
            ["restore"] = new(
                "Restore",
                "Default-setting drift, the combined undo timeline and restore-point state.",
                new[]
                {
                    "Keep current accepts a changed default as the new baseline.",
                    "Undo rows use the existing journals and snapshots; owner-specific items say so.",
                    "Creating a restore point requires an explicit confirmation and elevation.",
                }),
            ["agents"] = new(
                "Agents",
                "The preview surface for AI agents, local caches and the optional Windows Sandbox.",
                new[]
                {
                    "Discovery is read-only and never reads agent configs, tokens or chats.",
                    "Clean cache opens the filtered Deep cleanup review; nothing is deleted here.",
                    "Windows Home cannot run Sandbox, and the page says so instead of pretending.",
                }),
            ["toolbox"] = new(
                "AI Toolbox",
                "Local utilities, the AI tool grid and the desktop-toolbar controls.",
                new[]
                {
                    "Hashing, image conversion, OCR, color picking and unit tables run locally.",
                    "Browser fallbacks are labelled; they are not presented as local tools.",
                    "Right-click a tool to pin or hide it; the toolbar editor keeps one ring and three lines.",
                }),
            ["debloat"] = new(
                "Debloat",
                "Windows tweaks and Android packages behind the feature gate.",
                new[]
                {
                    "Both modules are off until enabled in Settings → Features.",
                    "Every change is planned and reviewed with its typed action and undo data.",
                    "Unsupported or protected items stay disabled with the reason shown.",
                }),
            ["audio-guard"] = new(
                "Audio Guard",
                "An off-by-default earphone guard with honest battery, rules, history and undo.",
                new[]
                {
                    "Audio Guard is off and hidden until enabled in Settings → Features.",
                    "The battery card shows measured parts or Unavailable with the reason.",
                    "Only rules you enable can mute or cap; Undo restores what FPM muted.",
                }),
            ["feedback"] = new(
                "Feedback",
                "A local form, a redacted diagnostic preview and a pre-filled GitHub issue you submit yourself.",
                new[]
                {
                    "The bundle is written under FPM's data folder; the screenshot is copied, never uploaded.",
                    "The diagnostic preview excludes your name, local paths, settings values, tokens and documents.",
                    "Open GitHub issue opens a browser page; FPM never posts the issue for you.",
                }),
            ["settings"] = new(
                "Settings",
                "Searchable preference groups, reset actions, Help and the real About page.",
                new[]
                {
                    "Search matches a setting's title and keywords and opens its group.",
                    "Reset this section restores only that group's persisted defaults.",
                    "Help can replay this tour; About reads the real version, commit and build date.",
                }),
        };

    public static bool TryGet(string? pageKey, out HelpTopic topic)
    {
        // The old Memory route now opens Process → Memory; it keeps the same help topic.
        if (string.Equals(pageKey, "memory", StringComparison.Ordinal))
        {
            pageKey = "process";
        }

        if (pageKey is not null && Topics.TryGetValue(pageKey, out HelpTopic? found))
        {
            topic = found;
            return true;
        }

        topic = new HelpTopic(
            "FPM help",
            "This page has no dedicated help sheet yet. The shortcuts and the tour are still available.",
            new[]
            {
                "Ctrl+K opens the command palette; Ctrl+, opens Settings; F5 refreshes the page.",
                "Settings → Help can replay the guided tour and open the logs.",
                "FPM never uploads logs or settings unless you start a network action.",
            });
        return false;
    }

    public static IReadOnlyCollection<string> KnownPageKeys => Topics.Keys.ToArray();
}
