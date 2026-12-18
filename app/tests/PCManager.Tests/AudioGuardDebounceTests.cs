// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardDebounceTests
{
    [Fact]
    public void Debounce_uses_three_seconds_by_default_and_waits_before_reporting()
    {
        var scheduler = new FakeDebounceScheduler();
        using var debouncer = new AudioConnectionDebouncer(scheduler);
        var disconnected = new List<string>();
        var reconnected = new List<string>();
        debouncer.Disconnected += disconnected.Add;
        debouncer.Reconnected += reconnected.Add;
        debouncer.SetInitial(connected: true);

        debouncer.Report(connected: false);

        Assert.Single(scheduler.Scheduled);
        Assert.Equal(TimeSpan.FromSeconds(3), scheduler.Scheduled[0].Delay);
        Assert.Empty(disconnected);
        Assert.Empty(reconnected);
        Assert.True(debouncer.ReportedConnected);

        scheduler.FireAll();

        Assert.Equal(new[] { "Earphones disconnected" }, disconnected);
        Assert.Empty(reconnected);
        Assert.False(debouncer.ReportedConnected);
    }

    [Fact]
    public void A_brief_flap_cancels_the_pending_notification()
    {
        var scheduler = new FakeDebounceScheduler();
        using var debouncer = new AudioConnectionDebouncer(scheduler);
        var disconnected = 0;
        var reconnected = 0;
        debouncer.Disconnected += _ => disconnected++;
        debouncer.Reconnected += _ => reconnected++;
        debouncer.SetInitial(connected: true);

        debouncer.Report(connected: false);
        Assert.Single(scheduler.Scheduled);
        Assert.Equal(1, scheduler.ActiveCount);

        debouncer.Report(connected: true);

        Assert.True(scheduler.Scheduled[0].Timer.Cancelled);
        Assert.Equal(0, scheduler.ActiveCount);
        scheduler.FireAll();
        Assert.Equal(0, disconnected);
        Assert.Equal(0, reconnected);
        Assert.True(debouncer.ReportedConnected);
    }

    [Fact]
    public void Reconnect_is_debounced_the_same_way_and_can_be_cancelled()
    {
        var scheduler = new FakeDebounceScheduler();
        using var debouncer = new AudioConnectionDebouncer(scheduler, TimeSpan.FromSeconds(1.5));
        var reconnected = new List<string>();
        debouncer.Reconnected += reconnected.Add;
        debouncer.SetInitial(connected: false);

        debouncer.Report(connected: true);
        Assert.Equal(TimeSpan.FromSeconds(1.5), scheduler.Scheduled[0].Delay);
        scheduler.FireAll();
        Assert.Equal(new[] { "Earphones reconnected" }, reconnected);

        debouncer.Report(connected: false);
        debouncer.Report(connected: true);
        scheduler.FireAll();
        Assert.Single(reconnected);
        Assert.True(debouncer.ReportedConnected);
    }

    [Fact]
    public void Stop_and_dispose_cancel_pending_callbacks_and_ignore_later_reports()
    {
        var scheduler = new FakeDebounceScheduler();
        var debouncer = new AudioConnectionDebouncer(scheduler);
        int events = 0;
        debouncer.Disconnected += _ => events++;
        debouncer.SetInitial(connected: true);
        debouncer.Report(connected: false);
        Assert.Equal(1, scheduler.ActiveCount);

        debouncer.Stop();
        Assert.Equal(0, scheduler.ActiveCount);
        scheduler.FireAll();

        debouncer.Report(connected: false);
        debouncer.Dispose();
        scheduler.FireAll();

        Assert.Equal(0, events);
        Assert.Equal(0, scheduler.ActiveCount);
    }
}
