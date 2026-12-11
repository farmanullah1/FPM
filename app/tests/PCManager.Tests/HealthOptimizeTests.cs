// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Cleanup;
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.Core.Windows;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V8-06c2 §7.1: only an actionable card gets a checkbox, the ticked cards become one handoff, and
/// the Deep cleanup window ticks exactly those rows and never deletes before its single Confirm.
/// </summary>
public sealed class HealthOptimizeTests
{
    [Fact]
    public void Only_the_space_card_offers_a_checkbox()
    {
        IReadOnlyList<HealthResultCardViewModel> cards = Cards(SpaceReport(bytes: 2048));

        Assert.True(cards.Single(card => card.Stage == HealthStage.Space).IsActionable);
        Assert.False(cards.Single(card => card.Stage == HealthStage.UsageTraces).IsActionable);
        Assert.False(cards.Single(card => card.Stage == HealthStage.Network).IsActionable);
        Assert.All(
            cards.Where(card => !card.IsActionable),
            card => Assert.False(card.IsSelected));
    }

    [Fact]
    public void Actionable_cards_start_ticked_and_report_the_state_in_words()
    {
        HealthResultCardViewModel card = Cards(SpaceReport(bytes: 2048))
            .Single(candidate => candidate.Stage == HealthStage.Space);

        Assert.True(card.IsSelected);
        Assert.Equal("Selected", card.SelectionWord);

        card.IsSelected = false;

        Assert.Equal("Not selected", card.SelectionWord);
    }

    [Fact]
    public void The_health_selection_ticks_safe_and_caution_and_never_an_opt_in_row()
    {
        CleanupScanResult scan = Scan(
            Candidate(1, CleanupTier.Safe, 2048),
            Candidate(2, CleanupTier.Caution, 1024),
            Candidate(3, CleanupTier.OptIn, 4096));

        int ticked = HealthCleanupSelection.Apply(Request(HealthStage.Space), scan.Items);

        Assert.Equal(2, ticked);
        Assert.Equal(new[] { true, true, false }, scan.Items.Select(row => row.IsSelected));

        // A request without Space owns nothing, even though the window is open.
        HealthCleanupSelection.Apply(Request(HealthStage.UsageTraces), scan.Items);
        Assert.All(scan.Items, row => Assert.False(row.IsSelected));
    }

    [Fact]
    public void The_button_spells_the_selection_out_and_reads_plainly_at_zero()
    {
        Assert.Equal("Optimize now", HealthCleanupRequest.Empty.ButtonText);

        var request = new HealthCleanupRequest(new[] { HealthStage.Space }, Cards: 1, Bytes: 2048);

        Assert.Equal("Optimize now · 1 · 2 KB", request.ButtonText);
        Assert.False(request.IsEmpty);
    }

    [Fact]
    public async Task Optimize_now_hands_the_ticked_card_to_the_deep_cleanup_window()
    {
        var windows = new RecordingWindows();
        FeatureWindows.Current = windows;

        try
        {
            var viewModel = new HealthCheckViewModel(
                new FakeHealthCheckService(SpaceReport(bytes: 2048)),
                new FakeScoreService(),
                new FakeSettings(),
                new TestLogger());

            await viewModel.StartAsync();

            Assert.True(viewModel.OptimizeCommand.CanExecute(null));
            Assert.Equal("Optimize now · 1 · 2 KB", viewModel.OptimizeText);

            viewModel.OptimizeCommand.Execute(null);

            Assert.NotNull(windows.Key);
            Assert.Equal(FeatureSurfaces.DeepCleanup, windows.Key);
            HealthCleanupRequest request = Assert.IsType<HealthCleanupRequest>(windows.Argument);
            Assert.Equal(1, request.Cards);
            Assert.True(request.Includes(HealthStage.Space));

            // Unticking the only card disables the button and returns the plain label.
            viewModel.Cards.Single(card => card.Stage == HealthStage.Space).IsSelected = false;

            Assert.False(viewModel.OptimizeCommand.CanExecute(null));
            Assert.Equal("Optimize now", viewModel.OptimizeText);
        }
        finally
        {
            FeatureWindows.Current = null;
        }
    }

    [Fact]
    public async Task The_window_ticks_the_health_rows_and_executes_nothing_before_confirm()
    {
        var executor = new RecordingExecutor();
        DeepCleanupViewModel viewModel = CreateCleanupViewModel(
            Scan(
                Candidate(1, CleanupTier.Safe, 2048),
                Candidate(2, CleanupTier.Caution, 1024),
                Candidate(3, CleanupTier.OptIn, 4096)),
            executor);

        viewModel.OpenFromHealthCheck(Request(HealthStage.Space));
        await viewModel.StartAsync();

        Assert.True(viewModel.IsFromHealthCheck);
        Assert.Contains("From Health check · 1 card ticked", viewModel.FromHealthCheckText);
        Assert.Equal(2, viewModel.SelectedCount);
        Assert.Equal("2 selected · 3 KB potential recovery", viewModel.SelectionText);
        Assert.Contains("From the health check", viewModel.ScanStateText);
        Assert.DoesNotContain(viewModel.Modes, mode => mode.IsActive);
        Assert.Empty(executor.Plans);

        viewModel.ReviewCommand.Execute(null);

        Assert.True(viewModel.IsReviewVisible);
        Assert.Empty(executor.Plans);

        await viewModel.ConfirmCommand.ExecuteAsync(null);

        Assert.Single(executor.Plans);
        Assert.Equal(new[] { 1, 2 }, executor.Plans[0].Items.Select(item => item.Number));
    }

