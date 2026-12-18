// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Device watcher: Bluetooth connect/disconnect with a debounce (default 3 s), active endpoint
/// enumeration, default playback endpoint and Bluetooth classification. Battery reading is deferred
/// to V9-11; unknown battery is never shown as 0 %.
/// </summary>
public interface IDeviceWatcher
{
    IReadOnlyList<AudioEndpoint> EnumerateEndpoints();
    string? GetDefaultPlaybackEndpointId();
    bool EarphonesConnected();
    bool DefaultPlaybackIsBluetooth();
    void Start();
    void Stop();

    /// <summary>Fired after the debounce when Bluetooth earphones stay disconnected.</summary>
    event Action<string>? EarphonesDisconnected;

    /// <summary>Fired after the debounce when Bluetooth earphones stay reconnected.</summary>
    event Action<string>? EarphonesReconnected;

    void Dispose();
}

/// <summary>Cancels one scheduled debounce callback.</summary>
public interface IDebounceTimer : IDisposable
{
    void Cancel();
}

/// <summary>Injected debounce scheduler; tests fire the callback without waiting three seconds.</summary>
public interface IDebounceScheduler
{
    IDebounceTimer Schedule(TimeSpan delay, Action callback);
}
