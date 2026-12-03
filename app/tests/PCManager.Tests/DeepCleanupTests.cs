using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V8-08a §7.3: the Deep cleanup window groups one scan into categories, its modes only change which
/// rows are ticked, and nothing reaches the executor before the single Confirm.
/// </summary>
public sealed class DeepCleanupTests
{
    [Fact]
    public void Groups_follow_the_window_order_and_report_the_worst_tier()
    {
        CleanupScanResult scan = Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "AI & IDE cleanup", "ai.cache", CleanupTier.Safe, 4096),
            Candidate(3, "Windows cleanup", "windows.update", CleanupTier.Caution, 1024),
            Candidate(4, "Browser & app cache", "browser.edge", CleanupTier.Safe, 8192));

        IReadOnlyList<CleanupGroup> groups = CleanupGroups.Build(scan.Items);

        Assert.Equal(new[] { "AI & IDE", "Browser & apps", "Windows" }, groups.Select(group => group.Title));
        Assert.Equal(CleanupTier.Caution, groups.Single(group => group.Title == "Windows").Tier);
        Assert.Equal("Caution", groups.Single(group => group.Title == "Windows").TierText);
        Assert.Equal(new[] { 1, 3 }, groups.Single(group => group.Title == "Windows")
            .Rows.Select(row => row.Number));

        CleanupSelection selection = CleanupGroups.Summarize(scan.Items);
        Assert.Equal(0, selection.Count);
        Assert.Equal("Nothing selected", selection.SummaryText);

    }

    [Fact]
    public void The_one_click_mode_ticks_only_safe_rows_and_custom_adds_caution()
    {
        CleanupScanResult scan = Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 100),
            Candidate(2, "Windows cleanup", "windows.update", CleanupTier.Caution, 200),
            Candidate(3, "Developer cache", "dev.nuget", CleanupTier.Safe, 300),
            Candidate(4, "Developer cache", "dev.credentials", CleanupTier.OptIn, 400));

        int oneClick = CleanupModes.Apply(CleanupModes.One, scan.Items);
        Assert.Equal(2, oneClick);
        Assert.Equal(new[] { true, false, true, false }, scan.Items.Select(row => row.IsSelected));

        int custom = CleanupModes.Apply(CleanupModes.Find("custom")!, scan.Items);
        Assert.Equal(3, custom);
        Assert.Equal(new[] { true, true, true, false }, scan.Items.Select(row => row.IsSelected));

        int developer = CleanupModes.Apply(CleanupModes.Find("developer")!, scan.Items);
        Assert.Equal(1, developer);
        Assert.True(scan.Items[2].IsSelected);
        Assert.False(scan.Items[0].IsSelected);
    }

    [Fact]
    public void The_chooser_offers_the_presets_and_keeps_the_health_handoff_out_of_it()
    {
        Assert.Equal(
            new[] { "One-Click", "AI & Developer", "Browser & Apps", "Windows", "Custom" },
            CleanupModes.Selectable.Select(mode => mode.Label));
        Assert.Null(CleanupModes.Find(CleanupModes.FromHealthCheck)!.Profile);
        Assert.NotNull(CleanupModes.Find(CleanupModes.OneClick)!.Profile);
    }

    [Fact]
    public async Task Opening_the_window_scans_and_ticks_the_safe_rows()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "Windows cleanup", "windows.reports", CleanupTier.Caution, 1024)));

        await viewModel.StartAsync();

        Assert.False(viewModel.IsScanning);
        Assert.True(viewModel.HasGroups);
        Assert.Single(viewModel.Groups);
        Assert.Equal(2, viewModel.Groups[0].Rows.Count);
        Assert.Equal(1, viewModel.SelectedCount);
        Assert.Equal("1 selected · 2 KB potential recovery", viewModel.SelectionText);
        Assert.Contains("One-Click", viewModel.Modes.Single(mode => mode.IsActive).Label);
        Assert.Equal(1, CurrentStep(viewModel));
    }

    [Fact]
    public async Task A_group_checkbox_ticks_every_row_in_its_category()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "Windows cleanup", "windows.reports", CleanupTier.Caution, 1024)));

        await viewModel.StartAsync();
        CleanupGroupViewModel group = viewModel.Groups[0];

        group.IsSelected = true;
        Assert.Equal(2, viewModel.SelectedCount);
        Assert.True(group.IsSelected);

        group.IsSelected = false;
        Assert.Equal(0, viewModel.SelectedCount);
        Assert.False(group.IsSelected);
        Assert.False(viewModel.ReviewCommand.CanExecute(null));
    }

    [Fact]
    public async Task Ticking_a_row_updates_the_summary_and_the_button_label()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "Logs & crash reports", "logs.crash", CleanupTier.Caution, 1024)));

        await viewModel.StartAsync();
        viewModel.Groups[1].Rows[0].IsSelected = true;

        Assert.Equal(2, viewModel.SelectedCount);
        Assert.Contains("2 selected", viewModel.SelectionText);
        Assert.Equal("Delete selected (2 · 3 KB)", viewModel.DeleteButtonText);
        Assert.True(viewModel.ReviewCommand.CanExecute(null));
    }

    [Fact]
    public async Task Review_builds_the_plan_and_nothing_is_executed_before_confirm()
    {
        var executor = new RecordingExecutor();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(
                Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
                Candidate(2, "Windows cleanup", "windows.reports", CleanupTier.Caution, 1024)),
            executor);

        await viewModel.StartAsync();
        viewModel.Groups[0].IsSelected = true;
        viewModel.ReviewCommand.Execute(null);

        Assert.True(viewModel.IsReviewVisible);
        Assert.Contains("2 items", viewModel.ReviewHeadline);
        Assert.Empty(executor.Plans);
        Assert.Equal(2, viewModel.ReviewRows.Count);

        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.Single(executor.Plans);
        Assert.Equal(new[] { 1, 2 }, executor.Plans[0].Items.Select(item => item.Number));
        Assert.False(viewModel.IsReviewVisible);
        Assert.True(viewModel.HasResult);
        Assert.Contains("Cleaned", viewModel.ResultText);
        Assert.Equal(4, CurrentStep(viewModel));
    }

    [Fact]
    public async Task The_command_path_and_the_button_path_produce_the_same_plan()
    {
        var executor = new RecordingExecutor();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(
                Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
                Candidate(2, "Developer cache", "dev.nuget", CleanupTier.Safe, 1024)),
            executor);

        await viewModel.StartAsync();
        viewModel.ReviewCommand.Execute(null);
        await viewModel.ConfirmCommand.ExecuteAsync(null);

        CleanupScanResult scan = Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "Developer cache", "dev.nuget", CleanupTier.Safe, 1024));
        scan.Items[0].IsSelected = true;
        scan.Items[1].IsSelected = true;

        CleanupCommandResult parsed = new CleanupCommandParser().Parse("proceed", scan);

        Assert.NotNull(parsed.Plan);
        Assert.Equal(
            executor.Plans[0].Items.Select(item => (item.Number, item.RuleId)),
            parsed.Plan!.Items.Select(item => (item.Number, item.RuleId)));
    }

    [Fact]
    public async Task Back_discards_the_plan_and_executes_nothing()
    {
        var executor = new RecordingExecutor();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)),
            executor);

        await viewModel.StartAsync();
        viewModel.ReviewCommand.Execute(null);
        viewModel.BackCommand.Execute(null);

        Assert.False(viewModel.IsReviewVisible);
        Assert.False(viewModel.ConfirmCommand.CanExecute(null));
        Assert.Empty(executor.Plans);
        Assert.Equal(1, viewModel.SelectedCount);
    }

    [Fact]
    public async Task An_unreadable_command_explains_itself_and_shows_no_plan()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)));

        await viewModel.StartAsync();
        viewModel.AdvancedCommand = "nuke everything";
        viewModel.RunAdvancedCommand.Execute(null);

        Assert.False(viewModel.IsReviewVisible);
        Assert.Contains("not one of the three approval commands", viewModel.AdvancedHint);
    }

    [Fact]
    public async Task The_sheet_lists_each_row_with_its_category_tier_and_method()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan(
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
            Candidate(2, "Logs & crash reports", "logs.crash", CleanupTier.Caution, 1024)));

        await viewModel.StartAsync();
        viewModel.Groups[0].IsSelected = true;
        viewModel.Groups[1].IsSelected = true;
        viewModel.ReviewCommand.Execute(null);

        Assert.Equal(new[] { 1, 2 }, viewModel.ReviewRows.Select(row => row.Item.Number));
        Assert.Equal("#1", viewModel.ReviewRows[0].NumberText);
        Assert.Equal("Windows cleanup", viewModel.ReviewRows[0].Category);
        Assert.Equal("Caution", viewModel.ReviewRows[1].TierText);
        Assert.All(viewModel.ReviewRows, row => Assert.Equal("Quarantine (restorable)", row.MethodText));
        Assert.Contains("quarantine", viewModel.MethodNote);

        viewModel.UseQuarantine = false;

        Assert.All(viewModel.ReviewRows, row => Assert.Equal("Delete permanently", row.MethodText));
        Assert.Contains("cannot be undone", viewModel.MethodNote);
    }

    [Fact]
    public async Task Unticking_a_sheet_row_rebuilds_the_plan_and_zero_rows_disable_confirm()
    {
        var executor = new RecordingExecutor();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(
                Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
                Candidate(2, "Windows cleanup", "windows.reports", CleanupTier.Safe, 1024)),
            executor);

        await viewModel.StartAsync();
        viewModel.Groups[0].IsSelected = true;
        viewModel.ReviewCommand.Execute(null);
        Assert.Equal("Confirm · delete 2 item(s), 3 KB", viewModel.ConfirmButtonText);

        viewModel.ReviewRows[0].IsSelected = false;

        Assert.Equal(1, viewModel.SelectedCount);
        Assert.Equal("Confirm · delete 1 item(s), 1 KB", viewModel.ConfirmButtonText);
        Assert.True(viewModel.ConfirmCommand.CanExecute(null));

        viewModel.ReviewRows[1].IsSelected = false;

        Assert.False(viewModel.ConfirmCommand.CanExecute(null));
        Assert.Equal("Nothing is selected on this sheet", viewModel.ReviewHeadline);
        Assert.Empty(executor.Plans);
    }

    [Fact]
    public async Task Confirm_quarantines_when_asked_and_reports_the_restore_point()
    {
        var executor = new RecordingExecutor();
        var restore = new FakeRestorePoint();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)),
            executor,
            restorePoints: restore);

        await viewModel.StartAsync();
        viewModel.ReviewCommand.Execute(null);
        viewModel.CreateRestorePoint = true;

        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.Equal(1, restore.Calls);
        Assert.True(viewModel.UseQuarantine);
        Assert.Equal(new[] { true }, executor.Quarantines);
        Assert.Contains("Restore point created.", viewModel.ResultText);
    }

    [Fact]
    public async Task A_refused_protected_item_is_reported_instead_of_claimed_as_cleaned()
    {
        var executor = new RecordingExecutor
        {
            Summary = "Skipped 1 protected item; released 0 B.",
        };
        var history = new FakeHistory();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)),
            executor,
            history: history);

        await viewModel.StartAsync();
        viewModel.ReviewCommand.Execute(null);
        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.Contains("Skipped 1 protected item", viewModel.ResultText);
        Assert.Single(history.Reports);
    }

    [Fact]
    public async Task The_sheet_settings_round_trip_through_the_settings_service()
    {
        var settings = new DeepCleanupTestsSettings();
        DeepCleanupViewModel first = CreateViewModel(
            Scan(Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)),
            settings: settings);

        first.UseQuarantine = false;
        first.CreateRestorePoint = false;

        Assert.Equal(2, settings.Saves);
        Assert.False(settings.Current.CleanupQuarantineByDefault);
        Assert.False(settings.Current.CleanupCreateRestorePoint);

        DeepCleanupViewModel reopened = CreateViewModel(
            Scan(Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048)),
            settings: settings);

        Assert.False(reopened.UseQuarantine);
        Assert.False(reopened.CreateRestorePoint);
        await Task.CompletedTask;
    }

    [Fact]
    public void The_advanced_tab_swaps_the_cleanup_center_in_and_back()
    {
        DeepCleanupViewModel viewModel = CreateViewModel(Scan());

        Assert.True(viewModel.IsCleanupVisible);
        Assert.False(viewModel.IsAdvancedVisible);

        viewModel.ShowAdvancedCommand.Execute(null);

        Assert.True(viewModel.IsAdvancedVisible);
        Assert.False(viewModel.IsCleanupVisible);

        viewModel.ShowCleanupCommand.Execute(null);

        Assert.False(viewModel.IsAdvancedVisible);
        Assert.True(viewModel.IsCleanupVisible);
    }

    [Fact]
    public async Task The_report_shows_remeasured_drive_space_skips_and_report_rows()
    {
        CleanupScanResult scan = Scan(Candidate(1, "Browser", "browser.cache", CleanupTier.Safe, 12_000));
        var executor = new RecordingExecutor
        {
            Summary = "Cleaned 1 item.",
            DriveChanges = new[] { "C: 100 MB → 112 MB free (+12 MB)" },
            ResultItems = new[]
            {
                new CleanupItemResult
                {
                    Number = 1,
                    Name = "Browser cache",
                    PathText = "C:\\cache",
                    BytesDeleted = 12_000,
                    FilesDeleted = 3,
                    Outcome = CleanupItemOutcome.Deleted,
                    Message = "Removed the measured cache.",
                },
                new CleanupItemResult
                {
                    Number = 2,
                    Name = "Protected row",
                    PathText = "C:\\Windows",
                    FilesSkipped = 1,
                    Outcome = CleanupItemOutcome.SkippedProtected,
                    Message = "Protected path.",
                },
            },
        };

        DeepCleanupViewModel viewModel = CreateViewModel(scan, executor);
        await viewModel.StartAsync();
        viewModel.ApplyModeCommand.Execute("one-click");
        viewModel.ReviewCommand.Execute(null);
        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.True(viewModel.HasReport);
        Assert.True(viewModel.IsReportVisible);
        Assert.Equal(2, viewModel.ReportRows.Count);
        Assert.Contains("112 MB", viewModel.ReportDriveText);
        Assert.Contains("1 skipped", viewModel.ReportSkippedText);
        Assert.Contains("Browser cache", viewModel.ReportRows[0].Name);
        Assert.True(viewModel.ReportRows[1].IsSkipped);
    }

    [Fact]
    public async Task Cancelling_the_sheet_executes_nothing_and_keeps_the_ticks_it_showed()
    {
        var executor = new RecordingExecutor();
        var restore = new FakeRestorePoint();
        DeepCleanupViewModel viewModel = CreateViewModel(
            Scan(
                Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 2048),
                Candidate(2, "Windows cleanup", "windows.reports", CleanupTier.Safe, 1024)),
            executor,
            restorePoints: restore);

        await viewModel.StartAsync();
        viewModel.Groups[0].IsSelected = true;
        viewModel.ReviewCommand.Execute(null);
        viewModel.CreateRestorePoint = true;
        viewModel.ReviewRows[0].IsSelected = false;

        Assert.Equal("Confirm · delete 1 item(s), 1 KB", viewModel.ConfirmButtonText);

        viewModel.BackCommand.Execute(null);

        Assert.False(viewModel.IsReviewVisible);
        Assert.False(viewModel.ConfirmCommand.CanExecute(null));
        Assert.Empty(viewModel.ReviewRows);
        Assert.Empty(executor.Plans);
        Assert.Empty(executor.Quarantines);
        Assert.Equal(0, restore.Calls);
        Assert.False(viewModel.HasResult);
        Assert.Contains("cancelled", viewModel.AdvancedHint);
        Assert.Equal(1, viewModel.SelectedCount);

        // The list kept exactly the state the sheet was cancelled with, so approving again
        // produces the narrowed plan and nothing that was on the cancelled sheet sneaks back in.
        viewModel.ReviewCommand.Execute(null);

        Assert.Equal("Confirm · delete 1 item(s), 1 KB", viewModel.ConfirmButtonText);

        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.Equal(new[] { 2 }, Assert.Single(executor.Plans).Items.Select(item => item.Number));
    }

    [Fact]
    public async Task The_sheet_stops_at_a_protected_root_and_the_real_executor_refuses_it()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-guard-" + Guid.NewGuid().ToString("N"));
        string denied = Path.Combine(root, "node_modules");
        string file = Path.Combine(denied, "cache.bin");
        Directory.CreateDirectory(denied);

        try
        {
            File.WriteAllBytes(file, new byte[16]);

            CleanupCandidate candidate = Candidate(1, "Developer cache", "dev.node", CleanupTier.Safe, 16, denied);

            var settings = new DeepCleanupTestsSettings();
            settings.Current.CleanupCreateRestorePoint = false;
            settings.Current.CleanupQuarantineByDefault = false;

            var history = new FakeHistory();
            var executor = new CleanupExecutor(
                new SafetyGuard(new FakeWhitelist()),
                new FakeCleanupLog(),
                new TestLogger(),
                new FakeRecycleBin(),
                new FakeElevation(),
                new FakeQuarantine(),
                settings);

            DeepCleanupViewModel viewModel = CreateViewModel(
                Scan(candidate),
                executor,
                history: history,
                settings: settings);

            await viewModel.StartAsync();
            viewModel.ReviewCommand.Execute(null);
            await viewModel.ConfirmCommand.ExecuteAsync(null);

            CleanupReport report = Assert.Single(history.Reports);

            Assert.Equal(0, report.BytesDeleted);
            Assert.Equal(0, report.FilesDeleted);
            Assert.Equal(CleanupItemOutcome.SkippedProtected, Assert.Single(report.Items).Outcome);
            Assert.Contains("1 item(s) skipped", viewModel.ResultText);
            Assert.True(File.Exists(file));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    private static DeepCleanupViewModel CreateViewModel(
        CleanupScanResult scan,
        ICleanupExecutor? executor = null,
        FakeHistory? history = null,
        IRestorePointService? restorePoints = null,
        DeepCleanupTestsSettings? settings = null) =>
        new(
            new FakeScanner(scan),
            new CleanupCommandParser(),
            executor ?? new RecordingExecutor(),
            history ?? new FakeHistory(),
            new FakeStorage(),
            new FakeLauncher(),
            new TestLogger(),
            restorePoints: restorePoints,
            settings: settings);

    private static int CurrentStep(DeepCleanupViewModel viewModel) =>
        viewModel.Steps.ToList().FindIndex(step => step.IsCurrent);

    private static CleanupScanResult Scan(params CleanupCandidate[] items) =>
        new() { Items = items, ScannedUtc = new DateTime(2026, 12, 2, 12, 0, 0, DateTimeKind.Utc) };

    private static CleanupCandidate Candidate(
        int number,
        string category,
        string ruleId,
        CleanupTier tier,
        long bytes,
        string? root = null) =>
        new()
        {
            Number = number,
            Bytes = bytes,
            Rule = new CleanupRule
            {
                Id = ruleId,
                Category = category,
                Application = "Windows",
                Name = $"Row {number}",
                Description = "Measured cache",
                SafetyNote = "Only cache files; nothing a person saved.",
                RebuildImpact = "The app rebuilds this cache on first use.",
                Tier = tier,
            },
            Roots = new[] { root ?? Path.Combine(Path.GetTempPath(), ruleId) },
        };

    private sealed class FakeScanner : ICleanupScanner
    {
        private readonly CleanupScanResult _result;

        public FakeScanner(CleanupScanResult result) => _result = result;

        public Task<CleanupScanResult> ScanAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(_result);
    }

    private sealed class RecordingExecutor : ICleanupExecutor
    {
        public List<CleanupPlan> Plans { get; } = new();

        public List<bool> Quarantines { get; } = new();

        public string? Summary { get; init; }

        public IReadOnlyList<string> DriveChanges { get; init; } = Array.Empty<string>();

        public IReadOnlyList<CleanupItemResult>? ResultItems { get; init; }

        public Task<CleanupReport> ExecuteAsync(
            CleanupPlan plan,
            bool dryRun,
            bool quarantine = false,
            CancellationToken cancellationToken = default)
        {
            Plans.Add(plan);
            Quarantines.Add(quarantine);

            return Task.FromResult(new CleanupReport
            {
                PlanId = plan.PlanId,
                EstimatedBytes = plan.TotalBytes,
                BytesDeleted = plan.TotalBytes,
                DriveChanges = DriveChanges,
                Items = ResultItems ?? Array.Empty<CleanupItemResult>(),
                Summary = Summary ?? $"Cleaned {plan.Items.Count} items, released {plan.TotalText}.",
            });
        }
    }

    private sealed class FakeRestorePoint : IRestorePointService
    {
        public int Calls { get; private set; }

        public Task<Core.Elevation.ElevationOutcome> CreateAsync(CancellationToken cancellationToken = default)
        {
            Calls++;
            return Task.FromResult(new Core.Elevation.ElevationOutcome(
                true, false, 0, 0, 0, "A System Restore point was created."));
        }
    }

    private sealed class DeepCleanupTestsSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => true;

        public int Saves { get; private set; }

        public void Save() => Saves++;
    }

    private sealed class FakeWhitelist : IWhitelistService
    {
        public string FilePath => "whitelist.txt";

        public IReadOnlyList<string> GetEntries() => Array.Empty<string>();

        public bool IsWhitelisted(string path) => false;

        public void Reload()
        {
        }

        public void Add(string path)
        {
        }

        public bool Remove(string path) => false;
    }

    private sealed class FakeCleanupLog : ICleanupLog
    {
        public string FilePath => "cleanup_log.txt";

        public void Write(CleanupPlanItem item, CleanupItemOutcome outcome, long bytes, string detail)
        {
        }

        public void WriteLine(string message)
        {
        }
    }

    private sealed class FakeRecycleBin : IRecycleBinService
    {
        public long GetSize() => 0;

        public long Empty() => 0;
    }

    private sealed class FakeElevation : IElevationService
    {
        public bool IsHelperAvailable => false;

        public Task<Core.Elevation.ElevationOutcome> RunAsync(
            Core.Elevation.HelperCommand command,
            string? ruleId = null,
            IReadOnlyList<string>? domains = null,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(Core.Elevation.ElevationOutcome.Failed("The helper is not available in tests."));

        public Task<Core.Debloat.DebloatHelperOutcome> RunDebloatAsync(
            Core.Elevation.HelperCommand command,
            string tweakId,
            IReadOnlyList<Core.Debloat.RegistryValueState>? restore = null,
            string targetUser = "",
            CancellationToken cancellationToken = default) =>
            Task.FromResult(new Core.Debloat.DebloatHelperOutcome());
    }

    private sealed class FakeQuarantine : IQuarantineService
    {
        public string RootPath => "quarantine";

        public string ManifestPath => "quarantine.json";

        public IReadOnlyList<QuarantineEntry> GetEntries() => Array.Empty<QuarantineEntry>();

        public IReadOnlyList<QuarantineFileResult> QuarantineFiles(
            IReadOnlyList<string> filePaths,
            string ruleId,
            string reason) => Array.Empty<QuarantineFileResult>();

        public OperationResult Restore(string entryId) => OperationResult.Ok("not exercised");

        public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
    }

    private sealed class FakeHistory : ICleanupHistoryService
    {
        public string HistoryFilePath => "history.json";

        public List<CleanupReport> Reports { get; } = new();

        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) => Array.Empty<CleanupHistoryEntry>();

        public void Add(CleanupReport report) => Reports.Add(report);

        public void Clear() => Reports.Clear();
    }

    private sealed class FakeStorage : IStorageService
    {
        public Task<IReadOnlyList<DriveSpace>> GetDrivesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<DriveSpace>>(Array.Empty<DriveSpace>());

        public Task<IReadOnlyList<LargeFile>> FindLargeFilesAsync(
            string path,
            long minSizeBytes,
            CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<LargeFile>>(Array.Empty<LargeFile>());

        public bool GetStorageSenseEnabled() => false;

        public OperationResult SetStorageSenseEnabled(bool enabled) => OperationResult.Ok("unchanged");
    }

    private sealed class FakeLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null)
        {
        }

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path)
        {
        }
    }
}
