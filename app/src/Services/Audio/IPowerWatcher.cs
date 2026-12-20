// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Audio;

/// <summary>
/// Power facts the Audio Guard rules read. Null means Windows did not report the value; it is
/// never replaced by a fake zero.
/// </summary>
public sealed record PowerSnapshot(
    int? BatteryPercent,
    bool? Charging,
    bool BatterySaverActive,
    bool LidClosed,
    bool SessionLocked);

/// <summary>
/// Opt-in power/session watcher behind an interface so tests use a fake. The real implementation
/// uses <c>RegisterPowerSettingNotification</c> and <c>WTSRegisterSessionNotification</c>; it
/// creates nothing until <see cref="Start"/> is called and releases everything on <see cref="Stop"/>.
/// </summary>
public interface IPowerWatcher : IDisposable
{
    bool IsRunning { get; }

    /// <summary>Reads the current battery and power/session state.</summary>
    PowerSnapshot Read();

    void Start();

    void Stop();

    /// <summary>Raised after a power or session change; the argument is the reason for the log.</summary>
    event Action<string>? Changed;
}
