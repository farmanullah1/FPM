// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Health;
using Xunit;

namespace PCManager.Tests;

public sealed class HealthCheckRunnerTests
{
    [Fact]
    public async Task Runs_every_stage_once_in_canonical_order()
    {
        var probes = new[]
        {
            Probe(HealthStage.Startup),
            Probe(HealthStage.Network),
            Probe(HealthStage.PcInformation),
            Probe(HealthStage.Space),
            Probe(HealthStage.Apps),
            Probe(HealthStage.UsageTraces),
            Probe(HealthStage.Defaults),
        };

        HealthCheckReport report = await new HealthCheckRunner(probes).RunAsync();

        Assert.Equal(HealthCheckStages.Ordered, report.Stages.Select(stage => stage.Stage));
        Assert.All(report.Stages, stage => Assert.Equal(HealthCheckOutcome.Done, stage.Outcome));
        Assert.True(report.Completed);
        Assert.False(report.Cancelled);
        Assert.False(report.IsIncomplete);
        Assert.Equal(HealthCheckStages.Ordered.Count, report.AnsweredCount);
    }

    [Fact]
    public async Task A_throwing_stage_becomes_unavailable_and_the_run_finishes()
    {
        var probes = new[]
        {
            Probe(HealthStage.PcInformation),
            new HealthCheckProbe(HealthStage.Network, _ => throw new InvalidOperationException("adapter list failed")),
            Probe(HealthStage.Space),
        };

        HealthCheckReport report = await new HealthCheckRunner(probes).RunAsync();

        HealthCheckStageResult network = report.Stages.Single(stage => stage.Stage == HealthStage.Network);
        Assert.Equal(HealthCheckOutcome.Unavailable, network.Outcome);
        Assert.Contains("adapter list failed", network.Detail);
        Assert.Equal("!", network.OutcomeWord);
        Assert.True(report.Completed);
        Assert.False(report.IsIncomplete);
        Assert.All(
            report.Stages.Where(stage => stage.Stage != HealthStage.Network),
            stage => Assert.Equal(HealthCheckOutcome.Done, stage.Outcome));
    }

    [Fact]
    public async Task Cancelling_mid_run_returns_an_incomplete_partial_report()
    {
        using var cancellation = new CancellationTokenSource();
        var probes = new[]
        {
            Probe(HealthStage.PcInformation),
            new HealthCheckProbe(HealthStage.Network, _ =>
            {
                cancellation.Cancel();
                cancellation.Token.ThrowIfCancellationRequested();
                return Task.FromResult(Done(HealthStage.Network));
            }),
            Probe(HealthStage.Space),
            Probe(HealthStage.Apps),
        };

        HealthCheckReport report = await new HealthCheckRunner(probes).RunAsync(
            cancellationToken: cancellation.Token);

        Assert.True(report.Cancelled);
        Assert.False(report.Completed);
        Assert.True(report.IsIncomplete);
        Assert.Contains("incomplete", report.SummaryText, StringComparison.OrdinalIgnoreCase);

        Assert.Equal(HealthCheckOutcome.Done, report.Stages[0].Outcome);
        Assert.Equal(HealthCheckOutcome.Cancelled, report.Stages[1].Outcome);
        Assert.Equal(HealthCheckOutcome.NotRun, report.Stages[2].Outcome);
        Assert.Equal(HealthCheckOutcome.NotRun, report.Stages[3].Outcome);
        Assert.Equal(1, report.AnsweredCount);
    }

    [Fact]
    public async Task Progress_announces_each_stage_starting_and_answering()
    {
        var progress = new RecordingProgress();

        var probes = new[]
        {
            Probe(HealthStage.Network),
            Probe(HealthStage.PcInformation),
        };

        HealthCheckReport report = await new HealthCheckRunner(probes).RunAsync(progress);

        Assert.Equal(4, progress.Rows.Count);
        Assert.Equal(HealthStage.PcInformation, progress.Rows[0].Stage);
        Assert.Equal(HealthCheckOutcome.Running, progress.Rows[0].Outcome);
        Assert.Equal(HealthStage.PcInformation, progress.Rows[1].Stage);
        Assert.Equal(HealthCheckOutcome.Done, progress.Rows[1].Outcome);
        Assert.Equal(HealthStage.Network, progress.Rows[2].Stage);
        Assert.Equal(HealthCheckOutcome.Running, progress.Rows[2].Outcome);
        Assert.Equal(HealthCheckOutcome.Done, progress.Rows[3].Outcome);
        Assert.All(report.Stages, stage => Assert.Equal(HealthCheckOutcome.Done, stage.Outcome));
    }

    [Fact]
    public void Duplicate_stages_are_rejected()
    {
        var probes = new[]
        {
            Probe(HealthStage.Network),
            Probe(HealthStage.Network),
        };

        Assert.Throws<ArgumentException>(() => new HealthCheckRunner(probes));
    }

    [Fact]
    public void The_runner_lives_in_core_and_cannot_reach_a_cleanup_service()
    {
        Assert.Equal("PCManager.Core", typeof(HealthCheckRunner).Assembly.GetName().Name);
        Assert.DoesNotContain(
            typeof(HealthCheckRunner).Assembly.GetReferencedAssemblies(),
            assembly => assembly.Name == "PCManager.Services");
        Assert.DoesNotContain(
            typeof(HealthCheckRunner).GetMethods(),
            method => method.Name.Contains("Delete", StringComparison.OrdinalIgnoreCase));
    }

    private sealed class RecordingProgress : IProgress<HealthCheckStageResult>
    {
        public List<HealthCheckStageResult> Rows { get; } = new();

        public void Report(HealthCheckStageResult value) => Rows.Add(value);
    }

    private static HealthCheckProbe Probe(HealthStage stage, Action? onRun = null) =>
        new(stage, _ =>
        {
            onRun?.Invoke();
            return Task.FromResult(Done(stage));
        });

    private static HealthCheckStageResult Done(HealthStage stage) =>
        new(stage, HealthCheckStages.Title(stage), HealthCheckOutcome.Done, "ok");
}
