// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text.Json.Nodes;
using PCManager.Core.Feedback;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Core.Settings;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-11: emits the Settings section catalog, Home tips, Feedback composer and Privacy
/// report vectors from the C# oracle and fails on a mismatch.
/// </summary>
public sealed class SettingsHelpGoldenVectorExporterTests
{
    private static void Emit(string fileName, string behaviour, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = behaviour,
            ["input"] = new JsonObject { ["area"] = behaviour },
            ["expected"] = expected,
            ["source"] = "PCManager.Tests.SettingsHelpGoldenVectorExporterTests." + source
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Settings_sections_vectors_match_committed_golden_file()
    {
        var sections = new JsonArray();
        foreach (SettingsSections.Section section in SettingsSections.All)
        {
            sections.Add(new JsonObject
            {
                ["key"] = section.Key,
                ["title"] = section.Title,
                ["keywords"] = section.Keywords
            });
        }

        (string Query, string Key)[] cases =
        [
            ("start with windows", SettingsSections.General),
            ("remember last page", SettingsSections.General),
            ("restore toolbar at sign-in", SettingsSections.General),
            ("splash screen", SettingsSections.General),
            ("close button", SettingsSections.General),
            ("language", SettingsSections.General),
            ("smart boost", SettingsSections.Performance),
            ("temporary files", SettingsSections.Performance),
            ("usage tracking", SettingsSections.Performance),
            ("theme", SettingsSections.Appearance),
            ("reduce motion", SettingsSections.Appearance),
            ("battery", SettingsSections.Appearance),
            ("temperature", SettingsSections.Appearance),
            ("text selection toolbar", SettingsSections.Features),
            ("windows debloat", SettingsSections.Features),
            ("android debloat", SettingsSections.Features),
            ("agents preview", SettingsSections.Features),
            ("downloads videos", SettingsSections.Features),
            ("torrents", SettingsSections.Features),
            ("local api", SettingsSections.Features),
            ("mcp server", SettingsSections.Features),
            ("hardware sensors", SettingsSections.Features),
            ("show toolbar", SettingsSections.DesktopToolbar),
            ("virtual desktops", SettingsSections.DesktopToolbar),
            ("quarantine", SettingsSections.Cleanup),
            ("quarantine instead of delete", SettingsSections.Cleanup),
            ("restore point", SettingsSections.Cleanup),
            ("whitelist", SettingsSections.Cleanup),
            ("protected paths", SettingsSections.Cleanup),
            ("quiet hours", SettingsSections.Notifications),
            ("full screen", SettingsSections.Notifications),
            ("diagnostics", SettingsSections.Privacy),
            ("settings file", SettingsSections.Privacy),
            ("privacy", SettingsSections.Privacy),
            ("readiness check", SettingsSections.Help),
            ("shortcuts", SettingsSections.Help),
            ("version", SettingsSections.About),
            ("commit", SettingsSections.About),
            ("build date", SettingsSections.About),
            ("channel", SettingsSections.About),
            ("releases", SettingsSections.About),
            ("report an issue", SettingsSections.About),
            ("third-party notices", SettingsSections.About),
        ];

        var matches = new JsonArray();
        foreach ((string query, string key) in cases)
        {
            matches.Add(new JsonObject
            {
                ["query"] = query,
                ["key"] = key,
                ["expected"] = SettingsSections.Matches(key, query)
            });
        }

        (string Key, string Query, bool Expected)[] negative =
        [
            (SettingsSections.Performance, "smart quarantine", false),
            (SettingsSections.General, "smart boost", false),
            (SettingsSections.Performance, "SMART boost", true),
            (SettingsSections.Privacy, "", true),
            ("no-such-section", "privacy", false),
        ];
        foreach ((string key, string query, bool expected) in negative)
        {
            matches.Add(new JsonObject { ["query"] = query, ["key"] = key, ["expected"] = expected });
        }

        var expectedJson = new JsonObject
        {
            ["sections"] = sections,
            ["matches"] = matches,
            ["resetStatusPrivacy"] = "Privacy & data reset to its defaults."
        };
        Emit("settings-sections.json", "settings-sections", expectedJson,
            "SettingsV2Tests.Search_reaches_the_section_that_owns_the_setting");
    }

    [Fact]
    public void Home_tips_vectors_match_committed_golden_file()
    {
        static string ActionKey(HomeTipAction action) => action switch
        {
            HomeTipAction.TipsWindow => "tips",
            HomeTipAction.CleanupCenter => "storage",
            HomeTipAction.Startup => "startup",
            HomeTipAction.HealthCheck => "home",
            HomeTipAction.Storage => "storage",
            HomeTipAction.Files => "files",
            HomeTipAction.Toolbar => "toolbox",
            HomeTipAction.Shortcuts => "shortcuts",
            _ => "tips"
        };

        var tips = new JsonArray();
        foreach (HomeTip tip in HomeTips.All)
        {
            tips.Add(new JsonObject
            {
                ["title"] = tip.Title,
                ["body"] = tip.Body,
                ["linkText"] = tip.LinkText,
                ["action"] = ActionKey(tip.Action)
            });
        }

        var expectedJson = new JsonObject
        {
            ["tips"] = tips,
            ["showOnHomeByDefault"] = new AppSettings().ShowHomeTips,
            ["nextAfterLast"] = 0
        };
        Emit("home-tips.json", "home-tips", expectedJson, "HomeTipsTests.Catalog_has_twelve_tips");
    }

    [Fact]
    public void Feedback_vectors_match_committed_golden_file()
    {
        var draft = new FeedbackDraft(
            "Bug or crash",
            "  Scan list is empty  ",
            "I pressed Scan and the list stayed empty.",
            true,
            null);
        var longDraft = draft with { Description = string.Concat(Enumerable.Repeat("word ", 1300)) };
        var available = new DiagnosticsReport(
            true, null, 4.5, "4.5 %", "120 MB", "80 MB", "12", "345", "55 MB",
            "1 h 5 min", "Gen0 3 · Gen1 1 · Gen2 0", new DateTime(2026, 12, 9, 10, 0, 0, DateTimeKind.Utc));
        var unavailable = DiagnosticsReport.Unavailable("FPM could not read its own counters: denied");
        string summary = FeedbackComposer.BuildDiagnosticSummary(available, "2.0.0", "abc1234", "Release");
        string unavailableSummary =
            FeedbackComposer.BuildDiagnosticSummary(unavailable, "2.0.0", "Unavailable", "Debug");

        var wall = new DateTime(2026, 12, 9, 18, 30, 0, DateTimeKind.Unspecified);
        var created = new DateTimeOffset(wall, TimeZoneInfo.Local.GetUtcOffset(wall));
        string createdLocal = created.ToLocalTime().ToString("yyyy-MM-dd HH:mm:ss zzz", CultureInfo.InvariantCulture);

        string body = FeedbackComposer.BuildIssueBody(draft, summary, "shot.png");
        string longBody = FeedbackComposer.BuildIssueBody(longDraft, summary, null);

        var expectedJson = new JsonObject
        {
            ["repository"] = FeedbackCatalog.Repository,
            ["newIssueUrl"] = FeedbackCatalog.NewIssueUrl,
            ["problemTypes"] = new JsonArray(FeedbackCatalog.ProblemTypes.Select(t => (JsonNode?)JsonValue.Create(t)).ToArray()),
            ["maximumIssueBodyLength"] = FeedbackComposer.MaximumIssueBodyLength,
            ["maximumScreenshotBytes"] = FeedbackComposer.MaximumScreenshotBytes,
            ["allowedExtensions"] = new JsonArray(".png", ".jpg", ".jpeg", ".webp"),
            ["reportIssueHint"] = "Open GitHub issue prepares the title and body from this form. You review it on GitHub and submit yourself.",
            ["screenshotHint"] = "Optional PNG, JPEG or WebP up to 20 MB. FPM copies it into the local bundle; it is not uploaded.",
            ["diagnosticAvailable"] = summary,
            ["diagnosticUnavailable"] = unavailableSummary,
            ["bundleMarkdown"] = FeedbackComposer.BuildBundleMarkdown(draft, summary, "shot.png", created),
            ["bundleMarkdownNoDiagnostics"] = FeedbackComposer.BuildBundleMarkdown(
                draft with { IncludeDiagnostics = false }, summary, null, created),
            ["issueTitle"] = FeedbackComposer.BuildIssueTitle(draft),
            ["issueBody"] = body,
            ["issueBodyNoScreenshot"] = FeedbackComposer.BuildIssueBody(draft, summary, null),
            ["issueBodyLong"] = longBody,
            ["issueUrl"] = FeedbackComposer.BuildIssueUrl(
                FeedbackComposer.BuildIssueTitle(draft),
                FeedbackComposer.BuildIssueBody(draft, summary, null)),
            ["screenshotDetails"] = new JsonArray(
                "No screenshot attached.",
                "shot.png · 2.0 KB",
                "shot.png · size unavailable"),
            ["screenshotExtensions"] = new JsonArray(
                new JsonObject { ["name"] = "shot.PNG", ["supported"] = true },
                new JsonObject { ["name"] = "shot.jpeg", ["supported"] = true },
                new JsonObject { ["name"] = "shot.webp", ["supported"] = true },
                new JsonObject { ["name"] = "shot.gif", ["supported"] = false }),
            ["availableInput"] = new JsonObject
            {
                ["version"] = "2.0.0",
                ["commit"] = "abc1234",
                ["channel"] = "Release",
                ["runtime"] = $".NET {Environment.Version} · {RuntimeInformation.OSArchitecture} · {RuntimeInformation.ProcessArchitecture}",
                ["windows"] = RuntimeInformation.OSDescription,
                ["available"] = true,
                ["unavailableReason"] = "",
                ["cpuText"] = "4.5 %",
                ["workingSetText"] = "120 MB",
                ["privateText"] = "80 MB",
                ["threadsText"] = "12",
                ["handlesText"] = "345",
                ["heapText"] = "55 MB",
                ["uptimeText"] = "1 h 5 min",
                ["collectionsText"] = "Gen0 3 · Gen1 1 · Gen2 0",
                ["sampledText"] = "Sampled " + available.SampledUtc!.Value.ToLocalTime().ToString("HH:mm:ss", CultureInfo.InvariantCulture) + "."
            },
            ["unavailableInput"] = new JsonObject
            {
                ["version"] = "2.0.0",
                ["commit"] = "Unavailable",
                ["channel"] = "Debug",
                ["runtime"] = $".NET {Environment.Version} · {RuntimeInformation.OSArchitecture} · {RuntimeInformation.ProcessArchitecture}",
                ["windows"] = RuntimeInformation.OSDescription,
                ["available"] = false,
                ["unavailableReason"] = "FPM could not read its own counters: denied",
                ["cpuText"] = "Unavailable",
                ["workingSetText"] = "Unavailable",
                ["privateText"] = "Unavailable",
                ["threadsText"] = "Unavailable",
                ["handlesText"] = "Unavailable",
                ["heapText"] = "Unavailable",
                ["uptimeText"] = "Unavailable",
                ["collectionsText"] = "Unavailable",
                ["sampledText"] = "Not sampled yet."
            }
        };
        expectedJson["createdLocal"] = createdLocal;
        Emit("feedback-compose.json", "feedback-compose", expectedJson,
            "FeedbackComposerTests.BuildIssueBody");
    }

    [Fact]
    public void Privacy_report_vectors_match_committed_golden_file()
    {
        const string root = "C:\\Data";
        string Join(string part) => root + "\\" + part;
        const int retentionDays = 7;
        const long maxBytes = 2L * 1024 * 1024 * 1024;

        DataLocation[] descriptors =
        [
            new("data", "Data folder", root, true,
                "Holds everything below. Delete it only after closing FPM.",
                "The root FPM resolves at startup; portable mode points this beside the executable."),
            new("settings", "Settings", Join("settings.json"), false,
                "Kept until you replace it through Export/Import or reset FPM.",
                "Appearance, Smart Boost, quarantine retention, quiet hours and other preferences."),
            new("logs", "Logs", Join("logs"), true,
                "One file per day (app-yyyyMMdd.log), 2 MB cap per file, not pruned automatically.",
                "Messages and exception text only — never file contents, tokens or environment values."),
            new("history", "Cleanup history", Join("cleanup_history.json"), false,
                "Newest 50 runs; older entries drop off as new runs are recorded.",
                "Measured totals per completed run, used by the history list and Health Score."),
            new("reports", "Cleanup reports", Join("reports"), true,
                "One Markdown or CSV file per export; kept until you delete it.",
                "Human-readable copies of the same measured report the app shows."),
            new("quarantine", "Quarantine", Join("quarantine"), true,
                $"Retention {retentionDays} days and a {ByteFormatter.Format(maxBytes)} cap, applied when cleanup runs.",
                "Files moved out of the way instead of deleted; restore them from the Undo Center."),
            new("whitelist", "Protected paths", Join("whitelist.json"), false,
                "Kept until you remove a path.",
                "Folders scans skip and the safety guard refuses."),
            new("growth", "Growth snapshots", Join("storage") + "\\growth.json", false,
                "Snapshots kept for 30 days; at most one every six hours.",
                "Free-space readings per volume used for the Growth Watch forecast."),
        ];

        DataLocation logs = descriptors[2];
        var missing = new DataLocationStatus(logs, false, 0, 0, null);
        var folder = new DataLocationStatus(logs, true, 2048, 1234, null);
        var file = new DataLocationStatus(descriptors[1], true, 2048, 1, null);
        var denied = new DataLocationStatus(logs, false, 0, 0, "Access is denied");

        var locations = new JsonArray();
        foreach (DataLocation location in descriptors)
        {
            locations.Add(new JsonObject
            {
                ["key"] = location.Key,
                ["label"] = location.Label,
                ["path"] = location.Path,
                ["isFolder"] = location.IsFolder,
                ["retention"] = location.Retention,
                ["detail"] = location.Detail
            });
        }

        var expectedJson = new JsonObject
        {
            ["dataRoot"] = root,
            ["modeText"] = "Installed mode",
            ["modeReason"] = "No portable.flag or --portable was found, so FPM keeps its per-user data folder.",
            ["locations"] = locations,
            ["networkText"] =
                "No request is made at launch or in the background. The only network calls are ones you start: " +
                "the download speed test, the Android package-list update and the optional ADB download.",
            ["notStoredText"] =
                "FPM stores no telemetry, no file contents, no clipboard or keystroke history and no account. " +
                "Export files stay in the data folder above.",
            ["locationCountText"] = "8 location(s) listed.",
            ["statusTexts"] = new JsonArray(
                new JsonObject { ["case"] = "missing", ["size"] = missing.SizeText, ["exists"] = missing.ExistsText },
                new JsonObject { ["case"] = "folder", ["size"] = folder.SizeText, ["exists"] = folder.ExistsText },
                new JsonObject { ["case"] = "file", ["size"] = file.SizeText, ["exists"] = file.ExistsText },
                new JsonObject { ["case"] = "denied", ["size"] = denied.SizeText, ["exists"] = denied.ExistsText },
                new JsonObject { ["case"] = "n0", ["text"] = 1234567L.ToString("N0", CultureInfo.InvariantCulture) })
        };
        Emit("privacy-report.json", "privacy-report", expectedJson,
            "PrivacyDataServiceTests.Inspect_lists_the_real_data_paths");
    }
}
