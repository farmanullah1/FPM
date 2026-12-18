// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>One endpoint's current volume/mute state.</summary>
public sealed record AudioEndpointState(string EndpointId, bool IsMuted, float VolumePercent);

/// <summary>
/// Endpoint audio controller (<c>IAudioEndpointVolume</c>). All COM access sits behind this
/// interface so tests use a fake and need no audio hardware. The controller verifies ownership
/// from the journal before calling <see cref="Restore"/>.
/// </summary>
public interface IEndpointController
{
    AudioEndpointState? GetState(string endpointId);

    /// <summary>Mutes the endpoint. Returns false when the endpoint is gone or the call fails.</summary>
    bool Mute(string endpointId);

    /// <summary>
    /// Unmutes/restores mute and sets the volume back to <paramref name="previousVolumePercent"/>
    /// without touching any other endpoint.
    /// </summary>
    bool Restore(string endpointId, bool wasMuted, float previousVolumePercent);

    /// <summary>Sets the volume without touching mute state (used by the safe-volume cap).</summary>
    bool SetVolume(string endpointId, float volumePercent);
}
