// SPDX-License-Identifier: GPL-3.0-or-later

using PCManager.Services.Abstractions;

namespace PCManager.Services.Diagnostics;

/// <summary>
/// V9-91: background heartbeat watchdog that logs a local diagnostic if the UI dispatcher stalls &gt; 2 s.
/// </summary>
public sealed class UiThreadWatchdog : IDisposable
{
    private readonly Action<Action> _postToUi;
    private readonly IAppLogger _logger;
    private readonly TimeSpan _stallThreshold;
    private readonly TimeSpan _pollInterval;
    private readonly CancellationTokenSource _cts = new();
    private readonly Task _monitorTask;

    private long _lastHeartbeatUtcTicks;
    private int _inStall;
    private int _stallCount;
    private long _lastStallMs;

    public UiThreadWatchdog(
        Action<Action> postToUi,
        IAppLogger logger,
        TimeSpan? stallThreshold = null,
        TimeSpan? pollInterval = null)
    {
        _postToUi = postToUi ?? throw new ArgumentNullException(nameof(postToUi));
        _logger = logger ?? throw new ArgumentNullException(nameof(logger));
        _stallThreshold = stallThreshold ?? TimeSpan.FromSeconds(2);
        _pollInterval = pollInterval ?? TimeSpan.FromMilliseconds(500);
        _lastHeartbeatUtcTicks = DateTime.UtcNow.Ticks;

        _monitorTask = Task.Run(MonitorLoopAsync);
    }

    public int StallCount => Volatile.Read(ref _stallCount);
    public long LastStallMs => Interlocked.Read(ref _lastStallMs);

    private async Task MonitorLoopAsync()
    {
        using var timer = new PeriodicTimer(_pollInterval);
        try
        {
            while (await timer.WaitForNextTickAsync(_cts.Token).ConfigureAwait(false))
            {
                try
                {
                    _postToUi(() =>
                    {
                        Interlocked.Exchange(ref _lastHeartbeatUtcTicks, DateTime.UtcNow.Ticks);
                        Interlocked.Exchange(ref _inStall, 0);
                    });
                }
                catch
                {
                    // Dispatcher shutting down; exit cleanly.
                    break;
                }

                long lastTicks = Interlocked.Read(ref _lastHeartbeatUtcTicks);
                TimeSpan elapsed = TimeSpan.FromTicks(DateTime.UtcNow.Ticks - lastTicks);
                if (elapsed > _stallThreshold && Interlocked.CompareExchange(ref _inStall, 1, 0) == 0)
                {
                    long ms = (long)elapsed.TotalMilliseconds;
                    Interlocked.Increment(ref _stallCount);
                    Interlocked.Exchange(ref _lastStallMs, ms);
                    _logger.Error($"FPM was busy: UI thread heartbeat stalled for {ms} ms.");
                }
            }
        }
        catch (OperationCanceledException)
        {
            // Normal shutdown.
        }
    }

    public void Dispose()
    {
        _cts.Cancel();
        try
        {
            _monitorTask.Wait(TimeSpan.FromSeconds(1));
        }
        catch
        {
            // Best-effort shutdown.
        }
        _cts.Dispose();
    }
}
