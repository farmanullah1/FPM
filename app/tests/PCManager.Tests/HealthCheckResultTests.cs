// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-06c1 §7.1: verdict bands, measured result cards, redacted export and the report tab.</summary>
public sealed class HealthCheckResultTests
{
    [Theory]
    [InlineData(95, HealthVerdictLevel.Good)]
    [InlineData(85, HealthVerdictLevel.Good)]
    [InlineData(84, HealthVerdictLevel.Attention)]
    [InlineData(70, HealthVerdictLevel.Attention)]
    [InlineData(69, HealthVerdictLevel.NeedsAttention)]
    [InlineData(40, HealthVerdictLevel.NeedsAttention)]
    public void The_verdict_follows_the_health_score_bands(int score, HealthVerdictLevel expected)
    {
        HealthVerdict verdict = HealthVerdict.For(CompletedReport(), Score(score), problemCards: 0);

        Assert.Equal(expected, verdict.Level);
    }

    [Fact]
    public void An_incomplete_report_is_never_presented_as_a_clean_result()
    {
        HealthCheckReport report = CompletedReport(cancelled: true);

        HealthVerdict verdict = HealthVerdict.For(report, Score(95), problemCards: 0);

        Assert.Equal(HealthVerdictLevel.Incomplete, verdict.Level);
        Assert.Equal("Check incomplete", verdict.Title);
        Assert.False(verdict.ShowsAttentionBadge);
    }

    [Fact]
    public void Cards_carry_measured_numbers_and_an_unavailable_stage_keeps_its_reason()
    {
        HealthCheckReport report = Report(
            false,
            (HealthStage.Space, HealthCheckOutcome.Done, 1_048_576, 12, "1.0 MB across 12 candidates"),
            (HealthStage.Apps, HealthCheckOutcome.Done, 0, 42, "42 apps installed · largest SecretApp (30 MB)"),
            (HealthStage.UsageTraces, HealthCheckOutcome.Done, 0, 3, "3 traces"),
            (HealthStage.Startup, HealthCheckOutcome.Done, 0, 5, "5 of 20 startup entries enabled"),
            (HealthStage.Network, HealthCheckOutcome.Done, 0, 0, "Normal · Ethernet · internet reachable"),
            (HealthStage.Defaults, HealthCheckOutcome.Unavailable, 0, 0,
                "The default-settings drift check is not in this build yet."));

        IReadOnlyList<HealthResultCard> cards = HealthResultCard.Build(report);

        Assert.Equal(7, cards.Count);
        Assert.Contains(cards, card => card.Title.Contains("can be freed") && card.IsProblem);
        Assert.Contains(cards, card => card.Title == "3 usage trace(s) found" && card.IsProblem);
        Assert.Contains(cards, card => card.Title == "5 startup entr(ies) enabled" && card.IsProblem);
        Assert.Contains(cards, card => card.Title == "Network is healthy" && card.IsHealthy);

        HealthResultCard apps = cards.Single(card => card.Stage == HealthStage.Apps);
        Assert.DoesNotContain("SecretApp", apps.Subtitle);

        HealthResultCard defaults = cards.Single(card => card.Stage == HealthStage.Defaults);
        Assert.True(defaults.IsUnavailable);
        Assert.Contains("not in this build yet", defaults.Subtitle);
    }

    [Fact]
    public void The_markdown_export_lists_every_stage_and_never_names_installed_apps()
    {
        HealthCheckReport report = Report(
            false,
            (HealthStage.Apps, HealthCheckOutcome.Done, 0, 42, "42 apps installed · largest SecretApp (30 MB)"));
        HealthVerdict verdict = HealthVerdict.For(report, Score(90), problemCards: 0);

        string markdown = HealthCheckMarkdown.Build(report, Score(90), verdict, new DateTime(2026, 12, 2, 9, 30, 0));

        Assert.Contains("# FPM health check", markdown);
        Assert.Contains("Your PC is in good shape", markdown);
        Assert.Contains("| Space cleanup |", markdown);
        Assert.Contains("2026-12-02 09:30", markdown);
        Assert.DoesNotContain("SecretApp", markdown);
    }

