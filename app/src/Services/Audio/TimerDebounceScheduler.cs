// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Audio;

/// <summary>Production debounce scheduler backed by a one-shot <see cref="Timer"/>.</summary>
public sealed class TimerDebounceScheduler : IDebounceScheduler
{
    public IDebounceTimer Schedule(TimeSpan delay, Action callback)
    {
        ArgumentNullException.ThrowIfNull(callback);
        return new TimerHandle(delay < TimeSpan.Zero ? TimeSpan.Zero : delay, callback);
    }

    private sealed class TimerHandle : IDebounceTimer
    {
        private readonly Timer _timer;
        private int _cancelled;

        public TimerHandle(TimeSpan delay, Action callback)
        {
            Timer? timer = null;
            timer = new Timer(
                _ =>
                {
                    if (Interlocked.Exchange(ref _cancelled, 1) != 0)
                    {
                        return;
                    }

                    try
                    {
                        callback();
                    }
                    finally
                    {
                        timer?.Dispose();
                    }
                },
                null,
                delay,
                Timeout.InfiniteTimeSpan);
            _timer = timer;
        }

        public void Cancel()
        {
            if (Interlocked.Exchange(ref _cancelled, 1) == 0)
            {
                _timer.Dispose();
            }
        }

        public void Dispose() => Cancel();
    }
}
