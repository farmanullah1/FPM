// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Per-app session audio controller (<c>IAudioSessionManager2</c> / <c>ISimpleAudioVolume</c>) and
/// meeting guard capture detection. All COM access sits behind this interface so tests use a fake
/// and need no audio hardware.
/// </summary>
public interface ISessionController
{
    /// <summary>
    /// Enumerates the current render sessions. Each session's <see cref="AudioSession.HasActiveCapture"/>
    /// is true when the same process has an active capture session. Empty while stopped.
    /// </summary>
    IReadOnlyList<AudioSession> EnumerateSessions();

    /// <summary>Mutes one render session by its session instance id.</summary>
    bool MuteSession(string sessionId);

    /// <summary>Restores mute and volume for one session by its session instance id.</summary>
    bool RestoreSession(string sessionId, bool wasMuted, float previousVolumePercent);

    void Start();
    void Stop();
    void Dispose();
}
