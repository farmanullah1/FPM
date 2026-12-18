// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>COM-backed session controller (IAudioSessionManager2 / IAudioCaptureControl).</summary>
public interface ISessionController
{
    /// <summary>True when a capture session is active on the endpoint (meeting guard).</summary>
    bool HasActiveCaptureOnEndpoint(string endpointId);

    /// <summary>True when any capture session is active on the default playback endpoint.</summary>
    bool HasActiveCaptureOnDefaultPlayback();

    /// <summary>Mutes the session's audio on the endpoint, if FPM owns the decision.</summary>
    bool MuteSession(string sessionId);

    void Start();
    void Stop();
    void Dispose();
}