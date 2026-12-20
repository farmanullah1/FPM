// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Ownership-tracked safe-volume cap for <see cref="AudioGuardController"/>. The previous volume is
/// journaled before lowering; restore only happens while the endpoint is still at the capped level.
/// </summary>
public sealed partial class AudioGuardController
{
    /// <summary>
    /// Caps the endpoint at <paramref name="capPercent"/> after journaling ownership. False when it
    /// did not act (disabled, endpoint unavailable, muted, already at or below the cap, or write failed).
    /// </summary>
    public bool CapSpeaker(string reason, string endpointId, float capPercent)
    {
        var effects = new Effects();
        bool acted = false;
        lock (_gate)
        {
            if (!_disposed && CanActLocked(effects))
            {
                acted = CapEndpointLocked(reason, endpointId, capPercent, effects);
            }
        }

        effects.Flush(this);
        return acted;
    }

    private bool CapEndpointLocked(string reason, string endpointId, float capPercent, Effects effects)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            effects.Events.Add("Skipped volume cap: endpoint id unavailable");
            return false;
        }

        float cap = Math.Clamp(capPercent, 0f, 100f);
        AudioEndpointState? previous = _endpointController.GetState(endpointId);
        if (previous is null)
        {
            effects.Events.Add($"Skipped volume cap: endpoint {endpointId} unavailable");
            return false;
        }

        if (previous.IsMuted)
        {
            effects.Events.Add($"Skipped volume cap: endpoint {endpointId} is muted");
            return false;
        }

        if (previous.VolumePercent <= cap)
        {
            effects.Events.Add($"Skipped volume cap: endpoint {endpointId} is already at or below {cap:0}%");
            return false;
        }

        RemoveOwnedEntryLocked(endpointId, isSession: false, removeFromJournal: true);

        var entry = new AudioGuardJournalEntry(
            Guid.NewGuid().ToString("N"),
            endpointId,
            previous.IsMuted,
            previous.VolumePercent,
            reason,
            _clock(),
            IsSession: false,
            TargetVolumePercent: cap);

        if (!_journal.TryAdd(entry))
        {
            effects.Events.Add("Skipped volume cap: ownership journal could not be written");
            return false;
        }

        if (!_endpointController.SetVolume(endpointId, cap))
        {
            _journal.TryRemove(entry.JournalId);
            effects.Events.Add($"Skipped volume cap: endpoint {endpointId} volume change failed");
            return false;
        }

        _activeEntries.Add(entry);
        if (_state != AudioGuardState.MutedByFpm)
        {
            _state = AudioGuardState.MutedByFpm;
            effects.States.Add(_state);
        }

        effects.Events.Add($"Capped {endpointId} at {cap:0}%: {reason}");
        return true;
    }
}
