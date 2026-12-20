// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>Mute actions and ownership-journal restore for <see cref="AudioGuardController"/>.</summary>
public sealed partial class AudioGuardController
{
    private const float VolumeTolerancePercent = 0.5f;

    /// <summary>Mutes the speaker endpoint after journaling ownership. False when it did not act.</summary>
    public bool MuteSpeaker(string reason, string endpointId)
    {
        var effects = new Effects();
        bool acted = false;
        lock (_gate)
        {
            if (!_disposed && CanActLocked(effects))
            {
                acted = MuteEndpointLocked(reason, endpointId, effects);
            }
        }

        effects.Flush(this);
        return acted;
    }

    /// <summary>Per-app mode: mutes matching render sessions after the meeting guard.</summary>
    public bool MuteApp(string processName, string reason)
    {
        var effects = new Effects();
        bool acted = false;
        lock (_gate)
        {
            if (!_disposed && CanActLocked(effects))
            {
                acted = MuteAppLocked(processName, reason, effects);
            }
        }

        effects.Flush(this);
        return acted;
    }

    /// <summary>Restores one journal entry or every entry, never overwriting manual changes.</summary>
    public void Restore(string? journalId = null)
    {
        var effects = new Effects();
        lock (_gate)
        {
            if (_disposed)
            {
                return;
            }

            List<AudioGuardJournalEntry> targets = TargetEntriesLocked(journalId);
            if (targets.Count == 0)
            {
                return;
            }

            if (_state == AudioGuardState.Off)
            {
                _sessionController.Start();
                try
                {
                    foreach (AudioGuardJournalEntry entry in targets)
                    {
                        RestoreEntryLocked(entry, effects);
                    }
                }
                finally
                {
                    _sessionController.Stop();
                }
            }
            else
            {
                foreach (AudioGuardJournalEntry entry in targets)
                {
                    RestoreEntryLocked(entry, effects);
                }
            }

            if (_state == AudioGuardState.MutedByFpm && _activeEntries.Count == 0)
            {
                _state = AudioGuardState.Watching;
                effects.States.Add(_state);
            }
        }

        effects.Flush(this);
    }

    private bool MuteAppLocked(string processName, string reason, Effects effects)
    {
        if (string.IsNullOrWhiteSpace(processName))
        {
            effects.Events.Add("Skipped app mute: process name unavailable");
            return false;
        }

        IReadOnlyList<AudioSession> sessions = _sessionController.EnumerateSessions();
        List<AudioSession> matching = sessions
            .Where(session =>
                !string.IsNullOrEmpty(session.Id) &&
                string.Equals(session.ProcessName, processName, StringComparison.OrdinalIgnoreCase))
            .ToList();

        if (matching.Count == 0)
        {
            effects.Events.Add($"Skipped app mute: no active session for {processName}");
            return false;
        }

        if (_meetingGuardEnabled && matching.Any(session => session.HasActiveCapture))
        {
            effects.Events.Add($"Skipped app mute for {processName}: meeting guard capture active");
            return false;
        }

        bool acted = false;
        foreach (AudioSession session in matching)
        {
            if (session.IsMuted)
            {
                continue;
            }

            if (_activeEntries.Any(entry =>
                    entry.IsSession &&
                    string.Equals(entry.EndpointId, session.Id, StringComparison.Ordinal)))
            {
                // The user unmuted the session since FPM muted it; the old ownership entry is stale.
                RemoveOwnedEntryLocked(session.Id, isSession: true, removeFromJournal: true);
            }

            var entry = new AudioGuardJournalEntry(
                Guid.NewGuid().ToString("N"),
                session.Id,
                session.IsMuted,
                session.VolumePercent,
                reason,
                _clock(),
                IsSession: true);

            if (!_journal.TryAdd(entry))
            {
                effects.Events.Add("Skipped mute: ownership journal could not be written");
                continue;
            }

            if (!_sessionController.MuteSession(session.Id))
            {
                _journal.TryRemove(entry.JournalId);
                effects.Events.Add($"Skipped app mute: session {session.Id} mute failed");
                continue;
            }

            _activeEntries.Add(entry);
            acted = true;
            effects.Events.Add($"Muted app {processName}: {reason}");
        }

        if (acted && _state != AudioGuardState.MutedByFpm)
        {
            _state = AudioGuardState.MutedByFpm;
            effects.States.Add(_state);
        }

        return acted;
    }

    private string EndpointLabelLocked(string endpointId)
    {
        try
        {
            foreach (AudioEndpoint endpoint in _deviceWatcher.EnumerateEndpoints())
            {
                if (endpoint.IsPlayback &&
                    string.Equals(endpoint.Id, endpointId, StringComparison.Ordinal))
                {
                    string name = endpoint.FriendlyName;
                    if (!string.IsNullOrWhiteSpace(name) &&
                        !string.Equals(name, "Unavailable", StringComparison.OrdinalIgnoreCase))
                    {
                        return name;
                    }

                    break;
                }
            }
        }
        catch (Exception)
        {
            // A naming failure must never block the mute action or its event.
        }

        return "the default speaker";
    }

