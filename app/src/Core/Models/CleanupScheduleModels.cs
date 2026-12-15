// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>How often the cleanup schedule preview would run a scan.</summary>
public enum CleanupScheduleCadence
{
    Off = 0,
    Daily = 1,
    Weekly = 2,
    Monthly = 3,
}

/// <summary>
/// Local, non-secret cleanup schedule preferences. The preview is intentionally separate from
/// Windows Task Scheduler: changing these values never creates, edits or deletes a task.
/// </summary>
public sealed class CleanupScheduleSettings
{
    public CleanupScheduleCadence Cadence { get; set; }

    /// <summary>Local hour (0–23) the scan would start.</summary>
    public int Hour { get; set; } = 9;

    /// <summary>Local minute (0–59) the scan would start.</summary>
    public int Minute { get; set; }

    public DayOfWeek WeeklyDay { get; set; } = DayOfWeek.Sunday;

    /// <summary>Day of the month (1–31); months without that day use their last day.</summary>
    public int MonthlyDay { get; set; } = 1;

    /// <summary>Scan only; a scheduled run never approves or executes cleanup.</summary>
    public bool ScanOnly { get; set; } = true;

    /// <summary>Skip exactly one previewed run, then resume the cadence.</summary>
    public bool SkipNext { get; set; }

    /// <summary>UTC instant before which the preview must not show a run.</summary>
    public DateTime? PausedUntilUtc { get; set; }

    /// <summary>UTC instant of the last manual "run scan now".</summary>
    public DateTime? LastRunUtc { get; set; }

    public bool IsEnabled => Cadence != CleanupScheduleCadence.Off;

    public bool IsValid =>
        Hour is >= 0 and <= 23 &&
        Minute is >= 0 and <= 59 &&
        MonthlyDay is >= 1 and <= 31;
}

/// <summary>Pure local-time calculation for the cleanup schedule preview.</summary>
public static class CleanupScheduleCalculator
{
    /// <summary>
    /// Returns the next local occurrence strictly after <paramref name="nowLocal"/>, or null when
    /// the schedule is off or invalid. A pause moves the preview to the first occurrence at or
    /// after the pause; Skip Next then advances one cadence step.
    /// </summary>
    public static DateTime? GetNextRun(CleanupScheduleSettings schedule, DateTime nowLocal)
    {
        if (schedule is null || !schedule.IsEnabled || !schedule.IsValid)
        {
            return null;
        }

        DateTime candidate = NextAfter(schedule, nowLocal);

        if (schedule.PausedUntilUtc is { } pausedUtc)
        {
            DateTime pausedLocal = ToLocal(pausedUtc);
            if (pausedLocal > candidate)
            {
                candidate = NextAtOrAfter(schedule, pausedLocal);
            }
        }

        if (schedule.SkipNext)
        {
            candidate = Advance(candidate, schedule);
        }

        return candidate;
    }

    /// <summary>Parses the UI's 24-hour HH:mm text without accepting dates or seconds.</summary>
    public static bool TryParseTime(string? text, out int hour, out int minute)
    {
        hour = 0;
        minute = 0;

        if (string.IsNullOrWhiteSpace(text))
        {
            return false;
        }

        string[] parts = text.Trim().Split(':');
        if (parts.Length != 2 ||
            !int.TryParse(parts[0], out int parsedHour) ||
            !int.TryParse(parts[1], out int parsedMinute) ||
            parsedHour is < 0 or > 23 ||
            parsedMinute is < 0 or > 59)
        {
            return false;
        }

        hour = parsedHour;
        minute = parsedMinute;
        return true;
    }

    public static string FormatTime(int hour, int minute) => $"{hour:00}:{minute:00}";

    private static DateTime NextAfter(CleanupScheduleSettings schedule, DateTime now) =>
        schedule.Cadence switch
        {
            CleanupScheduleCadence.Daily => NextDaily(now, schedule),
            CleanupScheduleCadence.Weekly => NextWeekly(now, schedule),
            CleanupScheduleCadence.Monthly => NextMonthly(now, schedule),
            _ => now,
        };

    private static DateTime NextAtOrAfter(CleanupScheduleSettings schedule, DateTime after) =>
        schedule.Cadence switch
        {
            CleanupScheduleCadence.Daily => NextDaily(after.AddTicks(-1), schedule),
            CleanupScheduleCadence.Weekly => NextWeekly(after.AddTicks(-1), schedule),
            CleanupScheduleCadence.Monthly => NextMonthly(after.AddTicks(-1), schedule),
            _ => after,
        };

    private static DateTime NextDaily(DateTime now, CleanupScheduleSettings schedule)
    {
        DateTime today = AtTime(now.Date, schedule);
        return today > now ? today : today.AddDays(1);
    }

    private static DateTime NextWeekly(DateTime now, CleanupScheduleSettings schedule)
    {
        int days = ((int)schedule.WeeklyDay - (int)now.DayOfWeek + 7) % 7;
        DateTime candidate = AtTime(now.Date.AddDays(days), schedule);
        return candidate > now ? candidate : candidate.AddDays(7);
    }

    private static DateTime NextMonthly(DateTime now, CleanupScheduleSettings schedule)
    {
        int year = now.Year;
        int month = now.Month;

        for (int i = 0; i < 120; i++)
        {
            int day = Math.Min(schedule.MonthlyDay, DateTime.DaysInMonth(year, month));
            DateTime candidate = AtTime(new DateTime(year, month, day), schedule);

            if (candidate > now)
            {
                return candidate;
            }

            if (month == 12)
            {
                year++;
                month = 1;
            }
            else
            {
                month++;
            }
        }

        return AtTime(now.Date, schedule).AddYears(10);
    }

    private static DateTime Advance(DateTime candidate, CleanupScheduleSettings schedule)
    {
        if (schedule.Cadence == CleanupScheduleCadence.Monthly)
        {
            return NextMonthly(candidate.AddDays(1), schedule);
        }

        return schedule.Cadence == CleanupScheduleCadence.Weekly
            ? candidate.AddDays(7)
            : candidate.AddDays(1);
    }

    private static DateTime AtTime(DateTime date, CleanupScheduleSettings schedule) =>
        date.AddHours(schedule.Hour).AddMinutes(schedule.Minute);

    private static DateTime ToLocal(DateTime utc) =>
        utc.Kind == DateTimeKind.Utc ? utc.ToLocalTime() : DateTime.SpecifyKind(utc, DateTimeKind.Utc).ToLocalTime();
}
