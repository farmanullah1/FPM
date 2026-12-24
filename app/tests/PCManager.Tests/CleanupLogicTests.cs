// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Cleanup;
using PCManager.Core.Elevation;
using PCManager.Core.Formatting;
using PCManager.Core.Health;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: source facts behind the pure cleanup profile, grouping, health, text and
/// elevated-target golden vectors.
/// </summary>
public sealed class CleanupLogicTests
{
    [Fact]
    public void Profiles_and_modes_list_the_catalog_in_order()
    {
        Assert.Equal(
            ["quick", "developer", "ai", "browsers", "windows", "deep"],
            CleanupProfileCatalog.All.Select(profile => profile.Id));
        Assert.Equal(
            ["One-Click", "AI & Developer", "Browser & Apps", "Windows", "Custom", "From Health check"],
            CleanupModes.All.Select(mode => mode.Label));
        Assert.Equal(
            ["one-click", "developer", "browsers", "windows", "custom"],
            CleanupModes.Selectable.Select(mode => mode.Id));
        Assert.Equal("one-click", CleanupModes.One.Id);
        Assert.Null(CleanupModes.Find("from-health-check")!.Profile);
    }

    [Fact]
    public void Profile_includes_matrix_matches_profiles()
    {
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.QuickClean, Row("browser.chrome", CleanupTier.Safe)));
        Assert.False(CleanupProfileCatalog.Includes(CleanupProfileKind.QuickClean, Row("windows.logs", CleanupTier.Caution)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.DeveloperClean, Row("dev.npm", CleanupTier.Safe)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.DeveloperClean, Row("ai.cursor", CleanupTier.Safe)));
        Assert.False(CleanupProfileCatalog.Includes(CleanupProfileKind.DeveloperClean, Row("dev.pnpm", CleanupTier.Caution)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.AiWorkspaceClean, Row("ai.cursor", CleanupTier.Safe)));
        Assert.False(CleanupProfileCatalog.Includes(CleanupProfileKind.AiWorkspaceClean, Row("ai.cursor", CleanupTier.Safe, isRunning: true)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.BrowserClean, Row("browser.firefox", CleanupTier.Safe)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.WindowsClean, Row("windows.update-cache", CleanupTier.Safe)));
        Assert.False(CleanupProfileCatalog.Includes(CleanupProfileKind.WindowsClean, Row("windows.logs", CleanupTier.Caution)));
        Assert.True(CleanupProfileCatalog.Includes(CleanupProfileKind.DeepReview, Row("windows.logs", CleanupTier.Caution)));
        Assert.False(CleanupProfileCatalog.Includes(CleanupProfileKind.DeepReview, Row("windows.patchcache", CleanupTier.OptIn)));
    }

    [Fact]
    public void Modes_tick_only_their_profile_rows()
    {
        CleanupCandidate[] rows =
        [
            Row("windows.temp", CleanupTier.Safe, bytes: 100),
            Row("windows.update", CleanupTier.Caution, bytes: 200),
            Row("dev.nuget", CleanupTier.Safe, bytes: 300),
            Row("dev.credentials", CleanupTier.OptIn, bytes: 400)
        ];
        Assert.Equal(2, CleanupModes.Apply(CleanupModes.One, rows));
        Assert.Equal([true, false, true, false], rows.Select(row => row.IsSelected));
        Assert.Equal(1, CleanupModes.Apply(CleanupModes.Find("developer")!, rows));
        Assert.Equal([false, false, true, false], rows.Select(row => row.IsSelected));
        Assert.Equal(3, CleanupModes.Apply(CleanupModes.Find("CUSTOM")!, rows));
        Assert.Equal([true, true, true, false], rows.Select(row => row.IsSelected));
    }

    [Fact]
    public void Groups_follow_section_order_and_report_worst_tier()
    {
        CleanupCandidate[] rows =
        [
            Row("windows.temp", CleanupTier.Safe, 2048, number: 1),
            Row("ai.cache", CleanupTier.Safe, 4096, number: 2, category: "AI & IDE cleanup"),
            Row("windows.update", CleanupTier.Caution, 1024, number: 3),
            Row("browser.edge", CleanupTier.Safe, 8192, number: 4, category: "Browser & app cache"),
            Row("misc.unknown", CleanupTier.Safe, 1024, number: 5, category: "Other cache"),
            Row("windows.zero", CleanupTier.Safe, 0, number: 6),
            Row("logs.crash", CleanupTier.Caution, 512, number: 7, category: "Logs & crash reports"),
            Row("dev.cache", CleanupTier.Safe, 512, number: 8, category: "Developer cache")
        ];
        IReadOnlyList<CleanupGroup> groups = CleanupGroups.Build(rows);
        Assert.Equal(
            ["AI & IDE", "Developer", "Browser & apps", "Windows", "Logs & crash", "Other cache"],
            groups.Select(group => group.Title));
        CleanupGroup windows = groups.Single(group => group.Title == "Windows");
        Assert.Equal(CleanupTier.Caution, windows.Tier);
        Assert.Equal("Caution", windows.TierText);
        Assert.Equal([1, 6, 3], windows.Rows.Select(row => row.Number));
        Assert.Equal("3 rows", windows.CountText);
        Assert.Equal("Cache", groups[^1].IconKey);
        Assert.Equal("3 KB", windows.SizeText);
    }

    [Fact]
    public void Summarize_returns_selected_rows_and_summary_text()
    {
        CleanupCandidate[] rows =
        [
            Row("a.one", CleanupTier.Safe, 2048, number: 1, isSelected: true),
            Row("a.two", CleanupTier.Safe, 1024, number: 2, isSelected: true),
            Row("a.zero", CleanupTier.Safe, 0, number: 3, isSelected: true),
            Row("a.off", CleanupTier.Safe, 4096, number: 4)
        ];
        CleanupSelection all = CleanupGroups.Summarize(rows);
        Assert.Equal(2, all.Count);
        Assert.Equal(3072, all.Bytes);
        Assert.Equal("3 KB", all.SizeText);
        Assert.Equal("2 selected · 3 KB potential recovery", all.SummaryText);
        CleanupSelection filtered = CleanupGroups.Summarize(rows, row => row.Rule.Id == "a.two");
        Assert.Equal(1, filtered.Count);
        Assert.Equal(1024, filtered.Bytes);
        Assert.Equal("1 selected · 1 KB potential recovery", filtered.SummaryText);
        CleanupSelection empty = CleanupGroups.Summarize([], _ => true);
        Assert.True(empty.IsEmpty);
        Assert.Equal("Nothing selected", empty.SummaryText);
    }

    [Fact]
    public void Health_request_and_selection_match_oracle()
    {
        Assert.Equal("Optimize now", HealthCleanupRequest.Empty.ButtonText);
        var request = new HealthCleanupRequest([HealthStage.Space, HealthStage.UsageTraces], Cards: 3, Bytes: 1_048_576);
        Assert.Equal("Optimize now · 3 · 1 MB", request.ButtonText);
        Assert.False(request.IsEmpty);
        Assert.True(request.Includes(HealthStage.Space));
        Assert.True(HealthCleanupSelection.IsActionable(HealthStage.Space));
        Assert.False(HealthCleanupSelection.IsActionable(HealthStage.Network));

        CleanupCandidate[] rows =
        [
            Row("a.safe", CleanupTier.Safe, 2048),
            Row("a.caution", CleanupTier.Caution, 1024),
            Row("a.optin", CleanupTier.OptIn, 4096, isSelected: true),
            Row("a.zero", CleanupTier.Safe, 0)
        ];
        Assert.Equal(2, HealthCleanupSelection.Apply(request, rows));
        Assert.Equal([true, true, false, false], rows.Select(row => row.IsSelected));
        Assert.Equal(
            [true, true, false, false],
            rows.Select(row => HealthCleanupSelection.Includes(request, row)));
        Assert.Equal(0, HealthCleanupSelection.Apply(
            new HealthCleanupRequest([HealthStage.UsageTraces], 1, 2048), rows));
        Assert.All(rows, row => Assert.False(row.IsSelected));
    }

    [Fact]
    public void Candidate_and_result_text_match_oracle()
    {
        var logs = new CleanupRule
        {
            Id = "windows.logs",
            Category = "Windows cleanup",
            Application = "Windows",
            Name = "Windows log files",
            Description = "CBS logs.",
            SafetyNote = "Only the Logs folder.",
            RebuildImpact = "New logs are written.",
            Tier = CleanupTier.Caution,
            Confidence = DetectionConfidence.Verified,
            Roots = [@"C:\Windows\Logs"],
            RequiresElevation = true
        };
        var logsRow = new CleanupCandidate
        {
            Rule = logs,
            Roots = [@"C:\Windows\Logs"],
            Bytes = 2048,
            FileCount = 1234,
            FolderCount = 3
        };
        Assert.Equal("1,234 files · 3 subfolders · Verified identity · needs administrator rights", logsRow.DetailText);
        Assert.Equal(@"C:\Windows\Logs", logsRow.PathText);
        Assert.Equal("Caution", logsRow.TierText);
        Assert.Equal("Verified", logsRow.ConfidenceText);

        var browser = new CleanupRule
        {
            Id = "browser.edge",
            Category = "Browser & app cache",
            Application = "Microsoft Edge",
            Name = "Microsoft Edge cache",
            Description = "Cache.",
            SafetyNote = "Cookies stay.",
            RebuildImpact = "Cache refills.",
            Tier = CleanupTier.Safe,
            Confidence = DetectionConfidence.Probable,
            Roots = [@"C:\Cache\One", @"C:\Cache\Two"],
            RequiresAppClosed = true
        };
        var browserRow = new CleanupCandidate
        {
            Rule = browser,
            Roots = browser.Roots,
            Bytes = 1536,
            FileCount = 2,
            IsRunning = true
        };
        Assert.Equal("2 files · Probable identity · application is running", browserRow.DetailText);
        Assert.Equal(string.Join(Environment.NewLine, browser.Roots), browserRow.PathText);
        Assert.Equal("Safe", browserRow.TierText);

        var recycle = new CleanupRule
        {
            Id = "windows.recycle-bin",
            Category = "Windows cleanup",
            Application = "Recycle Bin",
            Name = "Recycle Bin",
            Description = "Files in the bin.",
            SafetyNote = "Shell API.",
            RebuildImpact = "Cannot be restored.",
            Tier = CleanupTier.OptIn,
            Action = CleanupActionKind.EmptyRecycleBin
        };
        var recycleRow = new CleanupCandidate { Rule = recycle };
        Assert.Equal("Recycle Bin", recycleRow.PathText);
        Assert.Equal("0 files · Verified identity", recycleRow.DetailText);
        Assert.Equal("Opt-in", recycleRow.TierText);
        Assert.True(recycleRow.IsOptIn);

        var result = new CleanupScanResult
        {
            Items =
            [
                new CleanupCandidate { Rule = logs, Bytes = 2048, IsSelected = true },
                new CleanupCandidate { Rule = logs, Bytes = 1024, IsSelected = true },
                new CleanupCandidate { Rule = logs, Bytes = 0, IsSelected = true },
                new CleanupCandidate { Rule = logs, Bytes = 4096 }
            ],
            Notes = ["note"]
        };
        Assert.Equal(3072, result.SelectedBytes);
        Assert.Equal(3, result.SelectableCount);
        Assert.Equal("7 KB found · 3 KB selected", result.TotalText);
    }

    [Fact]
    public void Outcome_and_drive_text_match_oracle()
    {
        Assert.Equal(
            [
                "DELETED", "PARTIAL", "QUARANTINED", "PARTIAL_QUARANTINE", "DRYRUN",
                "SKIPPED_PROTECTED", "SKIPPED_LOCKED", "SKIPPED_ELEVATION", "SKIPPED_RUNNING",
                "CHANGED_SINCE_SCAN", "FAILED"
            ],
            Enum.GetValues<CleanupItemOutcome>().Select(outcome => new CleanupItemResult
            {
                Name = "x",
                PathText = "x",
                Message = "x",
                Outcome = outcome
            }.OutcomeText));
        var positive = new CleanupDriveMeasurement("C:", 1_048_576, 2_097_152);
        Assert.Equal(1_048_576, positive.Delta);
        Assert.Equal("C: 1 MB → 2 MB free (+1 MB)", positive.Text);
        var negative = new CleanupDriveMeasurement("D:", 2_097_152, 1_048_576);
        Assert.Equal("D: 2 MB → 1 MB free (-1 MB)", negative.Text);
        var zero = new CleanupDriveMeasurement("E:", 1024, 1024);
        Assert.Equal("E: 1 KB → 1 KB free (+0 B)", zero.Text);
        Assert.Equal("1 MB", ByteFormatter.Format(1_048_576));
    }

    [Fact]
    public void Elevated_targets_are_fixed_and_ordered()
    {
        Assert.Equal(
            ["windows.system-temp", "windows.update-cache", "windows.logs", "windows.prefetch", "windows.patchcache"],
            ElevatedCleanTargets.All.Select(target => target.RuleId));
        Assert.Equal(
            ["Windows temporary files", "Windows Update downloads", "Windows log files", "Prefetch data",
                "Installer patch cache ($PatchCache$)"],
            ElevatedCleanTargets.All.Select(target => target.DisplayName));
        Assert.Equal(TimeSpan.FromHours(24), ElevatedCleanTargets.All[0].MinimumAge);
        Assert.True(ElevatedCleanTargets.All[1].StopUpdateServices);
        Assert.Equal(TimeSpan.Zero, ElevatedCleanTargets.All[1].MinimumAge);
        Assert.True(ElevatedCleanTargets.TryGet("WINDOWS.UPDATE-CACHE", out ElevatedCleanTarget found));
        Assert.Equal("windows.update-cache", found.RuleId);
        Assert.False(ElevatedCleanTargets.TryGet("windows.unknown", out ElevatedCleanTarget fallback));
        Assert.Equal("windows.system-temp", fallback.RuleId);
    }

    private static CleanupCandidate Row(
        string ruleId,
        CleanupTier tier,
        long bytes = 0,
        int number = 0,
        bool isSelected = false,
        bool isRunning = false,
        string category = "Windows cleanup") => new()
    {
        Number = number,
        Rule = new CleanupRule
        {
            Id = ruleId,
            Category = category,
            Application = "Test app",
            Name = ruleId,
            Description = "Test",
            SafetyNote = "Test",
            RebuildImpact = "Test",
            Tier = tier
        },
        Bytes = bytes,
        IsSelected = isSelected,
        IsRunning = isRunning
    };
}
