// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Audio;

/// <summary>Maps persisted Audio Guard settings to the runtime option records.</summary>
public static class AudioGuardSettingsMapper
{
    public static AudioRuleOptions ToRuleOptions(AppSettings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        return new AudioRuleOptions(
            settings.AudioGuardMode,
            settings.AudioGuardSafeVolumeCapPercent,
            settings.AudioGuardPauseMediaOnDisconnect,
            settings.AudioGuardRememberVolumePerDevice,
            settings.AudioGuardPerAppProcesses.ToHashSet(StringComparer.OrdinalIgnoreCase));
    }

    public static AudioQuietHours ToQuietHours(AppSettings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        return new AudioQuietHours(
            settings.AudioGuardQuietHoursEnabled,
            TimeOnly.FromTimeSpan(TimeSpan.FromMinutes(Math.Clamp(settings.AudioGuardQuietStartMinutes, 0, 1439))),
            TimeOnly.FromTimeSpan(TimeSpan.FromMinutes(Math.Clamp(settings.AudioGuardQuietEndMinutes, 0, 1439))),
            settings.AudioGuardQuietDays
                .Where(day => day is >= 0 and <= 6)
                .Select(day => (DayOfWeek)day)
                .ToHashSet());
    }
}

/// <summary>
/// One owner for the Audio Guard runtime (card V9-12): enables/disables from settings, applies
/// changed options live, runs the timed "Pause 15 min / 1 h" countdown, syncs the opt-in sign-in
/// entry, and exposes tray "Mute now / Unmute now". Off stays inert: nothing starts until enabled.
/// </summary>
public interface IAudioGuardRuntime : IDisposable
{
    AudioGuardController Controller { get; }

    AudioRuleCoordinator Coordinator { get; }

    bool IsEnabled { get; }

    AudioGuardState State { get; }

    DateTimeOffset? PauseUntil { get; }

    bool IsPausedByTimer { get; }

    string? LastError { get; }

    event Action? Changed;

    void StartIfEnabled();

    void SetEnabled(bool enabled);

    void ApplySettings();

    void PauseFor(TimeSpan duration);

    void PauseUntilRestart();

    void Resume();

    void MuteNow();

    void UnmuteNow();
}

public sealed class AudioGuardRuntime : IAudioGuardRuntime
{
    private readonly ISettingsService _settings;
    private readonly AudioGuardController _controller;
    private readonly IPowerWatcher _power;
    private readonly AudioRuleCoordinator _coordinator;
    private readonly IDeviceWatcher _devices;
    private readonly AudioGuardFactSource _facts;
    private readonly IAudioGuardAutoStart _autoStart;
    private readonly IDebounceScheduler _scheduler;
    private readonly Func<DateTimeOffset> _clock;
    private readonly object _gate = new();
    private IDebounceTimer? _pauseTimer;
    private DateTimeOffset? _pauseUntil;
    private bool _disposed;
    private string? _lastError;

    public AudioGuardRuntime(
        ISettingsService settings,
        AudioGuardController controller,
        IPowerWatcher power,
        AudioRuleCoordinator coordinator,
        IDeviceWatcher devices,
        AudioGuardFactSource facts,
        IAudioGuardAutoStart autoStart,
        IDebounceScheduler scheduler,
        Func<DateTimeOffset>? clock = null)
    {
        _settings = settings ?? throw new ArgumentNullException(nameof(settings));
        _controller = controller ?? throw new ArgumentNullException(nameof(controller));
        _power = power ?? throw new ArgumentNullException(nameof(power));
        _coordinator = coordinator ?? throw new ArgumentNullException(nameof(coordinator));
        _devices = devices ?? throw new ArgumentNullException(nameof(devices));
        _facts = facts ?? throw new ArgumentNullException(nameof(facts));
        _autoStart = autoStart ?? throw new ArgumentNullException(nameof(autoStart));
        _scheduler = scheduler ?? throw new ArgumentNullException(nameof(scheduler));
        _clock = clock ?? (() => DateTimeOffset.Now);
    }

    public AudioGuardController Controller => _controller;

    public AudioRuleCoordinator Coordinator => _coordinator;

    public bool IsEnabled => _settings.Current.AudioGuardEnabled;

    public AudioGuardState State => _controller.State;

    public DateTimeOffset? PauseUntil
    {
        get
        {
            lock (_gate)
            {
                return _pauseUntil;
            }
        }
    }

    public bool IsPausedByTimer => PauseUntil is { } until && _clock() < until;

