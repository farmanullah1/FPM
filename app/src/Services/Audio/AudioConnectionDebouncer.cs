// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Audio;

/// <summary>
/// Debounces Bluetooth earphone connection changes: a change must survive the debounce window before
/// it is reported, and a brief flap cancels the pending notification. The scheduler is injected so
/// tests fire the timer deterministically without audio hardware.
/// </summary>
public sealed class AudioConnectionDebouncer : IDisposable
{
    private readonly object _gate = new();
    private readonly IDebounceScheduler _scheduler;
    private readonly TimeSpan _delay;

    private IDebounceTimer? _pending;
    private int _generation;
    private bool _reported;
    private bool _initialized;
    private bool _disposed;

    public AudioConnectionDebouncer(IDebounceScheduler? scheduler = null, TimeSpan? delay = null)
    {
        _scheduler = scheduler ?? new TimerDebounceScheduler();
        _delay = delay ?? TimeSpan.FromSeconds(3);
    }

    public event Action<string>? Disconnected;
    public event Action<string>? Reconnected;

    public bool ReportedConnected
    {
        get
        {
            lock (_gate)
            {
                return _reported;
            }
        }
    }

    /// <summary>Sets the starting state once the watcher starts; raises no event.</summary>
    public void SetInitial(bool connected)
    {
        lock (_gate)
        {
            IDebounceTimer? pending = _pending;
            _pending = null;
            _generation++;
            _reported = connected;
            _initialized = true;
            pending?.Cancel();
        }
    }

    /// <summary>Reports the current observed connection state from a device notification.</summary>
    public void Report(bool connected)
    {
        IDebounceTimer? previous;
        int generation;

        lock (_gate)
        {
            if (_disposed || !_initialized)
            {
                return;
            }

            previous = _pending;
            _pending = null;
            generation = ++_generation;
            if (connected == _reported)
            {
                previous?.Cancel();
                return;
            }
        }

        previous?.Cancel();
        IDebounceTimer timer = _scheduler.Schedule(_delay, () => Complete(generation, connected));

        bool keep;
        lock (_gate)
        {
            keep = !_disposed && _initialized && _generation == generation;
            if (keep)
            {
                _pending = timer;
            }
        }

        if (!keep)
        {
            timer.Cancel();
        }
    }

    /// <summary>Stops reporting and cancels any pending debounce.</summary>
    public void Stop()
    {
        lock (_gate)
        {
            IDebounceTimer? pending = _pending;
            _pending = null;
            _generation++;
            _initialized = false;
            pending?.Cancel();
        }
    }

    public void Dispose()
    {
        lock (_gate)
        {
            _disposed = true;
        }

        Stop();
    }

    private void Complete(int generation, bool connected)
    {
        bool reconnected;

        lock (_gate)
        {
            if (_disposed || !_initialized || _generation != generation)
            {
                return;
            }

            _pending = null;
            _generation++;
            if (connected == _reported)
            {
                return;
            }

            _reported = connected;
            reconnected = connected;
        }

        if (reconnected)
        {
            Reconnected?.Invoke("Earphones reconnected");
        }
        else
        {
            Disconnected?.Invoke("Earphones disconnected");
        }
    }
}
