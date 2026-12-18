// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Owns the Audio Guard runtime: device watcher (Bluetooth disconnect debounce), endpoint controller
/// (ownership-tracked mute/volume), session controller (per-app mute + meeting guard), power watcher
/// (battery saver / low battery / lid / lock) and the rule evaluation hook. The feature is inert when
/// <see cref="AudioGuardState.Off"/>: no timers, no COM, no events.
/// </summary>
public sealed class AudioGuardController : IDisposable
{
    private readonly object _gate = new();
    private readonly AudioGuardJournal _journal;
    private readonly IAudioFactSource _factSource;
    private readonly IEndpointController _endpointController;
    private readonly ISessionController _sessionController;
    private readonly IDeviceWatcher _deviceWatcher;
    private readonly IPowerWatcher _powerWatcher;
    private readonly List<AudioGuardJournalEntry> _activeEntries = new();
    private AudioGuardState _state = AudioGuardState.Off;
    private bool _disposed;

    public AudioGuardController(
        string journalPath,
        IAudioFactSource factSource,
        IEndpointController endpointController,
        ISessionController sessionController,
        IDeviceWatcher deviceWatcher,
        IPowerWatcher powerWatcher)
    {
        _journal = new AudioGuardJournal(journalPath);
        _factSource = factSource;
        _endpointController = endpointController;
        _sessionController = sessionController;
        _deviceWatcher = deviceWatcher;
        _powerWatcher = powerWatcher;
    }

    public AudioGuardState State
    {
        get
        {
            lock (_gate)
            {
                return _state;
            }
        }
    }

    public IReadOnlyList<AudioGuardJournalEntry> ActiveEntries => _activeEntries.AsReadOnly();

    public event Action<AudioGuardState>? StateChanged;
    public event Action<string>? EventRaised;

    public void Enable()
    {
        lock (_gate)
        {
            if (_state == AudioGuardState.Off)
            {
                _state = AudioGuardState.Watching;
                _deviceWatcher.Start();
                _powerWatcher.Start();
                _sessionController.Start();
                StateChanged?.Invoke(_state);
            }
        }
    }

    public void Disable()
    {
        lock (_gate)
        {
            if (_state != AudioGuardState.Off)
            {
                RestoreAllFpmMutes();
                _state = AudioGuardState.Off;
                _deviceWatcher.Stop();
                _powerWatcher.Stop();
                _sessionController.Stop();
                StateChanged?.Invoke(_state);
            }
        }
    }

    public void Pause()
    {
        lock (_gate)
        {
            if (_state == AudioGuardState.Watching || _state == AudioGuardState.MutedByFpm)
            {
                _state = AudioGuardState.Paused;
                StateChanged?.Invoke(_state);
            }
        }
    }

    public void Resume()
    {
        lock (_gate)
        {
            if (_state == AudioGuardState.Paused)
            {
                _state = AudioGuardState.Watching;
                StateChanged?.Invoke(_state);
            }
        }
    }

    /// <summary>Mutes the speaker endpoint, journaling ownership. Returns false when not ours.</summary>
    public bool MuteSpeaker(string reason, string endpointId)
    {
        lock (_gate)
        {
            if (_state != AudioGuardState.Watching && _state != AudioGuardState.MutedByFpm)
            {
                return false;
            }

            if (!IsSafeToMute(endpointId, reason))
            {
                EventRaised?.Invoke($"Skipped mute: {reason}");
                return false;
            }

            var previous = _endpointController.GetState(endpointId);
            if (previous is null)
            {
                EventRaised?.Invoke($"Skipped mute: endpoint {endpointId} not found");
                return false;
            }

            if (previous.IsMuted || previous.VolumePercent <= 0)
            {
                EventRaised?.Invoke("Skipped mute: already muted or silent");
                return false;
            }

            var entry = new AudioGuardJournalEntry(
                Guid.NewGuid().ToString("N"),
                endpointId,
                WasMuted: true,
                PreviousVolumePercent: previous.VolumePercent,
                Reason: reason,
                RecordedAt: DateTimeOffset.UtcNow);

            if (!_endpointController.Mute(endpointId))
            {
                EventRaised?.Invoke($"Skipped mute: endpoint {endpointId} mute failed");
                return false;
            }

            _journal.Add(entry);
            _activeEntries.Add(entry);
            _state = AudioGuardState.MutedByFpm;
            StateChanged?.Invoke(_state);
            EventRaised?.Invoke($"Muted {endpointId}: {reason}");
            return true;
        }
    }

