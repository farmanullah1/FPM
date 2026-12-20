// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Audio;

/// <summary>
/// Owns the Audio Guard runtime: lifecycle (Off/Watching/MutedByFpm/Paused), ownership journal
/// recovery, debounced device events and Audio Guardian coexistence. The feature is inert when
/// Off: no timers, no COM, no events.
/// </summary>
public sealed partial class AudioGuardController : IDisposable
{
    private readonly object _gate = new();
    private readonly AudioGuardJournal _journal;
    private readonly IEndpointController _endpointController;
    private readonly ISessionController _sessionController;
    private readonly IDeviceWatcher _deviceWatcher;
    private readonly IAudioGuardianProbe _guardianProbe;
    private readonly Func<DateTimeOffset> _clock;
    private readonly List<AudioGuardJournalEntry> _activeEntries = new();

    private AudioGuardState _state = AudioGuardState.Off;
    private bool _coexistenceWarned;
    private bool _meetingGuardEnabled;
    private bool _restoreOnReconnect = true;
    private int _restoreDelaySeconds;
    private bool _autoMuteOnDisconnect = true;
    private bool _subscribed;
    private bool _disposed;

    public AudioGuardController(
        string journalPath,
        IEndpointController endpointController,
        ISessionController sessionController,
        IDeviceWatcher deviceWatcher,
        IAudioGuardianProbe guardianProbe,
        IAppLogger? logger = null,
        Func<DateTimeOffset>? clock = null,
        bool meetingGuardEnabled = false)
    {
        _journal = new AudioGuardJournal(journalPath, logger);
        _endpointController = endpointController;
        _sessionController = sessionController;
        _deviceWatcher = deviceWatcher;
        _guardianProbe = guardianProbe;
        _clock = clock ?? (() => DateTimeOffset.UtcNow);
        _meetingGuardEnabled = meetingGuardEnabled;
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

    public IReadOnlyList<AudioGuardJournalEntry> ActiveEntries
    {
        get
        {
            lock (_gate)
            {
                return _activeEntries.ToArray();
            }
        }
    }

    /// <summary>True when the file exists but could not be used and is left untouched.</summary>
    public bool IsJournalBlocked => _journal.IsBlocked;

    /// <summary>True when a journal from an earlier run still has entries to recover.</summary>
    public bool HasPendingRecovery => _journal.Entries.Count > 0;

    /// <summary>Meeting guard: while on, an app with an active capture session is never muted.</summary>
    public bool MeetingGuardEnabled
    {
        get
        {
            lock (_gate)
            {
                return _meetingGuardEnabled;
            }
        }

        set
        {
            lock (_gate)
            {
                _meetingGuardEnabled = value;
            }
        }
    }

    /// <summary>V9-12: restore muted sound automatically when earphones reconnect (default on).</summary>
    public bool RestoreOnReconnect
    {
        get
        {
            lock (_gate)
            {
                return _restoreOnReconnect;
            }
        }

        set
        {
            lock (_gate)
            {
                _restoreOnReconnect = value;
            }
        }
    }

    /// <summary>V9-12: optional wait before the automatic reconnect restore; 0 restores at once.</summary>
    public int RestoreDelaySeconds
    {
        get
        {
            lock (_gate)
            {
                return _restoreDelaySeconds;
            }
        }

        set
        {
            lock (_gate)
            {
                _restoreDelaySeconds = Math.Clamp(value, 0, 60);
            }
        }
    }

    /// <summary>
    /// V9-12 follow-up: core behaviour mutes directly on disconnect unless the rule coordinator owns
    /// audio actions (then the enabled disconnect rule decides).
    /// </summary>
    public bool AutoMuteOnDisconnect
    {
        get
        {
            lock (_gate)
            {
                return _autoMuteOnDisconnect;
            }
        }

        set
        {
            lock (_gate)
            {
                _autoMuteOnDisconnect = value;
            }
        }
    }

    public event Action<AudioGuardState>? StateChanged;
    public event Action<string>? EventRaised;
    public event Action<string>? WarningRaised;

    /// <summary>
    /// App startup hook: enables watching when the setting is on, otherwise restores any journal
    /// left by an earlier crash (only touching audio hardware when such an entry exists).
    /// </summary>
    public void StartFromSettings(bool enabled)
    {
        if (enabled)
        {
            Enable();
        }
        else
        {
            RecoverPending();
        }
    }

    public void Enable()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state != AudioGuardState.Off)
            {
                return;
            }

