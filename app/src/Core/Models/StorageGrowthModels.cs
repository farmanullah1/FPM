// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;

namespace PCManager.Core.Models;

public enum SnapshotRetention
{
    Days7 = 7,
    Days30 = 30,
    Days90 = 90,
    Unlimited = 0,
}

public enum GrowthAvailability
{
    NoSnapshot = 0,
    NotEnoughData = 1,
    Stable = 2,
    Forecast = 3,
    BelowThreshold = 4,
}

public enum ForecastConfidence
{
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
}

public sealed record VolumeSnapshot(string Name, long TotalBytes, long FreeBytes)
{
    public long UsedBytes => Math.Max(0, TotalBytes - FreeBytes);

    public double FreePercent => TotalBytes <= 0 ? 0 : (double)FreeBytes / TotalBytes * 100;
}

public sealed record StorageSnapshot(DateTime CapturedUtc, IReadOnlyList<VolumeSnapshot> Volumes);

public sealed record VolumePoint(DateTime CapturedUtc, long FreeBytes);

/// <summary>Per-volume lines the user sets: a low-space minimum and a used-space budget (0 = off).</summary>
public sealed record VolumeLimits(double MinimumFreeGb = 10, double BudgetUsedGb = 0)
{
    public long MinimumFreeBytes => (long)Math.Max(0, MinimumFreeGb) * 1_073_741_824;

    public long BudgetUsedBytes => (long)Math.Max(0, BudgetUsedGb) * 1_073_741_824;
}

public sealed class GrowthWatchSettings
{
    public SnapshotRetention Retention { get; set; } = SnapshotRetention.Days30;

    public bool Paused { get; set; }

    public Dictionary<string, VolumeLimits> Limits { get; set; } = new();
}

public sealed class GrowthWatchState
{
    public GrowthWatchSettings Settings { get; set; } = new();

    public List<StorageSnapshot> Snapshots { get; set; } = new();
}

public sealed record VolumeGrowthRow(
    string Name,
    long TotalBytes,
    long FreeBytes,
    int SampleCount,
    double SpanDays,
    double DailyChangeBytes,
    GrowthAvailability Availability,
    ForecastConfidence Confidence,
    DateTime? LowSpaceDate,
    string Message,
    VolumeLimits Limits,
    IReadOnlyList<string> Alerts)
{
    public long UsedBytes => Math.Max(0, TotalBytes - FreeBytes);

    public string FreeText => ByteFormatter.Format(FreeBytes);

    public string UsedText => ByteFormatter.Format(UsedBytes);

    public string ChangeText => Availability is GrowthAvailability.Stable or GrowthAvailability.Forecast
        ? $"{(DailyChangeBytes >= 0 ? "+" : "-")}{ByteFormatter.Format((long)Math.Abs(DailyChangeBytes))}/day"
        : "Waiting for more snapshots";

    public string ConfidenceText => Confidence switch
    {
        ForecastConfidence.High => "High confidence",
        ForecastConfidence.Medium => "Medium confidence",
        ForecastConfidence.Low => "Low confidence",
        _ => "No forecast",
    };

    public bool HasAlerts => Alerts.Count > 0;
}

public sealed record StorageGrowthReport(
    bool IsAvailable,
    string Message,
    IReadOnlyList<VolumeGrowthRow> Volumes,
    int SnapshotCount,
    string? UnavailableReason = null)
{
    public IReadOnlyList<string> Alerts => Volumes.SelectMany(volume => volume.Alerts).ToArray();

    public bool HasAlerts => Alerts.Count > 0;
}

/// <summary>
/// v7 §14 Growth Watch: unusual-growth detection and a low-space forecast from FPM's own local
/// snapshots. It forecasts only when the samples can support it, and every alert is text-only.
/// </summary>
public static class GrowthForecastCalculator
{
    public const int MinimumSamples = 3;
    public const double MinimumSpanDays = 1;
    public const long UnusualGrowthFloorBytes = 536_870_912; // 512 MB in a day
    public const long BaselineFloorBytes = 67_108_864;       // 64 MB/day noise floor
    private const long StableToleranceBytes = 1_048_576;     // 1 MB/day counts as steady

