// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-21c9c: the resource alert thresholds, cooldowns and silence paths.</summary>
public sealed class ResourceAlertTests
{
    private static readonly DateTime Now = new(2026, 12, 10, 12, 0, 0, DateTimeKind.Utc);
    private static readonly ResourceAlertThresholds Default = ResourceAlertThresholds.Default;

    [Fact]
    public void A_low_battery_on_battery_power_raises_one_alert()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(true, 15, PluggedIn: false, null),
            Now,
            Default);

        Assert.True(decision.ShouldAlert);
        Assert.Equal(ResourceAlertKind.LowBattery, decision.Kind);
        Assert.Contains("15%", decision.Message);
    }

    [Fact]
    public void A_low_battery_while_plugged_in_stays_quiet()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(true, 10, PluggedIn: true, null),
            Now,
            Default);

        Assert.False(decision.ShouldAlert);
    }

    [Fact]
    public void A_desktop_without_a_battery_stays_quiet()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(false, 0, PluggedIn: true, null),
            Now,
            Default);

        Assert.False(decision.ShouldAlert);
    }

    [Fact]
    public void Memory_at_or_above_the_threshold_raises_an_alert()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(true, 80, PluggedIn: true, 90),
            Now,
            Default);

        Assert.True(decision.ShouldAlert);
        Assert.Equal(ResourceAlertKind.HighMemory, decision.Kind);
    }

    [Fact]
    public void Memory_below_the_threshold_stays_quiet()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(true, 80, PluggedIn: true, 89),
            Now,
            Default);

        Assert.False(decision.ShouldAlert);
    }

    [Fact]
    public void The_same_alert_waits_for_its_cooldown()
    {
        var state = new ResourceAlertState();
        var reading = new ResourceAlertReading(true, 15, PluggedIn: false, null);

        Assert.True(state.Evaluate(reading, Now, Default).ShouldAlert);
        Assert.False(state.Evaluate(reading, Now.AddMinutes(29), Default).ShouldAlert);
        Assert.True(state.Evaluate(reading, Now.AddMinutes(30), Default).ShouldAlert);
    }

    [Fact]
    public void Battery_and_memory_cooldowns_are_independent()
    {
        var state = new ResourceAlertState();

        Assert.True(state.Evaluate(
            new ResourceAlertReading(true, 15, PluggedIn: false, 95), Now, Default).ShouldAlert);

        ResourceAlertDecision next = state.Evaluate(
            new ResourceAlertReading(true, 80, PluggedIn: true, 95), Now.AddMinutes(1), Default);

        Assert.True(next.ShouldAlert);
        Assert.Equal(ResourceAlertKind.HighMemory, next.Kind);
    }

    [Fact]
    public void Unknown_readings_never_alert()
    {
        var state = new ResourceAlertState();

        ResourceAlertDecision decision = state.Evaluate(
            new ResourceAlertReading(true, null, PluggedIn: false, null),
            Now,
            Default);

        Assert.False(decision.ShouldAlert);
    }

    [Fact]
    public void The_resource_alert_type_is_on_by_default_and_exportable()
    {
        var settings = new NotificationTypeSettings();

        Assert.True(settings.IsEnabled(NotificationKind.ResourceAlerts));

        settings.SetEnabled(NotificationKind.ResourceAlerts, false);
        Assert.False(settings.Copy().IsEnabled(NotificationKind.ResourceAlerts));

        settings.Reset();
        Assert.True(settings.IsEnabled(NotificationKind.ResourceAlerts));
    }
}
