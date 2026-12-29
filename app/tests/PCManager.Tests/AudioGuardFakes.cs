// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Audio;

namespace PCManager.Tests;

internal sealed class TempJournal : IDisposable
{
    public TempJournal()
    {
        Directory = System.IO.Path.Combine(
            System.IO.Path.GetTempPath(),
            "fpm-audio-guard-" + Guid.NewGuid().ToString("N"));
        System.IO.Directory.CreateDirectory(Directory);
        Path = System.IO.Path.Combine(Directory, "audio-guard", "journal.json");
    }

    public string Directory { get; }

    public string Path { get; }

    public void Dispose()
    {
        try
        {
            System.IO.Directory.Delete(Directory, recursive: true);
        }
        catch (IOException)
        {
            // A locked temp folder must not fail the run.
        }
    }
}

internal sealed class FakeClock(DateTimeOffset start)
{
    public DateTimeOffset Now { get; set; } = start;

    public DateTimeOffset Read() => Now;
}

internal sealed class FakeGuardianProbe : IAudioGuardianProbe
{
    public bool Running { get; set; }

    public int Calls { get; private set; }

    public bool IsRunning()
    {
        Calls++;
        return Running;
    }
}

internal sealed class FakeEndpointController : IEndpointController
{
    private readonly Dictionary<string, AudioEndpointState> _endpoints = new(StringComparer.Ordinal);

    public List<string> GetStateCalls { get; } = new();
    public List<string> MuteCalls { get; } = new();
    public List<(string EndpointId, bool WasMuted, float Volume)> RestoreCalls { get; } = new();
    public HashSet<string> FailMute { get; } = new(StringComparer.Ordinal);
    public HashSet<string> FailRestore { get; } = new(StringComparer.Ordinal);
    public HashSet<string> FailSetVolume { get; } = new(StringComparer.Ordinal);
    public List<(string EndpointId, float Volume)> SetVolumeCalls { get; } = new();

    public int TotalCalls => GetStateCalls.Count + MuteCalls.Count + RestoreCalls.Count;

    public void SetEndpoint(string id, bool muted, float volumePercent) =>
        _endpoints[id] = new AudioEndpointState(id, muted, volumePercent);

    public void RemoveEndpoint(string id) => _endpoints.Remove(id);

    public AudioEndpointState Peek(string id) => _endpoints[id];

    public IReadOnlyList<string> EndpointIds => _endpoints.Keys.OrderBy(id => id, StringComparer.Ordinal).ToList();

    public AudioEndpointState? GetState(string endpointId)
    {
        GetStateCalls.Add(endpointId);
        return _endpoints.TryGetValue(endpointId, out AudioEndpointState? state) ? state : null;
    }

    public bool Mute(string endpointId)
    {
        MuteCalls.Add(endpointId);
        if (!_endpoints.TryGetValue(endpointId, out AudioEndpointState? state) ||
            FailMute.Contains(endpointId))
        {
            return false;
        }

        _endpoints[endpointId] = state with { IsMuted = true };
        return true;
    }

    public bool Restore(string endpointId, bool wasMuted, float previousVolumePercent)
    {
        RestoreCalls.Add((endpointId, wasMuted, previousVolumePercent));
        if (!_endpoints.ContainsKey(endpointId) || FailRestore.Contains(endpointId))
        {
            return false;
        }

        _endpoints[endpointId] = new AudioEndpointState(endpointId, wasMuted, previousVolumePercent);
        return true;
    }

    public bool SetVolume(string endpointId, float volumePercent)
    {
        SetVolumeCalls.Add((endpointId, volumePercent));
        if (!_endpoints.TryGetValue(endpointId, out AudioEndpointState? state) ||
            FailSetVolume.Contains(endpointId))
        {
            return false;
        }

        _endpoints[endpointId] = state with { VolumePercent = volumePercent };
        return true;
    }
}

internal sealed class FakeSessionController : ISessionController
{
    private readonly List<AudioSession> _sessions = new();

    public bool IsStarted { get; private set; }
    public int StartCalls { get; private set; }
    public int StopCalls { get; private set; }
    public int DisposeCalls { get; private set; }
    public int EnumerateCalls { get; private set; }
    public List<string> MuteCalls { get; } = new();
    public List<(string SessionId, bool WasMuted, float Volume)> RestoreCalls { get; } = new();
    public HashSet<string> FailMute { get; } = new(StringComparer.Ordinal);
    public HashSet<string> FailRestore { get; } = new(StringComparer.Ordinal);

    public int TotalCalls => StartCalls + StopCalls + EnumerateCalls + MuteCalls.Count + RestoreCalls.Count;

    public IReadOnlyList<AudioSession> Sessions => _sessions.ToArray();

    public void AddSession(AudioSession session) => _sessions.Add(session);

