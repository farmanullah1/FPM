// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Audio;

/// <summary>
/// Power watcher: battery saver, low battery, lid closed and session lock via
/// <see cref="RegisterPowerSettingNotification"/>. Fires only on transitions, never a timer.
/// </summary>
public interface IPowerWatcher
{
    bool BatterySaverActive { get; }
    event Action<bool>? BatterySaverChanged;
    event Action<string>? PowerChanged; // lid/lock/low-battery reason
    void Start();
    void Stop();
    void Dispose();
}