    public static VolumeGrowthRow Analyze(
        VolumeSnapshot current,
        IReadOnlyList<VolumePoint> points,
        VolumeLimits limits,
        DateTime nowUtc)
    {
        var alerts = new List<string>();
        long used = current.UsedBytes;

        if (limits.BudgetUsedBytes > 0 && used > limits.BudgetUsedBytes)
        {
            alerts.Add(
                $"{current.Name}: used space {ByteFormatter.Format(used)} is above the " +
                $"{limits.BudgetUsedGb:0.#} GB budget.");
        }

        if (points.Count < 2)
        {
            return Row(GrowthAvailability.NoSnapshot, ForecastConfidence.None, null,
                "No snapshot has been stored for this volume yet. FPM records one when the page opens, " +
                "at most every six hours.", alerts, 0, 0);
        }

        double span = (points[^1].CapturedUtc - points[0].CapturedUtc).TotalDays;

        if (points.Count < MinimumSamples || span < MinimumSpanDays)
        {
            return Row(GrowthAvailability.NotEnoughData, ForecastConfidence.None, null,
                $"{points.Count} snapshot(s) so far; a forecast needs {MinimumSamples} over at least " +
                "one day.", alerts, span, 0);
        }

        double slope = Slope(points);
        double r2 = RSquared(points, slope);
        ForecastConfidence confidence = ConfidenceFor(points.Count, span, r2);

        AddUnusualGrowthAlert(alerts, current.Name, points);

        if (limits.MinimumFreeBytes > 0 && current.FreeBytes <= limits.MinimumFreeBytes)
        {
            alerts.Add(
                $"{current.Name}: free space {ByteFormatter.Format(current.FreeBytes)} is already at or " +
                $"below the {limits.MinimumFreeGb:0.#} GB minimum.");
            return Row(GrowthAvailability.BelowThreshold, confidence, nowUtc,
                "Free space is below the configured minimum now.", alerts, span, slope);
        }

        if (slope > -StableToleranceBytes)
        {
            return Row(GrowthAvailability.Stable, confidence, null,
                $"Free space is holding steady ({ChangeText(slope)}).", alerts, span, slope);
        }

        if (limits.MinimumFreeBytes <= 0)
        {
            return Row(GrowthAvailability.Stable, confidence, null,
                $"Free space is changing at {ChangeText(slope)}, but no minimum is set, so FPM does " +
                "not forecast a low-space date.", alerts, span, slope);
        }

        double daysUntilMinimum = (current.FreeBytes - limits.MinimumFreeBytes) / -slope;
        DateTime date = nowUtc.AddDays(daysUntilMinimum);
        return Row(GrowthAvailability.Forecast, confidence, date,
            $"At {ChangeText(slope)} the {limits.MinimumFreeGb:0.#} GB minimum arrives around " +
            $"{date.ToLocalTime():yyyy-MM-dd} ({daysUntilMinimum:0.#} days).", alerts, span, slope);

        VolumeGrowthRow Row(
            GrowthAvailability availability,
            ForecastConfidence rowConfidence,
            DateTime? lowSpaceDate,
            string message,
            List<string> rowAlerts,
            double rowSpan,
            double rowSlope) =>
            new(current.Name, current.TotalBytes, current.FreeBytes, points.Count, rowSpan, rowSlope,
                availability, rowConfidence, lowSpaceDate, message, limits, rowAlerts.ToArray());
    }

    public static ForecastConfidence ConfidenceFor(int samples, double spanDays, double r2)
    {
        if (samples >= 7 && spanDays >= 3 && r2 >= 0.8)
        {
            return ForecastConfidence.High;
        }

        if (samples >= 4 && spanDays >= 2 && r2 >= 0.5)
        {
            return ForecastConfidence.Medium;
        }

        return ForecastConfidence.Low;
    }

    private static string ChangeText(double slope) =>
        $"{(slope >= 0 ? "+" : "-")}{ByteFormatter.Format((long)Math.Abs(slope))}/day";

    /// <summary>Least-squares slope in bytes per day; x is days since the first sample.</summary>
    private static double Slope(IReadOnlyList<VolumePoint> points)
    {
        double meanX = 0;
        double meanY = 0;
        foreach (VolumePoint point in points)
        {
            meanX += (point.CapturedUtc - points[0].CapturedUtc).TotalDays;
            meanY += point.FreeBytes;
        }

        meanX /= points.Count;
        meanY /= points.Count;

        double covariance = 0;
        double variance = 0;
        foreach (VolumePoint point in points)
        {
            double x = (point.CapturedUtc - points[0].CapturedUtc).TotalDays - meanX;
            double y = point.FreeBytes - meanY;
            covariance += x * y;
            variance += x * x;
        }

        return variance <= 0 ? 0 : covariance / variance;
    }

    private static double RSquared(IReadOnlyList<VolumePoint> points, double slope)
    {
        double mean = points.Average(point => (double)point.FreeBytes);
        double total = 0;
        double residual = 0;
        double intercept = mean - slope * points.Average(
            point => (point.CapturedUtc - points[0].CapturedUtc).TotalDays);

        foreach (VolumePoint point in points)
        {
            double days = (point.CapturedUtc - points[0].CapturedUtc).TotalDays;
            double predicted = intercept + slope * days;
            total += Math.Pow(point.FreeBytes - mean, 2);
            residual += Math.Pow(point.FreeBytes - predicted, 2);
        }

        return total <= 0 ? 0 : Math.Clamp(1 - residual / total, 0, 1);
    }

    private static void AddUnusualGrowthAlert(
        List<string> alerts,
        string volume,
        IReadOnlyList<VolumePoint> points)
    {
        if (points.Count < 3)
        {
            return;
        }

        var dailyDrops = new List<double>();
        for (int index = 1; index < points.Count - 1; index++)
        {
            double days = (points[index].CapturedUtc - points[index - 1].CapturedUtc).TotalDays;
            if (days > 0)
            {
                dailyDrops.Add((points[index - 1].FreeBytes - points[index].FreeBytes) / days);
            }
        }

        double lastDays = (points[^1].CapturedUtc - points[^2].CapturedUtc).TotalDays;
        if (lastDays <= 0 || dailyDrops.Count == 0)
        {
            return;
        }

        double lastDrop = (points[^2].FreeBytes - points[^1].FreeBytes) / lastDays;
        double baseline = Math.Max(BaselineFloorBytes, Median(dailyDrops));

        if (lastDrop >= UnusualGrowthFloorBytes && lastDrop >= baseline * 2)
        {
            alerts.Add(
                $"{volume}: free space fell {ByteFormatter.Format((long)lastDrop)} in the last day, " +
                $"well above the {ByteFormatter.Format((long)baseline)}/day baseline. Review recent " +
                "downloads or app caches; FPM makes no change.");
        }
    }

    private static double Median(List<double> values)
    {
        double[] ordered = values.OrderBy(value => value).ToArray();
        int middle = ordered.Length / 2;
        return ordered.Length % 2 == 1
            ? ordered[middle]
            : (ordered[middle - 1] + ordered[middle]) / 2;
    }
}
