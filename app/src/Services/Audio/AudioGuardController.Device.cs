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
        int delaySeconds;
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state is not (AudioGuardState.Watching or AudioGuardState.MutedByFpm))
            {
                return;
            }

            if (!_restoreOnReconnect)
            {
                effects.Events.Add($"Earphones reconnected: {reason} (automatic restore is off)");
                delaySeconds = -1;
            }
            else
            {
                delaySeconds = _restoreDelaySeconds;
            }

            if (delaySeconds < 0)
            {
                // Automatic restore is off: log only and flush outside the lock.
            }
            else if (delaySeconds <= 0)
            {
                RestoreAfterReconnectLocked(reason, effects);
            }

            if (delaySeconds <= 0)
            {
                RestoreAfterReconnectLocked(reason, effects);
            }
        }

        if (delaySeconds > 0)
        {
            _ = RestoreAfterReconnectAsync(reason, delaySeconds);
            return;
        }

        effects.Flush(this);
    }

    private void RestoreAfterReconnectLocked(string reason, Effects effects)
    {
        RecoverJournalLocked(entry => true, effects);

        if (_state == AudioGuardState.MutedByFpm && _activeEntries.Count == 0)
        {
            _state = AudioGuardState.Watching;
            effects.States.Add(_state);
        }

        effects.Events.Add($"Earphones reconnected: {reason}");
    }

    private async Task RestoreAfterReconnectAsync(string reason, int delaySeconds)
    {
        try
        {
            await Task.Delay(TimeSpan.FromSeconds(delaySeconds)).ConfigureAwait(false);
        }
        catch (TaskCanceledException)
        {
            return;
        }

        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || !_restoreOnReconnect ||
                _state is not (AudioGuardState.Watching or AudioGuardState.MutedByFpm))
            {
                return;
            }

            RestoreAfterReconnectLocked(reason, effects);
        }

        effects.Flush(this);
    }
}
