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
/// when the endpoint's device enumerator is <c>BTHENUM</c>; unknown is false, never a guess.
/// </summary>
public sealed record AudioEndpoint(
    string Id,
    string FriendlyName,
    bool IsPlayback,
    bool IsBluetooth,
    bool IsDefaultPlayback,
    bool IsDefaultCapture);

/// <summary>
/// An audio render session (an app's audio stream). <see cref="HasActiveCapture"/> is true only
/// when the same process has an active capture session; the meeting guard reads it before muting.
/// </summary>
public sealed record AudioSession(
    string Id,
    uint ProcessId,
    string ProcessName,
    string EndpointId,
    bool IsMuted,
    float VolumePercent,
    bool HasActiveCapture);

/// <summary>
/// One entry in the ownership journal. FPM records this before muting; restore uses it, and if the
/// user changed the endpoint meanwhile, restore does nothing (L19). <see cref="IsSession"/> is true
/// for a per-app session target; <see cref="EndpointId"/> then holds the session instance id.
/// </summary>
public sealed record AudioGuardJournalEntry(
    string JournalId,
    string EndpointId,
    bool WasMuted,
    float PreviousVolumePercent,
    string Reason,
    DateTimeOffset RecordedAt,
    bool IsSession = false,
    float? TargetVolumePercent = null);

/// <summary>Where Audio Guard keeps its ownership journal.</summary>
public static class AudioGuardPaths
{
    public static string JournalFilePath =>
        Path.Combine(AppInfo.DataFolder, "audio-guard", "journal.json");
}