    public string? LastError
    {
        get
        {
            lock (_gate)
            {
                return _lastError;
            }
        }
    }

    public event Action? Changed;

    public void StartIfEnabled()
    {
        if (_disposed)
        {
            return;
        }

        bool enabled = _settings.Current.AudioGuardEnabled;
        ApplySettings();
        _controller.StartFromSettings(enabled);

        if (enabled)
        {
            _power.Start();
            _coordinator.Attach();
            _coordinator.EvaluateNow();
        }

        SyncAutoStart(enabled);
        Changed?.Invoke();
    }

    public void SetEnabled(bool enabled)
    {
        if (_disposed)
        {
            return;
        }

        _settings.Current.AudioGuardEnabled = enabled;
        _settings.Save();
        ApplySettings();

        if (enabled)
        {
            _controller.Enable();
            _power.Start();
            _coordinator.Attach();
            _coordinator.EvaluateNow();
        }
        else
        {
            CancelPauseLocked();
            _coordinator.Detach();
            _power.Stop();
            _controller.Disable();
        }

        SyncAutoStart(enabled);
        Changed?.Invoke();
    }

    public void ApplySettings()
    {
        if (_disposed)
        {
            return;
        }

        AppSettings current = _settings.Current;
        _coordinator.Options = AudioGuardSettingsMapper.ToRuleOptions(current);
        _facts.QuietHours = AudioGuardSettingsMapper.ToQuietHours(current);
        _controller.RestoreOnReconnect = current.AudioGuardRestoreOnReconnect;
        _controller.RestoreDelaySeconds = Math.Clamp(current.AudioGuardRestoreDelaySeconds, 0, 60);
        SyncAutoStart(current.AudioGuardEnabled);
    }

    public void PauseFor(TimeSpan duration)
    {
        if (_disposed || duration <= TimeSpan.Zero)
        {
            return;
        }

        lock (_gate)
        {
            CancelPauseLocked();
            _controller.Pause();
            _pauseUntil = _clock().Add(duration);
            _pauseTimer = _scheduler.Schedule(duration, OnPauseElapsed);
        }

        Changed?.Invoke();
    }

    public void PauseUntilRestart()
    {
        if (_disposed)
        {
            return;
        }

        lock (_gate)
        {
            CancelPauseLocked();
            _controller.Pause();
        }

        Changed?.Invoke();
    }

    public void Resume()
    {
        if (_disposed)
        {
            return;
        }

        lock (_gate)
        {
            CancelPauseLocked();
        }

        _controller.Resume();
        Changed?.Invoke();
    }

    public void MuteNow()
    {
        if (_disposed || !_settings.Current.AudioGuardEnabled)
        {
            return;
        }

        if (_controller.State is AudioGuardState.Off or AudioGuardState.Paused)
        {
            return;
        }

        AppSettings current = _settings.Current;

        if (current.AudioGuardMode == AudioGuardMode.PerApp &&
            current.AudioGuardPerAppProcesses.Count > 0)
        {
            foreach (string process in current.AudioGuardPerAppProcesses)
            {
                _controller.MuteApp(process, "Muted from tray");
            }
        }
        else
        {
            string? endpointId = _devices.GetDefaultPlaybackEndpointId();

            if (!string.IsNullOrEmpty(endpointId))
            {
                _controller.MuteSpeaker("Muted from tray", endpointId);
            }
        }

        Changed?.Invoke();
    }

    public void UnmuteNow()
    {
        if (_disposed)
        {
            return;
        }

        _controller.Restore();
        Changed?.Invoke();
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        lock (_gate)
        {
            CancelPauseLocked();
        }

        _coordinator.Detach();
        _power.Stop();
        _controller.Dispose();
        _disposed = true;
    }

    private void OnPauseElapsed()
    {
        lock (_gate)
        {
            _pauseTimer = null;
            _pauseUntil = null;
        }

        if (!_disposed)
        {
            _controller.Resume();
            Changed?.Invoke();
        }
    }

    private void CancelPauseLocked()
    {
        _pauseTimer?.Cancel();
        _pauseTimer = null;
        _pauseUntil = null;
    }

    private void SyncAutoStart(bool featureEnabled)
    {
        bool want = featureEnabled && _settings.Current.AudioGuardAutoStart;
        OperationResult result = _autoStart.Sync(want);

        lock (_gate)
        {
            _lastError = result.Success ? null : result.Message;
        }
    }
}