    [Fact]
    public async Task A_finished_run_builds_cards_saves_the_last_check_and_opens_the_report()
    {
        var settings = new FakeSettings();
        var viewModel = new HealthCheckViewModel(
            new FakeHealthCheckService(CompletedReport()), new FakeScoreService(70), settings, new TestLogger());

        await viewModel.StartAsync();

        Assert.True(viewModel.HasFinished);
        Assert.True(viewModel.IsResultVisible);
        Assert.False(viewModel.IsRunningVisible);
        Assert.False(viewModel.IsReportVisible);
        Assert.Equal(7, viewModel.Cards.Count);
        Assert.Equal("A few things need attention", viewModel.VerdictTitle);
        Assert.True(viewModel.ShowsAttentionBadge);
        Assert.NotNull(settings.Current.LastHealthCheckUtc);
        Assert.Equal("A few things need attention", settings.Current.LastHealthCheckTitle);
        Assert.Equal(1, settings.Saves);

        viewModel.ShowReportCommand.Execute(null);

        Assert.True(viewModel.IsReportVisible);
        Assert.False(viewModel.IsResultVisible);
        Assert.True(viewModel.HasFactors);

        viewModel.ShowSummaryCommand.Execute(null);

        Assert.True(viewModel.IsResultVisible);
    }

    [Fact]
    public async Task A_cancelled_run_shows_incomplete_and_records_it_as_incomplete()
    {
        var settings = new FakeSettings();
        var viewModel = new HealthCheckViewModel(
            new FakeHealthCheckService(CompletedReport(cancelled: true)),
            new FakeScoreService(95),
            settings,
            new TestLogger());

        await viewModel.StartAsync();

        Assert.Equal("Check incomplete", viewModel.VerdictTitle);
        Assert.Equal("Incomplete", settings.Current.LastHealthCheckStatus);
        Assert.False(viewModel.ShowsAttentionBadge);
        Assert.All(viewModel.Cards, card => Assert.False(string.IsNullOrWhiteSpace(card.Subtitle)));
    }

    private static HealthScoreReport Score(int score) =>
        new(true, score, "Good", Array.Empty<HealthFactor>(), $"{score}/100.");

    private static HealthCheckReport CompletedReport(bool cancelled = false) =>
        Report(cancelled: cancelled);

    private static HealthCheckReport Report(
        bool cancelled = false,
        params (HealthStage Stage, HealthCheckOutcome Outcome, long Bytes, int Items, string Detail)[] overrides)
    {
        HealthCheckStageResult[] stages = HealthCheckStages.Ordered
            .Select(stage =>
            {
                var match = overrides.FirstOrDefault(item => item.Stage == stage);
                return match.Detail is null
                    ? new HealthCheckStageResult(
                        stage, HealthCheckStages.Title(stage), cancelled ? HealthCheckOutcome.NotRun : HealthCheckOutcome.Done,
                        cancelled ? "Not checked — cancelled." : "Measured.", Bytes: 0, Items: 0)
                    : new HealthCheckStageResult(
                        stage, HealthCheckStages.Title(stage), match.Outcome, match.Detail,
                        Bytes: match.Bytes, Items: match.Items);
            })
            .ToArray();

        return new HealthCheckReport(stages, Completed: !cancelled, Cancelled: cancelled);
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
        private readonly int _score;

        public FakeScoreService(int score) => _score = score;

        public Task<HealthScoreReport> EvaluateAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(new HealthScoreReport(
                true,
                _score,
                "Fair",
                new[] { new HealthFactor("disk", "Drive space", 25, true, 5, "Below the comfort line.") },
                $"{_score}/100 · deductions explained."));
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public int Saves { get; private set; }

        public void Save() => Saves++;
    }
}
