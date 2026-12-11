// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Diagnostics;
using Xunit;

namespace PCManager.Tests;

public sealed class DiagnosticsTests
{
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void The_first_sample_says_cpu_is_waiting()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 10), previous: null, TimeSpan.Zero, processorCount: 1, Now);

        Assert.True(report.IsAvailable);
        Assert.Null(report.CpuPercent);
        Assert.Equal("Waiting for a second sample", report.CpuText);
        Assert.Equal(ByteFormatter.Format(500_000_000), report.WorkingSetText);
        Assert.Equal(ByteFormatter.Format(250_000_000), report.PrivateText);
        Assert.Equal("42", report.ThreadsText);
        Assert.Equal("1,234", report.HandlesText);
        Assert.Equal(ByteFormatter.Format(80_000_000), report.HeapText);
        Assert.Equal("Gen0 5 · Gen1 2 · Gen2 1", report.CollectionsText);
        Assert.Equal(Now, report.SampledUtc);
    }

    [Fact]
    public void One_cpu_second_over_a_two_second_window_is_fifty_percent_on_one_core()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 11), Snapshot(cpuSeconds: 10),
            TimeSpan.FromSeconds(2), processorCount: 1, Now);

        Assert.Equal(50, report.CpuPercent);
        Assert.Equal("50.0%", report.CpuText);
    }

    [Fact]
    public void The_same_load_is_a_quarter_on_two_cores()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 11), Snapshot(cpuSeconds: 10),
            TimeSpan.FromSeconds(2), processorCount: 2, Now);

        Assert.Equal(25, report.CpuPercent);
    }

    [Fact]
    public void A_window_shorter_than_the_minimum_is_not_reported_as_cpu()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 11), Snapshot(cpuSeconds: 10),
            DiagnosticsCalculator.MinimumCpuWindow - TimeSpan.FromMilliseconds(5),
            processorCount: 1, Now);

        Assert.Null(report.CpuPercent);
        Assert.Equal("Waiting for a longer window", report.CpuText);
    }

    [Fact]
    public void Excessive_cpu_delta_is_clamped_to_one_hundred()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 15), Snapshot(cpuSeconds: 10),
            TimeSpan.FromSeconds(1), processorCount: 1, Now);

        Assert.Equal(100, report.CpuPercent);
    }

    [Theory]
    [InlineData(2, 3, 5, "2 d 3 h 5 min")]
    [InlineData(0, 3, 7, "3 h 7 min")]
    [InlineData(0, 0, 4, "4 min 0 s")]
    public void Uptime_is_formatted_by_scale(int days, int hours, int minutes, string expected)
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 1, startedUtc: Now.AddDays(-days).AddHours(-hours).AddMinutes(-minutes)),
            previous: null, TimeSpan.Zero, processorCount: 1, Now);

        Assert.Equal(expected, report.UptimeText);
    }

    [Fact]
    public void A_start_time_in_the_future_clamps_to_zero()
    {
        DiagnosticsReport report = DiagnosticsCalculator.Calculate(
            Snapshot(cpuSeconds: 1, startedUtc: Now.AddMinutes(5)),
            previous: null, TimeSpan.Zero, processorCount: 1, Now);

        Assert.Equal("0 min 0 s", report.UptimeText);
    }

    [Fact]
    public void An_unavailable_report_states_the_reason_in_every_field()
    {
        DiagnosticsReport report = DiagnosticsReport.Unavailable("access denied");

        Assert.False(report.IsAvailable);
        Assert.Equal("access denied", report.UnavailableReason);
        Assert.Equal("Unavailable", report.CpuText);
        Assert.Equal("Unavailable", report.WorkingSetText);
        Assert.Equal("Unavailable", report.UptimeText);
        Assert.Equal("Not sampled yet.", report.SampledText);
    }

    [Fact]
    public void The_service_reports_cpu_only_on_the_second_sample()
    {
        var clock = new FakeClock { Now = Now };
        var reader = new FakeReader(Snapshot(cpuSeconds: 1), Snapshot(cpuSeconds: 1.5));
        var service = new AppDiagnosticsService(reader, new FakeLogger(), () => clock.Now);

        DiagnosticsReport first = service.Sample();
        clock.Now = Now.AddSeconds(1);
        DiagnosticsReport second = service.Sample();

        Assert.Equal("Waiting for a second sample", first.CpuText);
        double expected = 0.5 / (1.0 * Math.Max(1, Environment.ProcessorCount)) * 100;
        Assert.Equal(expected, second.CpuPercent!.Value, 6);
        Assert.Contains("Sampled", second.SampledText);
    }

    [Fact]
    public void A_throwing_reader_becomes_an_unavailable_report()
    {
        var reader = new FakeReader { Failure = new InvalidOperationException("counter broken") };
        var logger = new FakeLogger();
        var service = new AppDiagnosticsService(reader, logger);

        DiagnosticsReport report = service.Sample();

        Assert.False(report.IsAvailable);
        Assert.Contains("counter broken", report.UnavailableReason);
        Assert.Single(logger.Errors);
    }

    private static ProcessMetricsSnapshot Snapshot(
        double cpuSeconds,
        DateTime? startedUtc = null) =>
        new(
            WorkingSetBytes: 500_000_000,
            PrivateBytes: 250_000_000,
            ThreadCount: 42,
            HandleCount: 1_234,
            TotalProcessorTime: TimeSpan.FromSeconds(cpuSeconds),
            StartedUtc: startedUtc ?? Now.AddHours(-2),
            ManagedHeapBytes: 80_000_000,
            Gen0Collections: 5,
            Gen1Collections: 2,
            Gen2Collections: 1);

    private sealed class FakeClock
    {
        public DateTime Now { get; set; }
    }

    private sealed class FakeReader : IProcessMetricsReader
    {
        private readonly Queue<ProcessMetricsSnapshot> _snapshots;

        public FakeReader(params ProcessMetricsSnapshot[] snapshots) =>
            _snapshots = new Queue<ProcessMetricsSnapshot>(snapshots);

        public Exception? Failure { get; init; }

        public ProcessMetricsSnapshot Read()
        {
            if (Failure is not null)
            {
                throw Failure;
            }

            return _snapshots.Count > 1 ? _snapshots.Dequeue() : _snapshots.Peek();
        }
    }

    private sealed class FakeLogger : IAppLogger
    {
        public List<string> Errors { get; } = new();
        public string LogFilePath => "test.log";

        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null) => Errors.Add(message);
    }
}