            SubscribeLocked();
            _deviceWatcher.Start();
            _sessionController.Start();
            RecoverJournalLocked(entry => true, effects);

            if (_guardianProbe.IsRunning())
            {
                WarnOnceLocked(effects);
                _state = AudioGuardState.Paused;
            }
            else
            {
                _state = AudioGuardState.Watching;
            }

            effects.States.Add(_state);
        }

        effects.Flush(this);
    }

    public void Disable()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state == AudioGuardState.Off)
            {
                return;
            }

            DisableLocked(effects);
        }

        effects.Flush(this);
    }

    /// <summary>Crash recovery for a journal left by an earlier run while the feature is off.</summary>
    public void RecoverPending()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state != AudioGuardState.Off || _journal.Entries.Count == 0)
            {
                return;
            }

            RestoreWithTemporarySessionLocked(effects);
        }

        effects.Flush(this);
    }

    public void Pause()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed || _state is not (AudioGuardState.Watching or AudioGuardState.MutedByFpm))
            {
                return;
            }

            _state = AudioGuardState.Paused;
            effects.States.Add(_state);
        }

        effects.Flush(this);
    }

    public void Resume()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (!_disposed && _state == AudioGuardState.Paused)
            {
                if (_guardianProbe.IsRunning())
                {
                    WarnOnceLocked(effects);
                }
                else
                {
                    _state = _activeEntries.Count > 0
                        ? AudioGuardState.MutedByFpm
                        : AudioGuardState.Watching;
                    effects.States.Add(_state);
                }
            }
        }

        effects.Flush(this);
    }

    public void Dispose()
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed)
            {
                return;
            }

            if (_state != AudioGuardState.Off)
            {
                DisableLocked(effects);
            }
            else if (_journal.Entries.Count > 0)
            {
                RestoreWithTemporarySessionLocked(effects);
            }

            _disposed = true;
            _deviceWatcher.Dispose();
            _sessionController.Dispose();
        }

        effects.Flush(this);
    }

    private void DisableLocked(Effects effects)
    {
        RecoverJournalLocked(entry => true, effects);
        UnsubscribeLocked();
        _deviceWatcher.Stop();
        _sessionController.Stop();
        _activeEntries.Clear();
        _state = AudioGuardState.Off;
        effects.States.Add(_state);
    }

    private void RestoreWithTemporarySessionLocked(Effects effects)
    {
        _sessionController.Start();
        try
        {
            RecoverJournalLocked(entry => true, effects);
        }
        finally
        {
            _sessionController.Stop();
        }
    }

    private void RecoverJournalLocked(
        Func<AudioGuardJournalEntry, bool> filter,
        Effects effects)
    {
        foreach (AudioGuardJournalEntry entry in _journal.Entries.Where(filter).ToList())
        {
            RestoreEntryLocked(entry, effects);
        }
    }

    private bool CanActLocked(Effects effects)
    {
        if (_state is not (AudioGuardState.Watching or AudioGuardState.MutedByFpm))
        {
            return false;
        }

        if (_guardianProbe.IsRunning())
        {
            WarnOnceLocked(effects);
            if (_state != AudioGuardState.Paused)
            {
                _state = AudioGuardState.Paused;
                effects.States.Add(_state);
            }

            effects.Events.Add("Skipped mute: another audio guard is running");
            return false;
        }

        return true;
    }

    private void WarnOnceLocked(Effects effects)
    {
        if (_coexistenceWarned)
        {
            return;
        }

        _coexistenceWarned = true;
        effects.Warnings.Add("Another audio guard is running");
    }

    private sealed class Effects
    {
        public List<AudioGuardState> States { get; } = new();
        public List<string> Events { get; } = new();
        public List<string> Warnings { get; } = new();

        public bool IsEmpty => States.Count == 0 && Events.Count == 0 && Warnings.Count == 0;

        public void Flush(AudioGuardController owner)
        {
            foreach (string warning in Warnings)
            {
                owner.WarningRaised?.Invoke(warning);
            }

            foreach (AudioGuardState state in States)
            {
                owner.StateChanged?.Invoke(state);
            }

            foreach (string message in Events)
            {
                owner.EventRaised?.Invoke(message);
            }
        }
    }
}