    private bool MuteEndpointLocked(string reason, string endpointId, Effects effects)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            effects.Events.Add("Skipped mute: endpoint id unavailable");
            return false;
        }

        string label = EndpointLabelLocked(endpointId);
        AudioEndpointState? previous = _endpointController.GetState(endpointId);
        if (previous is null)
        {
            effects.Events.Add($"Skipped mute: {label} unavailable");
            return false;
        }

        if (previous.IsMuted)
        {
            effects.Events.Add($"Skipped mute: {label} is already muted");
            return false;
        }

        if (previous.VolumePercent <= 0f)
        {
            effects.Events.Add($"Skipped mute: {label} is silent");
            return false;
        }

        // A previous FPM entry for this endpoint whose mute the user removed is stale. Drop it so
        // restore never touches an older change; the new entry records today's state.
        RemoveOwnedEntryLocked(endpointId, isSession: false, removeFromJournal: true);

        var entry = new AudioGuardJournalEntry(
            Guid.NewGuid().ToString("N"),
            endpointId,
            previous.IsMuted,
            previous.VolumePercent,
            reason,
            _clock());

        if (!_journal.TryAdd(entry))
        {
            effects.Events.Add("Skipped mute: ownership journal could not be written");
            return false;
        }

        if (!_endpointController.Mute(endpointId))
        {
            _journal.TryRemove(entry.JournalId);
            effects.Events.Add($"Skipped mute: {label} mute failed");
            return false;
        }

        _activeEntries.Add(entry);
        if (_state != AudioGuardState.MutedByFpm)
        {
            _state = AudioGuardState.MutedByFpm;
            effects.States.Add(_state);
        }

        effects.Events.Add($"Muted {label}: {reason}");
        return true;
    }

    private List<AudioGuardJournalEntry> TargetEntriesLocked(string? journalId)
    {
        IEnumerable<AudioGuardJournalEntry> all = _activeEntries.Concat(_journal.Entries);
        if (!string.IsNullOrEmpty(journalId))
        {
            all = all.Where(entry =>
                string.Equals(entry.JournalId, journalId, StringComparison.Ordinal));
        }

        return all
            .GroupBy(entry => entry.JournalId, StringComparer.Ordinal)
            .Select(group => group.First())
            .ToList();
    }

    private void RestoreEntryLocked(AudioGuardJournalEntry entry, Effects effects)
    {
        if (entry.IsSession)
        {
            AudioSession? session = _sessionController.EnumerateSessions()
                .FirstOrDefault(candidate =>
                    string.Equals(candidate.Id, entry.EndpointId, StringComparison.Ordinal));
            if (session is null)
            {
                RemoveEntryLocked(entry);
                effects.Events.Add($"Restore skipped for session {entry.EndpointId}: session ended or unavailable");
                return;
            }

            if (!IsStillOwned(entry, session.IsMuted, session.VolumePercent))
            {
                RemoveEntryLocked(entry);
                effects.Events.Add($"Restore skipped for session {entry.EndpointId}: user changed it meanwhile");
                return;
            }

            if (_sessionController.RestoreSession(entry.EndpointId, entry.WasMuted, entry.PreviousVolumePercent))
            {
                RemoveEntryLocked(entry);
                effects.Events.Add($"Restored session {entry.EndpointId}: {entry.Reason}");
            }
            else
            {
                effects.Events.Add($"Restore failed for session {entry.EndpointId}");
            }

            return;
        }

        AudioEndpointState? current = _endpointController.GetState(entry.EndpointId);
        if (current is null)
        {
            effects.Events.Add($"Restore skipped for {entry.EndpointId}: endpoint unavailable");
            return;
        }

        if (!IsStillOwned(entry, current.IsMuted, current.VolumePercent))
        {
            RemoveEntryLocked(entry);
            effects.Events.Add($"Restore skipped for {entry.EndpointId}: user changed it meanwhile");
            return;
        }

        if (_endpointController.Restore(entry.EndpointId, entry.WasMuted, entry.PreviousVolumePercent))
        {
            RemoveEntryLocked(entry);
            effects.Events.Add($"Restored {entry.EndpointId}: {entry.Reason}");
        }
        else
        {
            effects.Events.Add($"Restore failed for {entry.EndpointId}");
        }
    }

    private static bool IsStillOwned(
        AudioGuardJournalEntry entry,
        bool currentMuted,
        float currentVolumePercent) =>
        entry.TargetVolumePercent is { } target
            ? currentMuted == entry.WasMuted &&
              Math.Abs(currentVolumePercent - target) <= VolumeTolerancePercent
            : currentMuted &&
              Math.Abs(currentVolumePercent - entry.PreviousVolumePercent) <= VolumeTolerancePercent;

    private void RemoveOwnedEntryLocked(string targetId, bool isSession, bool removeFromJournal)
    {
        List<AudioGuardJournalEntry> matches = _activeEntries
            .Where(entry =>
                entry.IsSession == isSession &&
                string.Equals(entry.EndpointId, targetId, StringComparison.Ordinal))
            .Concat(_journal.Entries.Where(entry =>
                entry.IsSession == isSession &&
                string.Equals(entry.EndpointId, targetId, StringComparison.Ordinal)))
            .GroupBy(entry => entry.JournalId, StringComparer.Ordinal)
            .Select(group => group.First())
            .ToList();

        foreach (AudioGuardJournalEntry entry in matches)
        {
            if (removeFromJournal)
            {
                _journal.TryRemove(entry.JournalId);
            }

            _activeEntries.RemoveAll(candidate =>
                string.Equals(candidate.JournalId, entry.JournalId, StringComparison.Ordinal));
        }
    }

    private void RemoveEntryLocked(AudioGuardJournalEntry entry)
    {
        _journal.TryRemove(entry.JournalId);
        _activeEntries.RemoveAll(candidate =>
            string.Equals(candidate.JournalId, entry.JournalId, StringComparison.Ordinal));
    }
}
