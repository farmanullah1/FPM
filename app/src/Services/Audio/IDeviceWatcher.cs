// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Device watcher: Bluetooth connect/disconnect with a debounce (default 3 s), endpoint enumeration,
/// default playback endpoint, and battery reading via cfgmgr32 when Windows exposes it. Unknown is
/// never shown as 0 %.
/// </summary>
public interface IDeviceWatcher
{
    IReadOnlyList<AudioEndpoint> EnumerateEndpoints();
    string? GetDefaultPlaybackEndpointId();
    bool EarphonesConnected();
    bool DefaultPlaybackIsBluetooth();
    int? GetEarphonesBatteryPercent();
    bool? GetEarphonesCharging();
    void Start();
    void Stop();
    event Action<string>? EarphonesDisconnected; // after debounce
    event Action<string>? EarphonesReconnected;
    void Dispose();
}