// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Audio;

/// <summary>
/// The state of the Audio Guard feature: <see cref="Off"/> means no timers, no COM, no events.
/// </summary>
public enum AudioGuardState
{
    Off,
    Watching,
    MutedByFpm,
    Paused,
}

/// <summary>
/// One audio endpoint (playback or capture) as FPM sees it. <see cref="IsBluetooth"/> is true only
/// when the endpoint's device is Bluetooth; unknown is false, never a guess.
/// </summary>
public sealed record AudioEndpoint(
    string Id,
    string FriendlyName,
    string DeviceId,
    bool IsPlayback,
    bool IsBluetooth,
    bool IsDefaultPlayback,
    bool IsDefaultCapture);

/// <summary>
/// An audio session (an app's audio stream). <see cref="HasActiveCapture"/> is true for a meeting
/// guard: an app capturing audio must never be muted by FPM.
/// </summary>
public sealed record AudioSession(
    string Id,
    string ProcessId,
    string ProcessName,
    string EndpointId,
    bool IsMuted,
    float VolumePercent,
    bool HasActiveCapture);

/// <summary>
/// A declarative Audio Guard rule. <see cref="Id"/> matches <c>audio.*</c> facts in the central rule
/// engine. <see cref="ActsAutomatically"/> is false for observation-only rules (L17: rules advise,
/// SafetyGuard has the final veto).
/// </summary>
public sealed record AudioGuardRule(
    string Id,
    string Label,
    bool Enabled,
    bool ActsAutomatically,
    int HysteresisPercent,
    int MuteAfterSeconds,
    int RestoreAfterSeconds);

/// <summary>
/// One entry in the ownership journal. FPM records this before muting; restore uses it, and if the
/// user changed the endpoint meanwhile, restore does nothing (L19).
/// </summary>
public sealed record AudioGuardJournalEntry(
    string JournalId,
    string EndpointId,
    bool WasMuted,
    float PreviousVolumePercent,
    string Reason,
    DateTimeOffset RecordedAt);

/// <summary>
/// Fact values the Audio Guard rules read. Facts that Windows cannot supply are absent and named in
/// <see cref="RuleFactSnapshot.Unavailable"/> with the reason, never a fake zero.
/// </summary>
public static class AudioRuleFacts
{
    public const string Endpoints = "audio.endpoints.count";
    public const string Bluetooth = "audio.bluetooth.default";
    public const string EarphonesBattery = "audio.battery.earphones.pct";
    public const string EarphonesCharging = "audio.battery.earphones.charging";
    public const string PcBattery = "battery.pct";
    public const string PcBatteryCharging = "battery.charging";
    public const string BatterySaver = "audio.pcsaver.active";
    public const string CaptureSessions = "audio.capture.sessions.count";
    public const string EarphonesConnected = "audio.earphones.connected";
    public const string LidClosed = "audio.lid.closed";
    public const string SessionLocked = "audio.session.locked";
}