// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;

namespace PCManager.Core.Models;

/// <summary>One raw reading of FPM's own process; gathered by the platform reader.</summary>
public sealed record ProcessMetricsSnapshot(
    long WorkingSetBytes,
    long PrivateBytes,
    int ThreadCount,
    int HandleCount,
    TimeSpan TotalProcessorTime,
    DateTime StartedUtc,
    long ManagedHeapBytes,
    int Gen0Collections,
    int Gen1Collections,
    int Gen2Collections);

/// <summary>
/// v7 §17 Diagnostics: FPM's own CPU, memory, threads, handles and managed heap. CPU is reported
/// only once two readings exist, and every value says "Unavailable" with a reason instead of a zero.
/// </summary>
public sealed record DiagnosticsReport(
    bool IsAvailable,
    string? UnavailableReason,
    double? CpuPercent,
    string CpuText,
    string WorkingSetText,
    string PrivateText,
    string ThreadsText,
    string HandlesText,
    string HeapText,
    string UptimeText,
    string CollectionsText,
    DateTime? SampledUtc)
{
    public string SampledText => SampledUtc is null
        ? "Not sampled yet."
        : $"Sampled {SampledUtc.Value.ToLocalTime():HH:mm:ss}.";

    public static DiagnosticsReport Unavailable(string reason) =>
        new(false, reason, null, "Unavailable", "Unavailable", "Unavailable", "Unavailable",
            "Unavailable", "Unavailable", "Unavailable", "Unavailable", null);
}

public static class DiagnosticsCalculator
{
    /// <summary>A CPU reading needs this much wall time between samples to mean anything.</summary>
    public static readonly TimeSpan MinimumCpuWindow = TimeSpan.FromMilliseconds(20);

    public static DiagnosticsReport Calculate(
        ProcessMetricsSnapshot current,
        ProcessMetricsSnapshot? previous,
        TimeSpan elapsed,
        int processorCount,
        DateTime nowUtc)
    {
        double? cpuPercent = null;
        string cpuText;

        if (previous is null)
        {
            cpuText = "Waiting for a second sample";
        }
        else if (elapsed < MinimumCpuWindow)
        {
            cpuText = "Waiting for a longer window";
        }
        else
        {
            TimeSpan cpuDelta = current.TotalProcessorTime - previous.TotalProcessorTime;
            double wall = elapsed.TotalMilliseconds * Math.Max(1, processorCount);
            cpuPercent = Math.Clamp(
                cpuDelta.TotalMilliseconds / Math.Max(1, wall) * 100, 0, 100);
            cpuText = $"{cpuPercent:0.0}%";
        }

        TimeSpan uptime = nowUtc - current.StartedUtc;
        if (uptime < TimeSpan.Zero)
        {
            uptime = TimeSpan.Zero;
        }

        return new DiagnosticsReport(
            IsAvailable: true,
            UnavailableReason: null,
            CpuPercent: cpuPercent,
            CpuText: cpuText,
            WorkingSetText: ByteFormatter.Format(current.WorkingSetBytes),
            PrivateText: ByteFormatter.Format(current.PrivateBytes),
            ThreadsText: current.ThreadCount.ToString("N0"),
            HandlesText: current.HandleCount.ToString("N0"),
            HeapText: ByteFormatter.Format(current.ManagedHeapBytes),
            UptimeText: FormatUptime(uptime),
            CollectionsText:
                $"Gen0 {current.Gen0Collections:N0} · Gen1 {current.Gen1Collections:N0} · " +
                $"Gen2 {current.Gen2Collections:N0}",
            SampledUtc: nowUtc);
    }

    public static string FormatUptime(TimeSpan uptime)
    {
        if (uptime.TotalDays >= 1)
        {
            return $"{(int)uptime.TotalDays} d {uptime.Hours} h {uptime.Minutes} min";
        }

        if (uptime.TotalHours >= 1)
        {
            return $"{(int)uptime.TotalHours} h {uptime.Minutes} min";
        }

        return $"{(int)uptime.TotalMinutes} min {uptime.Seconds} s";
    }
}
