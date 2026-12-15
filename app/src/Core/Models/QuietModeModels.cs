// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>
/// v7 §16.3 Quiet/Focus mode: local quiet-hours and full-screen preferences. Nothing here talks to
/// Windows; the service decides, this only stores the user's choice.
/// </summary>
public sealed class QuietModeSettings
{
    public bool IsEnabled { get; set; }

    /// <summary>Local hour (0–23) quiet hours begin.</summary>
    public int StartHour { get; set; } = 22;

    public int StartMinute { get; set; }

    /// <summary>Local hour (0–23) quiet hours end; earlier than the start means the window wraps midnight.</summary>
    public int EndHour { get; set; } = 7;

    public int EndMinute { get; set; }

    /// <summary>Stay quiet while a full-screen app, game or presentation is running.</summary>
    public bool QuietDuringFullscreen { get; set; } = true;

    /// <summary>False when a value is out of range or the window is zero-length.</summary>
    public bool IsValid =>
        StartHour is >= 0 and <= 23 &&
        EndHour is >= 0 and <= 23 &&
        StartMinute is >= 0 and <= 59 &&
        EndMinute is >= 0 and <= 59 &&
        (StartHour != EndHour || StartMinute != EndMinute);
}

/// <summary>Why FPM is quiet right now.</summary>
public enum QuietModeTrigger
{
    None = 0,
    QuietHours = 1,
    FullscreenApp = 2,
}

/// <summary>The quiet decision plus its reason, so the UI can explain itself.</summary>
public readonly record struct QuietModeEvaluation(bool IsQuiet, QuietModeTrigger Trigger);

/// <summary>Pure local-time arithmetic for the quiet window; no clock and no Windows call.</summary>
public static class QuietModeCalculator
{
    /// <summary>
    /// True when <paramref name="timeOfDay"/> falls inside the enabled window. A window such as
    /// 22:00–07:00 wraps midnight; start and end are compared half-open, so the end minute is
    /// already outside.
    /// </summary>
    public static bool IsWithinQuietHours(QuietModeSettings settings, TimeSpan timeOfDay)
    {
        if (!settings.IsEnabled || !settings.IsValid)
        {
            return false;
        }

        var start = new TimeSpan(settings.StartHour, settings.StartMinute, 0);
        var end = new TimeSpan(settings.EndHour, settings.EndMinute, 0);

        TimeSpan day = TimeSpan.FromDays(1);
        TimeSpan time = timeOfDay;
        if (time < TimeSpan.Zero)
        {
            time += day;
        }

        time = TimeSpan.FromTicks(time.Ticks % day.Ticks);

        return start < end
            ? time >= start && time < end
            : time >= start || time < end;
    }
}
