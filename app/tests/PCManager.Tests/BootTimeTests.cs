// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class BootTimeTests
{
    private static BootPerformanceSample Sample(string timestamp, int milliseconds) =>
        new(DateTime.Parse(timestamp), milliseconds);

    [Fact]
    public void Empty_analysis_reports_nothing_recorded_without_a_number()
    {
        BootTimeReport report = BootTimeAnalyzer.Build(Array.Empty<BootPerformanceSample>(), 5, null);

        Assert.Equal(BootTimeAvailability.NoEvents, report.Availability);
        Assert.False(report.HasSamples);
        Assert.Contains("ID 100", report.Message);
        Assert.Equal("No boot measurement available.", report.LastBootText);
        Assert.Equal("No average yet.", report.AverageText);
        Assert.Equal("First measured boot; no comparison yet.", report.TrendText);
    }

    [Fact]
    public void Analysis_orders_newest_first_drops_invalid_samples_and_caps_the_history()
    {
        BootPerformanceSample[] samples =
        {
            Sample("2026-11-20 08:00", 21_000),
            Sample("2026-11-28 08:00", 0),
            Sample("2026-11-27 08:00", 25_500),
            Sample("2026-11-29 08:00", 23_000),
            Sample("2026-11-26 08:00", 30_000),
        };

        BootTimeReport report = BootTimeAnalyzer.Build(samples, 2, null);

        Assert.Equal(BootTimeAvailability.Measured, report.Availability);
        Assert.Equal(2, report.Samples.Count);
        Assert.Equal(23.0, report.Samples[0].Seconds, 3);
        Assert.Equal(25.5, report.Samples[1].Seconds, 3);
        Assert.Equal(23.0, report.LastSeconds!.Value, 3);
    }

    [Fact]
    public void A_read_failure_is_reported_as_unavailable_with_its_reason()
    {
        BootTimeReport report = BootTimeAnalyzer.Build(
            null,
            5,
            "Windows did not expose boot diagnostics events: access denied");

        Assert.Equal(BootTimeAvailability.Unavailable, report.Availability);
        Assert.False(report.HasSamples);
        Assert.Contains("access denied", report.Message);
    }

    [Fact]
    public void Trend_text_reports_a_slower_last_boot()
    {
        BootTimeReport report = Build(30_000, 20_000, 22_000);

        Assert.Equal("9.0 s slower than the earlier boot average.", report.TrendText);
    }

    [Fact]
    public void Trend_text_reports_a_faster_last_boot()
    {
        BootTimeReport report = Build(15_000, 20_000, 22_000);

        Assert.Equal("6.0 s faster than the earlier boot average.", report.TrendText);
    }

    [Fact]
    public void Trend_text_reports_a_match_within_a_tenth_of_a_second()
    {
        BootTimeReport report = Build(21_020, 21_000, 21_000);

        Assert.Equal("The last boot matched the earlier boots.", report.TrendText);
    }

    [Fact]
    public async Task Refresh_fills_the_samples_and_the_measured_state()
    {
        var harness = Create();
        harness.Reader.Results.Enqueue(new BootTimeReadResult(
            new[]
            {
                Sample("2026-11-20 08:00", 21_000),
                Sample("2026-11-29 08:00", 25_000),
            },
            null));

        await harness.Vm.RefreshAsync();

        Assert.Equal("Measured", harness.Vm.AvailabilityText);
        Assert.True(harness.Vm.HasSamples);
        Assert.Equal(2, harness.Vm.Samples.Count);
        Assert.Equal(25.0, harness.Vm.Samples[0].Seconds, 3);
        Assert.Contains("2 boot measurement(s)", harness.Vm.StatusText);
        Assert.Contains("25.0 s", harness.Vm.LastBootText);
    }

    [Fact]
    public async Task No_events_shows_the_honest_not_recorded_state()
    {
        var harness = Create();
        harness.Reader.Results.Enqueue(new BootTimeReadResult(
            Array.Empty<BootPerformanceSample>(),
            null));

        await harness.Vm.RefreshAsync();

        Assert.Equal("Nothing recorded yet", harness.Vm.AvailabilityText);
        Assert.False(harness.Vm.HasSamples);
        Assert.Empty(harness.Vm.Samples);
        Assert.Contains("ID 100", harness.Vm.StatusText);
    }

    [Fact]
    public async Task A_reader_failure_is_logged_and_shown_as_unavailable()
    {
        var harness = Create();
        harness.Reader.Failure = new InvalidOperationException("access denied");

        await harness.Vm.RefreshAsync();

        Assert.Equal("Unavailable", harness.Vm.AvailabilityText);
        Assert.Contains("Boot time could not be read: access denied", harness.Vm.StatusText);
        Assert.False(harness.Vm.HasSamples);
        Assert.Single(harness.Logger.Errors);
    }

    [Fact]
    public async Task Ensure_loaded_reads_once_while_refresh_reads_again()
    {
        var harness = Create();
        harness.Reader.Results.Enqueue(new BootTimeReadResult(
            new[] { Sample("2026-11-29 08:00", 25_000) },
            null));
        harness.Reader.Results.Enqueue(new BootTimeReadResult(
            new[] { Sample("2026-11-29 09:00", 19_000) },
            null));

        await harness.Vm.EnsureLoadedAsync();
        await harness.Vm.EnsureLoadedAsync();

        Assert.Equal(1, harness.Reader.Reads);

        await harness.Vm.RefreshAsync();

        Assert.Equal(2, harness.Reader.Reads);
        Assert.Single(harness.Vm.Samples);
        Assert.Equal(19.0, harness.Vm.Samples[0].Seconds, 3);
    }

    private static BootTimeReport Build(params int[] milliseconds)
    {
        var samples = new List<BootPerformanceSample>();
        for (int index = 0; index < milliseconds.Length; index++)
        {
            // Newest first: index 0 is the latest boot.
            samples.Add(new BootPerformanceSample(
                new DateTime(2026, 11, 29, 8, 0, 0).AddDays(-index),
                milliseconds[index]));
        }

        return BootTimeAnalyzer.Build(samples, 5, null);
    }

    private static Harness Create()
    {
        var reader = new FakeReader();
        var logger = new FakeLogger();
        return new Harness(new BootTimeViewModel(reader, logger), reader, logger);
    }

    private sealed record Harness(BootTimeViewModel Vm, FakeReader Reader, FakeLogger Logger);

    private sealed class FakeReader : IBootTimeReader
    {
        public Queue<BootTimeReadResult> Results { get; } = new();

        public Exception? Failure { get; set; }

        public int Reads { get; private set; }

        public BootTimeReadResult ReadRecent(int maximum)
        {
            Reads++;

            if (Failure is not null)
            {
                throw Failure;
            }

            return Results.Count > 0
                ? Results.Dequeue()
                : new BootTimeReadResult(Array.Empty<BootPerformanceSample>(), null);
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
