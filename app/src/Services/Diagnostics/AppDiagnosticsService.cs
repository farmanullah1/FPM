// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Diagnostics;

public sealed class AppDiagnosticsService : IAppDiagnosticsService
{
    private readonly IProcessMetricsReader _reader;
    private readonly IAppLogger _logger;
    private readonly Func<DateTime> _clock;

    private ProcessMetricsSnapshot? _previous;
    private DateTime? _previousAt;

    public AppDiagnosticsService(
        IProcessMetricsReader reader,
        IAppLogger logger,
        Func<DateTime>? clock = null)
    {
        _reader = reader;
        _logger = logger;
        _clock = clock ?? (() => DateTime.UtcNow);
    }

    public DiagnosticsReport Sample()
    {
        DateTime now = _clock();
        try
        {
            ProcessMetricsSnapshot current = _reader.Read();
            TimeSpan elapsed = _previousAt is null ? TimeSpan.Zero : now - _previousAt.Value;
            DiagnosticsReport report = DiagnosticsCalculator.Calculate(
                current, _previous, elapsed, Environment.ProcessorCount, now);

            _previous = current;
            _previousAt = now;
            return report;
        }
        catch (Exception ex)
        {
            _logger.Error("FPM's own diagnostics could not be sampled.", ex);
            return DiagnosticsReport.Unavailable(ex.Message);
        }
    }
}

/// <summary>Reads the current process with .NET counters — no WMI, no elevation.</summary>
public sealed class WindowsProcessMetricsReader : IProcessMetricsReader
{
    public ProcessMetricsSnapshot Read()
    {
        using Process process = Process.GetCurrentProcess();
        process.Refresh();

        return new ProcessMetricsSnapshot(
            WorkingSetBytes: process.WorkingSet64,
            PrivateBytes: process.PrivateMemorySize64,
            ThreadCount: process.Threads.Count,
            HandleCount: process.HandleCount,
            TotalProcessorTime: process.TotalProcessorTime,
            StartedUtc: process.StartTime.ToUniversalTime(),
            ManagedHeapBytes: GC.GetTotalMemory(false),
            Gen0Collections: GC.CollectionCount(0),
            Gen1Collections: GC.CollectionCount(1),
            Gen2Collections: GC.CollectionCount(2));
    }
}
