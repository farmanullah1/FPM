// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Builds the Audio Guard fact reading from the live watcher, battery reader, power watcher and
/// session controller. Anything not measurable stays null and is reported as Unavailable later.
/// </summary>
public sealed class AudioGuardFactSource : IAudioFactSource
{
    private readonly IDeviceWatcher _devices;
    private readonly ISessionController _sessions;
    private readonly IEarphoneBatteryReader _battery;
    private readonly IPowerWatcher _power;
    private readonly Func<DateTimeOffset> _clock;

    public AudioGuardFactSource(
        IDeviceWatcher devices,
        ISessionController sessions,
        IEarphoneBatteryReader battery,
        IPowerWatcher power,
        AudioQuietHours quietHours,
        Func<DateTimeOffset>? clock = null)
    {
        _devices = devices ?? throw new ArgumentNullException(nameof(devices));
        _sessions = sessions ?? throw new ArgumentNullException(nameof(sessions));
        _battery = battery ?? throw new ArgumentNullException(nameof(battery));
        _power = power ?? throw new ArgumentNullException(nameof(power));
        QuietHours = quietHours ?? throw new ArgumentNullException(nameof(quietHours));
        _clock = clock ?? (() => DateTimeOffset.Now);
    }

    /// <summary>Live quiet-hours schedule; the runtime updates this when the page saves a change.</summary>
    public AudioQuietHours QuietHours { get; set; }

    public AudioFacts? GetFacts()
    {
        try
        {
            AudioBatteryReading battery = _battery.Read();
            int? batteryPercent = null;
            if (battery.Available)
            {
                batteryPercent = battery.OverallPercent
                    ?? Minimum(battery.LeftPercent, battery.RightPercent, battery.CasePercent);
            }

            IReadOnlyList<AudioEndpoint> endpoints = _devices.EnumerateEndpoints();
            int? captureCount = _sessions.EnumerateSessions().Count(session => session.HasActiveCapture);
            PowerSnapshot power = _power.Read();

            return new AudioFacts(
                EndpointCount: endpoints.Count,
                DefaultPlaybackIsBluetooth: _devices.DefaultPlaybackIsBluetooth(),
                EarphonesConnected: _devices.EarphonesConnected(),
                EarphoneBatteryPercent: batteryPercent,
                EarphoneCharging: battery.Available ? battery.Charging : null,
                BatterySaverActive: power.BatterySaverActive,
                LidClosed: power.LidClosed,
                SessionLocked: power.SessionLocked,
                CaptureSessionCount: captureCount,
                QuietHoursActive: QuietHours.IsActive(_clock()));
        }
        catch (Exception)
        {
            return null;
        }
    }

    private static int? Minimum(params int?[] values)
    {
        int? result = null;
        foreach (int? value in values)
        {
            if (value is { } present && (result is null || present < result))
            {
                result = present;
            }
        }

        return result;
    }
}