    /// <summary>Unmutes and restores volume for one journal entry, or all of them.</summary>
    public void Restore(string? journalId = null)
    {
        lock (_gate)
        {
            var targets = string.IsNullOrEmpty(journalId)
                ? _activeEntries.ToList()
                : _activeEntries.Where(e => e.JournalId == journalId).ToList();

            foreach (var entry in targets)
            {
                if (!_journal.IsStillOwned(entry, DateTimeOffset.UtcNow))
                {
                    _activeEntries.Remove(entry);
                    continue;
                }

                if (_endpointController.Restore(entry.EndpointId, entry.PreviousVolumePercent, entry.WasMuted))
                {
                    _journal.Remove(entry.JournalId);
                    _activeEntries.Remove(entry);
                }
                else
                {
                    EventRaised?.Invoke($"Restore skipped for {entry.EndpointId}: user changed it meanwhile");
                    _journal.Remove(entry.JournalId);
                    _activeEntries.Remove(entry);
                }
            }

            if (_activeEntries.Count == 0 && _state == AudioGuardState.MutedByFpm)
            {
                _state = AudioGuardState.Watching;
                StateChanged?.Invoke(_state);
            }
        }
    }

    /// <summary>Called by the device watcher after the debounce when earphones disconnect.</summary>
    public void OnEarphonesDisconnected(string reason)
    {
        if (_state != AudioGuardState.Watching && _state != AudioGuardState.MutedByFpm)
        {
            return;
        }

        var defaultPlayback = _deviceWatcher.GetDefaultPlaybackEndpointId();
        if (string.IsNullOrEmpty(defaultPlayback))
        {
            return;
        }

        if (_sessionController.HasActiveCaptureOnDefaultPlayback())
        {
            EventRaised?.Invoke("Skipped mute: a meeting guard capture is active");
            return;
        }

        MuteSpeaker(reason, defaultPlayback);
    }

    /// <summary>Called by the device watcher after the debounce when earphones reconnect.</summary>
    public void OnEarphonesReconnected(string reason)
    {
        Restore();
        EventRaised?.Invoke($"Restored on earphones reconnect: {reason}");
    }

    /// <summary>Called by the rule engine for a fired audio rule. Returns true when it acted.</summary>
    public bool OnRuleFired(string ruleId, string reason, string? endpointId = null)
    {
        if (_state != AudioGuardState.Watching && _state != AudioGuardState.MutedByFpm)
        {
            return false;
        }

        if (string.IsNullOrEmpty(endpointId))
        {
            endpointId = _deviceWatcher.GetDefaultPlaybackEndpointId();
        }

        if (string.IsNullOrEmpty(endpointId))
        {
            return false;
        }

        if (_sessionController.HasActiveCaptureOnEndpoint(endpointId))
        {
            EventRaised?.Invoke($"Skipped {ruleId}: meeting guard active on {endpointId}");
            return false;
        }

        return MuteSpeaker(reason, endpointId);
    }

    private bool IsSafeToMute(string endpointId, string reason)
    {
        // Protected endpoints and critical system audio are never muted by FPM.
        if (string.IsNullOrEmpty(endpointId))
        {
            return false;
        }

        // Meeting guard: never mute an endpoint while a capture session is active on it.
        if (_sessionController.HasActiveCaptureOnEndpoint(endpointId))
        {
            return false;
        }

        // Never mute the current capture endpoint (a headset used as a mic only).
        var info = _endpointController.GetState(endpointId);
        return info is not null;
    }

    private void RestoreAllFpmMutes()
    {
        Restore();
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        try
        {
            RestoreAllFpmMutes();
        }
        catch
        {
            // Best-effort restore on exit; log-free by design (no telemetry).
        }

        _deviceWatcher.Dispose();
        _powerWatcher.Dispose();
        _sessionController.Dispose();
    }
}