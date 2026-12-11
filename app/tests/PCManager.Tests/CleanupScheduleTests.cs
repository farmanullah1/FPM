// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

public sealed class CleanupScheduleTests
{
    private static readonly DateTime Monday = new(2026, 11, 30, 12, 0, 0);

    [Fact]
    public void Off_schedule_has_no_next_run()
    {
        var schedule = new CleanupScheduleSettings { Cadence = CleanupScheduleCadence.Off };

        Assert.Null(CleanupScheduleCalculator.GetNextRun(schedule, Monday));
    }

    [Fact]
    public void Invalid_time_is_rejected_without_guessing()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Daily,
            Hour = 24,
        };

        Assert.False(schedule.IsValid);
        Assert.Null(CleanupScheduleCalculator.GetNextRun(schedule, Monday));
        Assert.False(CleanupScheduleCalculator.TryParseTime("9:60", out _, out _));
        Assert.False(CleanupScheduleCalculator.TryParseTime("noon", out _, out _));
    }

    [Fact]
    public void Daily_schedule_uses_today_when_the_time_is_still_ahead()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Daily,
            Hour = 18,
            Minute = 30,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, Monday);

        Assert.Equal(new DateTime(2026, 11, 30, 18, 30, 0), next);
    }

    [Fact]
    public void Daily_schedule_rolls_to_tomorrow_when_the_time_has_passed()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Daily,
            Hour = 9,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, Monday);

        Assert.Equal(new DateTime(2026, 12, 1, 9, 0, 0), next);
    }

    [Fact]
    public void Weekly_schedule_finds_the_next_matching_weekday()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Weekly,
            WeeklyDay = DayOfWeek.Wednesday,
            Hour = 8,
            Minute = 15,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, Monday);

        Assert.Equal(new DateTime(2026, 12, 2, 8, 15, 0), next);
    }

    [Fact]
    public void Weekly_schedule_rolls_a_week_when_todays_time_has_passed()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Weekly,
            WeeklyDay = DayOfWeek.Monday,
            Hour = 9,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, Monday);

        Assert.Equal(new DateTime(2026, 12, 7, 9, 0, 0), next);
    }

    [Fact]
    public void Monthly_schedule_clamps_to_the_last_day_of_a_short_month()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Monthly,
            MonthlyDay = 31,
            Hour = 9,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(
            schedule,
            new DateTime(2026, 1, 31, 10, 0, 0));

        Assert.Equal(new DateTime(2026, 2, 28, 9, 0, 0), next);
    }

    [Fact]
    public void Pause_moves_the_preview_to_the_first_run_after_the_pause()
    {
        DateTime now = new(2026, 11, 30, 8, 0, 0);
        DateTime pausedLocal = now.AddHours(5);
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Daily,
            Hour = 9,
            PausedUntilUtc = pausedLocal.ToUniversalTime(),
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, now);

        Assert.Equal(new DateTime(2026, 12, 1, 9, 0, 0), next);
    }

    [Fact]
    public void Skip_next_advances_exactly_one_cadence_step()
    {
        var schedule = new CleanupScheduleSettings
        {
            Cadence = CleanupScheduleCadence.Daily,
            Hour = 18,
            SkipNext = true,
        };

        DateTime? next = CleanupScheduleCalculator.GetNextRun(schedule, Monday);

        Assert.Equal(new DateTime(2026, 12, 1, 18, 0, 0), next);
    }

    [Fact]
    public void Schedule_preferences_round_trip_through_settings_json()
    {
        var settings = new AppSettings
        {
            CleanupSchedule = new CleanupScheduleSettings
            {
                Cadence = CleanupScheduleCadence.Weekly,
                WeeklyDay = DayOfWeek.Friday,
                Hour = 20,
                Minute = 45,
                ScanOnly = true,
                SkipNext = true,
            },
        };

        string json = JsonSerializer.Serialize(settings);
        AppSettings? restored = JsonSerializer.Deserialize<AppSettings>(json, new JsonSerializerOptions
        {
            PropertyNameCaseInsensitive = true,
        });

        Assert.NotNull(restored);
        Assert.Equal(CleanupScheduleCadence.Weekly, restored!.CleanupSchedule.Cadence);
        Assert.Equal(DayOfWeek.Friday, restored.CleanupSchedule.WeeklyDay);
        Assert.Equal(20, restored.CleanupSchedule.Hour);
        Assert.Equal(45, restored.CleanupSchedule.Minute);
        Assert.True(restored.CleanupSchedule.SkipNext);
    }

    [Theory]
    [InlineData("09:05", 9, 5)]
    [InlineData("23:59", 23, 59)]
    [InlineData("0:00", 0, 0)]
    public void Time_text_accepts_a_24_hour_hh_mm_value(string text, int hour, int minute)
    {
        Assert.True(CleanupScheduleCalculator.TryParseTime(text, out int parsedHour, out int parsedMinute));
        Assert.Equal(hour, parsedHour);
        Assert.Equal(minute, parsedMinute);
    }
}
