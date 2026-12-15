// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Media;
using System.Windows.Threading;

namespace PCManager.Motion;

/// <summary>
/// Opt-in frame pacing measurement for the U4/V8-21a budget. Enabled only when
/// <c>PCMANAGER_FRAME_TRACE=1</c>. The report uses the display's real refresh interval instead
/// of a hard-coded 16 ms: this laptop's panel runs at 40 Hz (25 ms), where a 16 ms frame is
/// physically impossible. A frame is counted as dropped when its interval exceeds 1.5 refreshes.
/// </summary>
internal sealed class FrameTimingProbe
{
    private const double DroppedFrameFactor = 1.5;
    private const int VerticalRefresh = 116;

    private static readonly bool Enabled =
        string.Equals(Environment.GetEnvironmentVariable("PCMANAGER_FRAME_TRACE"), "1", StringComparison.Ordinal);

    private readonly Stopwatch _clock = new();
    private readonly List<double> _intervals = new();
    private TimeSpan _previous;
    private int _frames;
    private bool _running;
    private string _label = "Motion frame trace";
    private Action<string>? _report;
    private DispatcherTimer? _window;

    /// <summary>Samples for a fixed window, then reports p50/p95 and dropped frames.</summary>
    public void Measure(TimeSpan duration, Action<string>? report = null, string label = "Motion frame trace")
    {
        if (!Enabled)
        {
            return;
        }

        if (_running)
        {
            Stop();
        }

        Start(label, report);

        _window = new DispatcherTimer(DispatcherPriority.Render) { Interval = duration };
        _window.Tick += (_, _) => Stop();
        _window.Start();
    }

    /// <summary>Starts sampling; the caller stops it when the measured operation ends.</summary>
    public void Start(string label, Action<string>? report = null)
    {
        if (!Enabled || _running)
        {
            return;
        }

        _window?.Stop();
        _window = null;
        _label = label;
        _report = report;
        _running = true;
        _clock.Restart();
        _frames = 0;
        _previous = TimeSpan.Zero;
        _intervals.Clear();

        CompositionTarget.Rendering += OnRendering;
    }

    /// <summary>Stops sampling and writes the p50/p95 report. Safe to call twice.</summary>
    public void Stop()
    {
        if (!_running)
        {
            return;
        }

        _running = false;
        CompositionTarget.Rendering -= OnRendering;
        _window?.Stop();
        _window = null;

        if (_frames < 2)
        {
            _report?.Invoke($"{_label}: {_frames} frame(s) observed; not enough samples for a percentile report.");
            return;
        }

        _intervals.Sort();
        double refreshHz = DisplayRefresh.TryGetHz() ?? 60d;
        double expected = 1000d / refreshHz;
        double p50 = Percentile(0.50);
        double p95 = Percentile(0.95);
        double worst = _intervals[^1];
        int dropped = _intervals.Count(interval => interval > expected * DroppedFrameFactor);
        double droppedPercent = dropped * 100d / _intervals.Count;

        _report?.Invoke(
            $"{_label}: {_frames} frames in {_clock.Elapsed.TotalMilliseconds:0} ms at {refreshHz:0.#} Hz; " +
            $"p50 {p50:0.0} ms, p95 {p95:0.0} ms, worst {worst:0.0} ms; " +
            $"{dropped} slow frame(s) over {expected * DroppedFrameFactor:0.0} ms ({droppedPercent:0.0} %).");
    }

    private double Percentile(double percentile)
    {
        int index = (int)Math.Ceiling(percentile * _intervals.Count) - 1;
        return _intervals[Math.Clamp(index, 0, _intervals.Count - 1)];
    }

    private void OnRendering(object? sender, EventArgs e)
    {
        TimeSpan now = _clock.Elapsed;

        if (_frames > 0)
        {
            _intervals.Add((now - _previous).TotalMilliseconds);
        }

        _previous = now;
        _frames++;
    }

    /// <summary>GDI's display refresh, the same 40 Hz signal recorded by W1.</summary>
    private static class DisplayRefresh
    {
        [DllImport("user32.dll")]
        private static extern IntPtr GetDC(IntPtr hWnd);

        [DllImport("user32.dll")]
        private static extern int ReleaseDC(IntPtr hWnd, IntPtr hDc);

        [DllImport("gdi32.dll")]
        private static extern int GetDeviceCaps(IntPtr hDc, int index);

        public static double? TryGetHz()
        {
            IntPtr dc = GetDC(IntPtr.Zero);
            if (dc == IntPtr.Zero)
            {
                return null;
            }

            try
            {
                int hz = GetDeviceCaps(dc, VerticalRefresh);
                return hz is >= 20 and <= 500 ? hz : null;
            }
            finally
            {
                _ = ReleaseDC(IntPtr.Zero, dc);
            }
        }
    }
}
