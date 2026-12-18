// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Audio;

/// <summary>One reading pass over the Audio Guard facts.</summary>
public sealed record AudioFacts(
    int EndpointCount,
    bool DefaultPlaybackIsBluetooth,
    int? EarphonesBatteryPercent,
    bool? EarphonesCharging,
    bool BatterySaverActive,
    int CaptureSessionCount,
    bool EarphonesConnected,
    bool LidClosed,
    bool SessionLocked);

/// <summary>
/// Supplies the audio facts the central rule engine reads. Implementations are COM-backed and
/// must be safe to call off the UI thread; a null or throwing result means "unavailable", never
/// a guess. The Audio Guard page owns a single instance and refreshes it on device/power changes.
/// </summary>
public interface IAudioFactSource
{
    /// <summary>Returns the current reading, or null when the device stack cannot answer.</summary>
    AudioFacts? GetFacts();
}