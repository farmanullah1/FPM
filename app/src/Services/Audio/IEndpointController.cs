// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>One endpoint's current volume/mute state.</summary>
public sealed record AudioEndpointState(string EndpointId, bool IsMuted, float VolumePercent);

/// <summary>COM-backed endpoint controller (IAudioEndpointVolume). Ownership-tracked mute/volume.</summary>
public interface IEndpointController
{
    AudioEndpointState? GetState(string endpointId);

    /// <summary>Mutes the endpoint. Returns false when the COM call fails.</summary>
    bool Mute(string endpointId);

    /// <summary>
    /// Unmutes and sets the volume back to <paramref name="previousVolumePercent"/> only when the
    /// endpoint still matches what FPM recorded; a newer manual change means no restore.
    /// </summary>
    bool Restore(string endpointId, float previousVolumePercent, bool wasMuted);

    /// <summary>Sets the volume without touching mute state (used by the safe-volume cap).</summary>
    bool SetVolume(string endpointId, float volumePercent);
}