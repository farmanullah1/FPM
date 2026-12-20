// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Audio;

/// <summary>Fact names the Audio Guard rules read. Every name is listed in <c>RuleFactCatalog</c>.</summary>
public static class AudioRuleFacts
{
    public const string EndpointCount = "audio.endpoints.count";
    public const string DefaultBluetooth = "audio.bluetooth.default";
    public const string EarphonesConnected = "audio.earphones.connected";
    public const string EarphoneBatteryPercent = "audio.battery.earphones.pct";
    public const string EarphoneCharging = "audio.battery.earphones.charging";
    public const string BatterySaverActive = "audio.pcsaver.active";
    public const string LidClosed = "audio.lid.closed";
    public const string SessionLocked = "audio.session.locked";
    public const string CaptureSessionCount = "audio.capture.sessions.count";
    public const string QuietHoursActive = "audio.quiet.hours.active";
}

/// <summary>
/// One reading pass over the Audio Guard facts. A null value means the measurement is unavailable
/// and the rule engine must report "Unavailable" with a reason, never a fake zero or false.
/// </summary>
public sealed record AudioFacts(
    int? EndpointCount,
    bool? DefaultPlaybackIsBluetooth,
    bool? EarphonesConnected,
    int? EarphoneBatteryPercent,
    bool? EarphoneCharging,
    bool? BatterySaverActive,
    bool? LidClosed,
    bool? SessionLocked,
    int? CaptureSessionCount,
    bool QuietHoursActive);

/// <summary>Earphone battery as Windows exposes it; <see cref="Available"/> is false with a reason otherwise.</summary>
public sealed record AudioBatteryReading(
    bool Available,
    int? OverallPercent,
    int? LeftPercent,
    int? RightPercent,
    int? CasePercent,
    bool? Charging,
    string DeviceName,
    string? UnavailableReason)
{
    public static AudioBatteryReading Unavailable(string reason) =>
        new(false, null, null, null, null, null, string.Empty, reason);
}

/// <summary>
/// Supplies the audio facts the central rule engine reads. Implementations are COM/PnP-backed and
/// must be safe to call off the UI thread; null means "the device stack cannot answer". The Audio
/// Guard runtime owns a single instance and refreshes it on device and power changes.
/// </summary>
public interface IAudioFactSource
{
    AudioFacts? GetFacts();
}

/// <summary>Whether Audio Guard acts on the default speaker or on individual apps.</summary>
public enum AudioGuardMode
{
    WholeSystem,
    PerApp,
}

/// <summary>
/// Weekly quiet-hours schedule. Overnight ranges (for example 22:00 to 07:00) are anchored to the
/// day the range starts, so Saturday 02:00 belongs to Friday when Friday is selected.
/// </summary>
public sealed record AudioQuietHours(
    bool Enabled,
    TimeOnly Start,
    TimeOnly End,
    IReadOnlySet<DayOfWeek> Days)
{
    public static AudioQuietHours Disabled { get; } =
        new(false, new TimeOnly(22, 0), new TimeOnly(7, 0), new HashSet<DayOfWeek>());

    public bool IsActive(DateTimeOffset now)
    {
        if (!Enabled || Days.Count == 0)
        {
            return false;
        }

        TimeOnly time = TimeOnly.FromTimeSpan(now.TimeOfDay);
        DayOfWeek today = now.DayOfWeek;

        if (Start == End)
        {
            return Days.Contains(today);
        }

        if (Start < End)
        {
            return Days.Contains(today) && time >= Start && time < End;
        }

        if (time >= Start)
        {
            return Days.Contains(today);
        }

        if (time < End)
        {
            DayOfWeek yesterday = (DayOfWeek)(((int)today + 6) % 7);
            return Days.Contains(yesterday);
        }

        return false;
    }
}