    public void RemoveSession(string sessionId) =>
        _sessions.RemoveAll(session => string.Equals(session.Id, sessionId, StringComparison.Ordinal));

    public AudioSession? Find(string sessionId) =>
        _sessions.FirstOrDefault(session => string.Equals(session.Id, sessionId, StringComparison.Ordinal));

    public void SetSession(string sessionId, bool muted, float volumePercent, bool? activeCapture = null)
    {
        int index = _sessions.FindIndex(session =>
            string.Equals(session.Id, sessionId, StringComparison.Ordinal));
        if (index < 0)
        {
            return;
        }

        AudioSession session = _sessions[index];
        _sessions[index] = session with
        {
            IsMuted = muted,
            VolumePercent = volumePercent,
            HasActiveCapture = activeCapture ?? session.HasActiveCapture,
        };
    }

    public IReadOnlyList<AudioSession> EnumerateSessions()
    {
        EnumerateCalls++;
        return IsStarted ? _sessions.ToArray() : Array.Empty<AudioSession>();
    }

    public bool MuteSession(string sessionId)
    {
        MuteCalls.Add(sessionId);
        AudioSession? session = Find(sessionId);
        if (!IsStarted || session is null || FailMute.Contains(sessionId))
        {
            return false;
        }

        Replace(session with { IsMuted = true });
        return true;
    }

    public bool RestoreSession(string sessionId, bool wasMuted, float previousVolumePercent)
    {
        RestoreCalls.Add((sessionId, wasMuted, previousVolumePercent));
        AudioSession? session = Find(sessionId);
        if (!IsStarted || session is null || FailRestore.Contains(sessionId))
        {
            return false;
        }

        Replace(session with { IsMuted = wasMuted, VolumePercent = previousVolumePercent });
        return true;
    }

    public void Start()
    {
        StartCalls++;
        IsStarted = true;
    }

    public void Stop()
    {
        StopCalls++;
        IsStarted = false;
    }

    public void Dispose()
    {
        DisposeCalls++;
        IsStarted = false;
    }

    private void Replace(AudioSession session)
    {
        int index = _sessions.FindIndex(candidate =>
            string.Equals(candidate.Id, session.Id, StringComparison.Ordinal));
        _sessions[index] = session;
    }
}

internal sealed class FakeDeviceWatcher : IDeviceWatcher
{
    public List<AudioEndpoint> Endpoints { get; } = new();
    public string? DefaultPlaybackEndpointId { get; set; }
    public bool DefaultPlaybackIsBluetoothFlag { get; set; }
    public bool Connected { get; set; }
    public bool IsStarted { get; private set; }
    public int StartCalls { get; private set; }
    public int StopCalls { get; private set; }
    public int DisposeCalls { get; private set; }
    public int DefaultPlaybackCalls { get; private set; }

    public event Action<string>? EarphonesDisconnected;
    public event Action<string>? EarphonesReconnected;

    public void RaiseDisconnected(string reason = "Earphones disconnected") =>
        EarphonesDisconnected?.Invoke(reason);

    public void RaiseReconnected(string reason = "Earphones reconnected") =>
        EarphonesReconnected?.Invoke(reason);

    public IReadOnlyList<AudioEndpoint> EnumerateEndpoints() => Endpoints.ToArray();

    public string? GetDefaultPlaybackEndpointId()
    {
        DefaultPlaybackCalls++;
        return IsStarted ? DefaultPlaybackEndpointId : null;
    }

    public bool EarphonesConnected() => IsStarted && Connected;

    public bool DefaultPlaybackIsBluetooth() => IsStarted && DefaultPlaybackIsBluetoothFlag;

    public void Start()
    {
        StartCalls++;
        IsStarted = true;
    }

    public void Stop()
    {
        StopCalls++;
        IsStarted = false;
    }

    public void Dispose()
    {
        DisposeCalls++;
        IsStarted = false;
    }
}

internal sealed class FakeDebounceScheduler : IDebounceScheduler
{
    public List<(TimeSpan Delay, FakeDebounceTimer Timer)> Scheduled { get; } = new();

    public IDebounceTimer Schedule(TimeSpan delay, Action callback)
    {
        var timer = new FakeDebounceTimer(callback);
        Scheduled.Add((delay, timer));
        return timer;
    }

    public void FireAll()
    {
        foreach ((_, FakeDebounceTimer timer) in Scheduled.ToArray())
        {
            timer.Fire();
        }
    }

    public int ActiveCount => Scheduled.Count(item => !item.Timer.Cancelled && !item.Timer.Fired);
}

internal sealed class FakeDebounceTimer(Action callback) : IDebounceTimer
{
    public bool Cancelled { get; private set; }
    public bool Fired { get; private set; }

    public void Fire()
    {
        if (Cancelled || Fired)
        {
            return;
        }

        Fired = true;
        callback();
    }

    public void Cancel() => Cancelled = true;

    public void Dispose() => Cancel();
}
