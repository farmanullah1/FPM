// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-06b §7.1: the running window maps the V8-06a report onto seven rows and cancels into Incomplete.</summary>
public sealed class HealthCheckViewModelTests
{
    [Fact]
    public void The_checklist_lists_the_seven_stages_in_canonical_order()
    {
        HealthCheckViewModel viewModel = CreateViewModel(CompletedReport());

        Assert.Equal(HealthCheckStages.Ordered, viewModel.Stages.Select(stage => stage.Stage));
        Assert.All(viewModel.Stages, stage => Assert.True(stage.IsPending));
        Assert.Equal("Waiting", viewModel.Stages[0].StatusWord);
        Assert.Equal(7, viewModel.Stages.Count);
    }

    [Fact]
    public async Task A_completed_run_marks_every_row_and_reports_complete()
    {
        HealthCheckViewModel viewModel = CreateViewModel(CompletedReport());
        await viewModel.StartAsync();

        Assert.All(viewModel.Stages, stage => Assert.Equal(HealthCheckOutcome.Done, stage.Outcome));
        Assert.Equal("Your PC is in good shape", viewModel.TitleText);
        Assert.False(viewModel.IsIncomplete);
        Assert.True(viewModel.HasFinished);
        Assert.False(viewModel.IsRunning);
        Assert.Equal(100, viewModel.ProgressPercent);
        Assert.Equal(7, viewModel.AnsweredCount);
        Assert.Equal("7 of 7 checks answered", viewModel.ProgressText);
    }

    [Fact]
    public async Task An_unavailable_stage_keeps_its_reason_and_is_not_a_failure()
    {
        HealthCheckReport report = Report(HealthStage.Defaults, HealthCheckOutcome.Unavailable,
            "The default-settings drift check is not in this build yet; it arrives with Restore (V8-15).");

        HealthCheckViewModel viewModel = CreateViewModel(report);
        await viewModel.StartAsync();

        HealthCheckStageItem defaults = viewModel.Stages.Single(stage => stage.Stage == HealthStage.Defaults);
        Assert.Equal(HealthCheckOutcome.Unavailable, defaults.Outcome);
        Assert.Equal("Unavailable", defaults.StatusWord);
        Assert.Equal("!", defaults.OutcomeWord);
        Assert.Contains("V8-15", defaults.Detail);
        Assert.False(viewModel.IsIncomplete);
    }

    [Fact]
    public async Task Cancel_mid_run_leaves_a_partial_incomplete_report()
    {
        var running = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var service = new FakeHealthCheckService(async (progress, token) =>
        {
            progress?.Report(new HealthCheckStageResult(
                HealthStage.PcInformation, "PC information", HealthCheckOutcome.Running, "Scanning…"));
            running.TrySetResult();

            try
            {
                await Task.Delay(Timeout.Infinite, token);
            }
            catch (OperationCanceledException)
            {
                // Cancel reached the probe; the runner would return the partial report below.
            }

            HealthCheckStageResult[] stages = HealthCheckStages.Ordered
                .Select((stage, index) => new HealthCheckStageResult(
                    stage,
                    HealthCheckStages.Title(stage),
                    index == 0 ? HealthCheckOutcome.Cancelled : HealthCheckOutcome.NotRun,
                    index == 0 ? "Stopped — the check was cancelled." : "Not checked — the check was cancelled."))
                .ToArray();

            return new HealthCheckReport(stages, Completed: false, Cancelled: true);
        });

        HealthCheckViewModel viewModel = CreateViewModel(service);
        Task run = viewModel.StartAsync();
        await running.Task;
        await WaitUntilAsync(() => viewModel.CurrentStageTitle == "PC information");

        Assert.True(viewModel.IsRunning);
        Assert.Contains("PC information", viewModel.SubtitleText);

        viewModel.CancelCommand.Execute(null);
        await run;

        Assert.False(viewModel.IsRunning);
        Assert.True(viewModel.IsIncomplete);
        Assert.Equal("Check incomplete", viewModel.TitleText);
        Assert.Equal(HealthCheckOutcome.Cancelled, viewModel.Stages[0].Outcome);
        Assert.Equal("Stopped", viewModel.Stages[0].StatusWord);
        Assert.Equal(HealthCheckOutcome.NotRun, viewModel.Stages[1].Outcome);
        Assert.True(viewModel.ProgressPercent < 100);
        Assert.Contains("incomplete", viewModel.SubtitleText);
    }

    [Fact]
    public async Task A_second_run_resets_the_rows_before_checking_again()
    {
        HealthCheckViewModel viewModel = CreateViewModel(CompletedReport());
        await viewModel.StartAsync();
        Assert.Equal(100, viewModel.ProgressPercent);

        await viewModel.StartAsync();

        Assert.Equal("Your PC is in good shape", viewModel.TitleText);
        Assert.All(viewModel.Stages, stage => Assert.Equal(HealthCheckOutcome.Done, stage.Outcome));
    }