    private static HealthCleanupRequest Request(HealthStage stage) =>
        new(new[] { stage }, Cards: 1, Bytes: 2048);

    private static IReadOnlyList<HealthResultCardViewModel> Cards(HealthCheckReport report) =>
        HealthResultCard.Build(report)
            .Select(card => new HealthResultCardViewModel(card, _ => { }))
            .ToArray();

    private static HealthCheckReport SpaceReport(long bytes) =>
        new(
            new[]
            {
                new HealthCheckStageResult(
                    HealthStage.Space,
                    HealthCheckStages.Title(HealthStage.Space),
                    HealthCheckOutcome.Done,
                    "measured",
                    Bytes: bytes,
                    Items: 3),
                new HealthCheckStageResult(
                    HealthStage.UsageTraces,
                    HealthCheckStages.Title(HealthStage.UsageTraces),
                    HealthCheckOutcome.Done,
                    "5 recent item(s)",
                    Items: 5),
                new HealthCheckStageResult(
                    HealthStage.Network,
                    HealthCheckStages.Title(HealthStage.Network),
                    HealthCheckOutcome.Done,
                    "Normal · Ethernet · internet reachable"),
            },
            Completed: true,
            Cancelled: false);

    private static DeepCleanupViewModel CreateCleanupViewModel(CleanupScanResult scan, RecordingExecutor executor) =>
        new(
            new FakeScanner(scan),
            new CleanupCommandParser(),
            executor,
            new FakeHistory(),
            new FakeStorage(),
            new FakeLauncher(),
            new TestLogger());

    private static CleanupScanResult Scan(params CleanupCandidate[] items) =>
        new() { Items = items, ScannedUtc = new DateTime(2026, 12, 2, 12, 0, 0, DateTimeKind.Utc) };

    private static CleanupCandidate Candidate(int number, CleanupTier tier, long bytes) =>
        new()
        {
            Number = number,
            Bytes = bytes,
            Rule = new CleanupRule
            {
                Id = $"test.row-{number}",
                Category = "Windows cleanup",
                Application = "Windows",
                Name = $"Row {number}",
                Description = "Measured cache",
                SafetyNote = "Only cache files; nothing a person saved.",
                RebuildImpact = "The app rebuilds this cache on first use.",
                Tier = tier,
            },
            Roots = new[] { Path.Combine(Path.GetTempPath(), $"row-{number}") },
        };

    private sealed class RecordingWindows : IFeatureWindowService
    {
        public string? Key { get; private set; }

        public object? Argument { get; private set; }

        public int OpenCount => 0;

        public void Show(string key) => Key = key;

        public void Show(string key, object? argument)
        {
            Key = key;
            Argument = argument;
        }

        public bool IsOpen(string key) => false;

        public void CloseAll()
        {
        }
    }

    private sealed class FakeHealthCheckService : IHealthCheckService
    {
        private readonly HealthCheckReport _report;

        public FakeHealthCheckService(HealthCheckReport report) => _report = report;

        public Task<HealthCheckReport> RunAsync(
            IProgress<HealthCheckStageResult>? progress = null,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(_report);
    }

    private sealed class FakeScoreService : IHealthScoreService
    {
        public Task<HealthScoreReport> EvaluateAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(new HealthScoreReport(true, 90, "Good", Array.Empty<HealthFactor>(), "90/100."));
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public void Save()
        {
        }
    }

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

        public Task<CleanupReport> ExecuteAsync(
            CleanupPlan plan,
            bool dryRun,
            bool quarantine = false,
            CancellationToken cancellationToken = default,
            Action<CleanupItemResult>? onItemFinished = null)
        {
            Plans.Add(plan);

            return Task.FromResult(new CleanupReport
            {
                PlanId = plan.PlanId,
                EstimatedBytes = plan.TotalBytes,
                BytesDeleted = plan.TotalBytes,
                Summary = $"Cleaned {plan.Items.Count} items, released {plan.TotalText}.",
            });
        }
    }

    private sealed class FakeHistory : ICleanupHistoryService
    {
        public string HistoryFilePath => "history.json";

        public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) => Array.Empty<CleanupHistoryEntry>();

        public void Add(CleanupReport report)
        {
        }

        public void Clear()
        {
        }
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
