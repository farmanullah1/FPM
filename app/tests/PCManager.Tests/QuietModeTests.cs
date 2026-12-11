// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Notifications;
using Xunit;

namespace PCManager.Tests;

public sealed class QuietModeTests
{
    private static readonly DateTime LateEvening = new(2026, 11, 29, 23, 30, 0);
    private static readonly DateTime EarlyMorning = new(2026, 11, 30, 6, 59, 0);
    private static readonly DateTime Morning = new(2026, 11, 30, 7, 0, 0);
    private static readonly DateTime Afternoon = new(2026, 11, 30, 15, 0, 0);

    [Fact]
    public void Disabled_quiet_mode_is_never_quiet()
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = false,
            StartHour = 22,
            EndHour = 7,
        });
        harness.Probe.State = 3;

        QuietModeEvaluation evaluation = harness.Service.Evaluate(LateEvening);

        Assert.False(evaluation.IsQuiet);
        Assert.Equal(QuietModeTrigger.None, evaluation.Trigger);
        Assert.False(harness.Service.ShouldSuppressNotification(LateEvening));
    }

    [Fact]
    public void A_same_day_window_is_quiet_only_between_its_edges()
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 12,
            EndHour = 13,
        });

        Assert.True(harness.Service.Evaluate(new DateTime(2026, 11, 30, 12, 30, 0)).IsQuiet);
        Assert.False(harness.Service.Evaluate(new DateTime(2026, 11, 30, 11, 59, 0)).IsQuiet);
        Assert.False(harness.Service.Evaluate(new DateTime(2026, 11, 30, 13, 0, 0)).IsQuiet);
    }

    [Fact]
    public void A_window_wraps_midnight()
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 22,
            EndHour = 7,
        });

        Assert.True(harness.Service.Evaluate(LateEvening).IsQuiet);
        Assert.True(harness.Service.Evaluate(EarlyMorning).IsQuiet);
        Assert.False(harness.Service.Evaluate(Morning).IsQuiet);
        Assert.False(harness.Service.Evaluate(Afternoon).IsQuiet);
    }

    [Theory]
    [InlineData(2, true)]
    [InlineData(3, true)]
    [InlineData(4, true)]
    [InlineData(6, false)]
    [InlineData(0, false)]
    public void Fullscreen_states_hold_notifications_outside_quiet_hours(int state, bool expected)
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 12,
            EndHour = 13,
            QuietDuringFullscreen = true,
        });
        harness.Probe.State = state;

        QuietModeEvaluation evaluation = harness.Service.Evaluate(Afternoon);

        Assert.Equal(expected, evaluation.IsQuiet);
        Assert.Equal(expected ? QuietModeTrigger.FullscreenApp : QuietModeTrigger.None, evaluation.Trigger);
    }

    [Fact]
    public void Turning_off_the_fullscreen_preference_ignores_the_shell_state()
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 12,
            EndHour = 13,
            QuietDuringFullscreen = false,
        });
        harness.Probe.State = 3;

        Assert.False(harness.Service.Evaluate(Afternoon).IsQuiet);
    }

    [Fact]
    public void A_zero_length_window_is_invalid_and_inactive()
    {
        var quiet = new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 9,
            StartMinute = 0,
            EndHour = 9,
            EndMinute = 0,
        };
        var harness = Create(quiet);

        Assert.False(quiet.IsValid);
        Assert.False(QuietModeCalculator.IsWithinQuietHours(quiet, new TimeSpan(9, 0, 0)));
        Assert.False(harness.Service.Evaluate(new DateTime(2026, 11, 30, 9, 0, 0)).IsQuiet);
    }

    [Fact]
    public void An_out_of_range_hour_is_invalid_and_inactive()
    {
        var quiet = new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 22,
            EndHour = 24,
        };
        var harness = Create(quiet);

        Assert.False(quiet.IsValid);
        Assert.False(harness.Service.Evaluate(LateEvening).IsQuiet);
    }

    [Fact]
    public void Suppression_follows_the_quiet_decision()
    {
        var harness = Create(new QuietModeSettings
        {
            IsEnabled = true,
            StartHour = 22,
            EndHour = 7,
        });

        Assert.True(harness.Service.ShouldSuppressNotification(LateEvening));
        Assert.False(harness.Service.ShouldSuppressNotification(Afternoon));
    }

    [Fact]
    public void Quiet_mode_preferences_round_trip_through_settings_json()
    {
        var settings = new AppSettings
        {
            QuietMode = new QuietModeSettings
            {
                IsEnabled = true,
                StartHour = 21,
                StartMinute = 15,
                EndHour = 6,
                EndMinute = 45,
                QuietDuringFullscreen = false,
            },
        };

        string json = JsonSerializer.Serialize(settings);
        AppSettings? restored = JsonSerializer.Deserialize<AppSettings>(json, new JsonSerializerOptions
        {
            PropertyNameCaseInsensitive = true,
        });

        Assert.NotNull(restored);
        Assert.True(restored!.QuietMode.IsEnabled);
        Assert.Equal(21, restored.QuietMode.StartHour);
        Assert.Equal(15, restored.QuietMode.StartMinute);
        Assert.Equal(6, restored.QuietMode.EndHour);
        Assert.Equal(45, restored.QuietMode.EndMinute);
        Assert.False(restored.QuietMode.QuietDuringFullscreen);
    }

    private static Harness Create(QuietModeSettings quiet)
    {
        var settings = new FakeSettingsService();
        settings.Current.QuietMode = quiet;
        var probe = new FakeProbe();

        return new Harness(new QuietModeService(settings, probe), probe, settings);
    }

    private sealed record Harness(
        QuietModeService Service,
        FakeProbe Probe,
        FakeSettingsService Settings);

    private sealed class FakeSettingsService : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public int SaveCount { get; private set; }

        public void Save() => SaveCount++;
    }

    private sealed class FakeProbe : IUserNotificationStateProbe
    {
        public int State { get; set; }

        public int QueryState() => State;
    }
}