    [Fact]
    public void The_rail_highlights_one_stage_row_at_a_time()
    {
        HealthCheckViewModel viewModel = CreateViewModel(CompletedReport());
        HealthRailItem network = viewModel.Rail.Single(item => item.Stage == HealthStage.Network);

        viewModel.SelectRailCommand.Execute(network);

        Assert.True(network.IsSelected);
        Assert.Single(viewModel.Stages, stage => stage.IsSelected);
        Assert.True(viewModel.Stages.Single(stage => stage.Stage == HealthStage.Network).IsSelected);

        viewModel.SelectRailCommand.Execute(viewModel.Rail[0]);
        Assert.DoesNotContain(viewModel.Stages, stage => stage.IsSelected);
    }

    [Fact]
    public void Reduced_motion_disables_the_scanning_pulse()
    {
        var settings = new FakeSettings();
        settings.Current.ReduceMotion = true;

        var viewModel = new HealthCheckViewModel(
            CompletedReportService(), new FakeHealthScoreService(), settings, new TestLogger());

        Assert.True(viewModel.ReduceMotion);
        Assert.All(viewModel.Stages, stage => Assert.False(stage.PulseEnabled));
    }

    [Fact]
    public void Windows_animation_preference_disables_the_scanning_pulse()
    {
        var settings = new FakeSettings();

        var viewModel = new HealthCheckViewModel(
            CompletedReportService(), new FakeHealthScoreService(), settings, new TestLogger(),
            animationsAllowed: () => false);

        Assert.False(viewModel.ReduceMotion);
        Assert.All(viewModel.Stages, stage => Assert.False(stage.PulseEnabled));
    }

    [Fact]
    public void Cancel_before_a_run_does_nothing()
    {
        HealthCheckViewModel viewModel = CreateViewModel(CompletedReport());

        viewModel.CancelIfRunning();

        Assert.False(viewModel.IsRunning);
        Assert.False(viewModel.HasFinished);
        Assert.False(viewModel.IsIncomplete);
    }

    private static HealthCheckViewModel CreateViewModel(HealthCheckReport report) =>
        CreateViewModel(new FakeHealthCheckService((_, _) => Task.FromResult(report)));

    private static HealthCheckViewModel CreateViewModel(IHealthCheckService service) =>
        new(service, new FakeHealthScoreService(), new FakeSettings(), new TestLogger());

    private static IHealthCheckService CompletedReportService() =>
        new FakeHealthCheckService((_, _) => Task.FromResult(CompletedReport()));

    private static HealthCheckReport CompletedReport() =>
        new(
            HealthCheckStages.Ordered
                .Select(stage => new HealthCheckStageResult(
                    stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Done, "Measured."))
                .ToArray(),
            Completed: true,
            Cancelled: false);

    private static HealthCheckReport Report(
        HealthStage stage,
        HealthCheckOutcome outcome,
        string detail) =>
        new(
            HealthCheckStages.Ordered
                .Select(item => new HealthCheckStageResult(
                    item,
                    HealthCheckStages.Title(item),
                    item == stage ? outcome : HealthCheckOutcome.Done,
                    item == stage ? detail : "Measured."))
                .ToArray(),
            Completed: true,
            Cancelled: false);

    private static async Task WaitUntilAsync(Func<bool> condition)
    {
        for (int attempt = 0; attempt < 200; attempt++)
        {
            if (condition())
            {
                return;
            }

            await Task.Delay(5);
        }

        Assert.True(condition(), "The expected state did not arrive.");
    }

    private sealed class FakeHealthCheckService : IHealthCheckService
    {
        private readonly Func<IProgress<HealthCheckStageResult>?, CancellationToken, Task<HealthCheckReport>> _run;

        public FakeHealthCheckService(
            Func<IProgress<HealthCheckStageResult>?, CancellationToken, Task<HealthCheckReport>> run) =>
            _run = run;

        public Task<HealthCheckReport> RunAsync(
            IProgress<HealthCheckStageResult>? progress = null,
            CancellationToken cancellationToken = default) =>
            _run(progress, cancellationToken);
    }

    private sealed class FakeHealthScoreService : IHealthScoreService
    {
        public Task<HealthScoreReport> EvaluateAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(new HealthScoreReport(
                IsScored: true,
                Score: 90,
                BandWord: "Good",
                Factors: Array.Empty<HealthFactor>(),
                Message: "1 of 1 checks answered; no deductions."));
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public void Save()
        {
            Saves++;
        }

        public int Saves { get; private set; }
    }
}
