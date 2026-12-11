// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;

namespace PCManager.Services.Toolbox;

/// <summary>One shared Pomodoro timer used by the AI Tools window and the toolbar.</summary>
public sealed class FocusTimerService : IFocusTimerService, IDisposable
{
    private readonly object _gate = new();
    private readonly Timer _timer;
    private int _totalSeconds = 25 * 60;
    private int _remainingSeconds = 25 * 60;
    private bool _running;
    private bool _complete;

    public FocusTimerService()
    {
        _timer = new Timer(Tick, null, TimeSpan.FromSeconds(1), TimeSpan.FromSeconds(1));
    }

    public event EventHandler? Changed;

    public FocusTimerSnapshot Snapshot
    {
        get
        {
            lock (_gate)
            {
                return new FocusTimerSnapshot(
                    _running,
                    _complete,
                    TimeSpan.FromSeconds(Math.Max(0, _remainingSeconds)),
                    Math.Max(1, _totalSeconds / 60));
            }
        }
    }

    public void Start(int minutes)
    {
        lock (_gate)
        {
            _totalSeconds = Math.Clamp(minutes, 1, 180) * 60;
            _remainingSeconds = _totalSeconds;
            _running = true;
            _complete = false;
        }

        Changed?.Invoke(this, EventArgs.Empty);
    }

    public void TogglePause()
    {
        lock (_gate)
        {
            if (_complete)
            {
                return;
            }

            _running = !_running;
        }

        Changed?.Invoke(this, EventArgs.Empty);
    }

    public void Reset()
    {
        lock (_gate)
        {
            _remainingSeconds = _totalSeconds;
            _running = false;
            _complete = false;
        }

        Changed?.Invoke(this, EventArgs.Empty);
    }

    private void Tick(object? state)
    {
        bool notify = false;

        lock (_gate)
        {
            if (!_running || _complete)
            {
                return;
            }

            _remainingSeconds--;
            if (_remainingSeconds <= 0)
            {
                _remainingSeconds = 0;
                _running = false;
                _complete = true;
            }

            notify = true;
        }

        if (notify)
        {
            Changed?.Invoke(this, EventArgs.Empty);
        }
    }

    public void Dispose() => _timer.Dispose();
}