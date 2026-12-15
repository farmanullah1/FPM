// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>
/// One boot duration recorded by Windows diagnostics (event ID 100). The value is the time Windows
/// measured from the boot start to the desktop being usable — never an estimate.
/// </summary>
public sealed record BootPerformanceSample(DateTime BootTimestamp, int BootMilliseconds)
{
    public double Seconds => BootMilliseconds / 1000.0;

    public string SecondsText => $"{Seconds:0.0} s";

    public string TimestampText => BootTimestamp.ToString("yyyy-MM-dd HH:mm");
}

/// <summary>Why a boot-time report does or does not contain samples.</summary>
public enum BootTimeAvailability
{
    Measured = 0,
    NoEvents = 1,
    Unavailable = 2,
}

/// <summary>
/// Newest-first boot measurements plus the text the UI shows. Empty and unavailable states carry an
/// explanation instead of a number, so the page never invents a boot time.
/// </summary>
public sealed record BootTimeReport(
    BootTimeAvailability Availability,
    IReadOnlyList<BootPerformanceSample> Samples,
    string Message)
{
    public static BootTimeReport Empty { get; } = new(
        BootTimeAvailability.NoEvents,
        Array.Empty<BootPerformanceSample>(),
        "Boot time has not been read yet.");

    public bool HasSamples => Samples.Count > 0;

    public BootPerformanceSample? Last => Samples.Count > 0 ? Samples[0] : null;

    public double? LastSeconds => Last?.Seconds;

    public double? AverageSeconds => Samples.Count == 0
        ? null
        : Samples.Average(sample => sample.Seconds);

    public string LastBootText => Last is null
        ? "No boot measurement available."
        : $"Last boot {Last.SecondsText} · {Last.TimestampText}";

    public string AverageText => AverageSeconds is not { } average
        ? "No average yet."
        : $"Average {average:0.0} s over the last {Samples.Count} boot(s).";

    public string TrendText
    {
        get
        {
            if (Samples.Count < 2)
            {
                return "First measured boot; no comparison yet.";
            }

            double earlierAverage = Samples.Skip(1).Average(sample => sample.Seconds);
            double delta = Samples[0].Seconds - earlierAverage;
            double magnitude = Math.Round(Math.Abs(delta), 1);

            if (magnitude < 0.1)
            {
                return "The last boot matched the earlier boots.";
            }

            return delta > 0
                ? $"{magnitude:0.0} s slower than the earlier boot average."
                : $"{magnitude:0.0} s faster than the earlier boot average.";
        }
    }
}

/// <summary>Pure analysis of measured boot samples; no event log and no clock.</summary>
public static class BootTimeAnalyzer
{
    public static BootTimeReport Build(
        IReadOnlyList<BootPerformanceSample>? samples,
        int maximum,
        string? error)
    {
        if (!string.IsNullOrWhiteSpace(error))
        {
            return new BootTimeReport(
                BootTimeAvailability.Unavailable,
                Array.Empty<BootPerformanceSample>(),
                error);
        }

        BootPerformanceSample[] ordered = (samples ?? Array.Empty<BootPerformanceSample>())
            .Where(sample => sample.BootMilliseconds > 0)
            .OrderByDescending(sample => sample.BootTimestamp)
            .Take(Math.Max(1, maximum))
            .ToArray();

        return ordered.Length == 0
            ? new BootTimeReport(
                BootTimeAvailability.NoEvents,
                ordered,
                "Windows has not recorded a boot diagnostics event (ID 100) on this PC yet.")
            : new BootTimeReport(
                BootTimeAvailability.Measured,
                ordered,
                $"{ordered.Length} boot measurement(s) from Windows diagnostics events.");
    }
}
