// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>Debounced device events for <see cref="AudioGuardController"/>.</summary>
public sealed partial class AudioGuardController
{
    private void SubscribeLocked()
    {
        if (_subscribed)
        {
            return;
        }

        _deviceWatcher.EarphonesDisconnected += OnEarphonesDisconnected;
        _deviceWatcher.EarphonesReconnected += OnEarphonesReconnected;
        _subscribed = true;
    }

    private void UnsubscribeLocked()
    {
        if (!_subscribed)
        {
            return;
        }

        _deviceWatcher.EarphonesDisconnected -= OnEarphonesDisconnected;
        _deviceWatcher.EarphonesReconnected -= OnEarphonesReconnected;
        _subscribed = false;
    }

    private void OnEarphonesDisconnected(string reason)
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state == AudioGuardState.Off)
            {
                return;
            }

            if (CanActLocked(effects))
            {
                string? endpointId = _deviceWatcher.GetDefaultPlaybackEndpointId();
                if (!string.IsNullOrEmpty(endpointId))
                {
                    MuteEndpointLocked(reason, endpointId, effects);
                }
                else
                {
                    effects.Events.Add("Skipped mute: default playback endpoint unavailable");
                }
            }
        }

        effects.Flush(this);
    }

    private void OnEarphonesReconnected(string reason)
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state is not (AudioGuardState.Watching or AudioGuardState.MutedByFpm))
            {
                return;
            }

            RecoverJournalLocked(entry => true, effects);

            if (_state == AudioGuardState.MutedByFpm && _activeEntries.Count == 0)
            {
                _state = AudioGuardState.Watching;
                effects.States.Add(_state);
            }

            effects.Events.Add($"Earphones reconnected: {reason}");
        }

        effects.Flush(this);
    }
}
