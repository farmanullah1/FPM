// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Controls;

/// <summary>Unified presentation state for <c>StateView</c> (X7).</summary>
public enum AppStateKind
{
    Content,
    Loading,
    Empty,
    Error,
    Unavailable
}

/// <summary>2D point in DIPs for pure Core geometry helpers.</summary>
public readonly record struct DataPoint2D(double X, double Y);

/// <summary>Arc endpoints and sweep flag for <c>RadialGauge</c>.</summary>
public readonly record struct GaugeArcGeometry(
    double StartX,
    double StartY,
    double EndX,
    double EndY,
    bool IsLargeArc,
    double ClampedRatio);

/// <summary>Pure, WPF-free geometry math for Sparkline, RadialGauge, and SegmentedBar (X6).</summary>
public static class DataVizMath
{
    public static IReadOnlyList<DataPoint2D> NormalizeSparkline(
        IReadOnlyList<double> values,
        double width,
        double height,
        double padding = 2.0)
    {
        if (values.Count == 0 || width <= 0 || height <= 0)
        {
            return Array.Empty<DataPoint2D>();
        }

        double usableW = Math.Max(1.0, width - (padding * 2));
        double usableH = Math.Max(1.0, height - (padding * 2));

        double[] clean = new double[values.Count];
        double min = double.PositiveInfinity;
        double max = double.NegativeInfinity;

        for (int i = 0; i < values.Count; i++)
        {
            double v = double.IsFinite(values[i]) ? values[i] : 0.0;
            clean[i] = v;
            if (v < min) min = v;
            if (v > max) max = v;
        }

        double span = max - min;
        var points = new DataPoint2D[clean.Length];

        if (clean.Length == 1)
        {
            double y = padding + (usableH * 0.5);
            points[0] = new DataPoint2D(padding + (usableW * 0.5), y);
            return points;
        }

        for (int i = 0; i < clean.Length; i++)
        {
            double x = padding + (usableW * i / (clean.Length - 1));
            double ratio = span <= 1e-9 ? 0.5 : (clean[i] - min) / span;
            double y = padding + usableH - (ratio * usableH);
            points[i] = new DataPoint2D(x, y);
        }

        return points;
    }

    public static GaugeArcGeometry ComputeGaugeArc(
        double value,
        double minimum,
        double maximum,
        double radius,
        double centerX,
        double centerY,
        double startAngleDeg = 135.0,
        double sweepAngleDeg = 270.0)
    {
        double range = maximum - minimum;
        double ratio = range <= 1e-9 ? 0.0 : Math.Clamp((value - minimum) / range, 0.0, 1.0);
        if (!double.IsFinite(ratio))
        {
            ratio = 0.0;
        }

        double clampedSweep = Math.Clamp(sweepAngleDeg, 1.0, 359.9);
        double actualSweep = clampedSweep * ratio;

        double startRad = startAngleDeg * Math.PI / 180.0;
        double endRad = (startAngleDeg + actualSweep) * Math.PI / 180.0;

        double sx = centerX + (radius * Math.Cos(startRad));
        double sy = centerY + (radius * Math.Sin(startRad));
        double ex = centerX + (radius * Math.Cos(endRad));
        double ey = centerY + (radius * Math.Sin(endRad));

        return new GaugeArcGeometry(sx, sy, ex, ey, actualSweep > 180.0, ratio);
    }

    public static IReadOnlyList<double> ComputeSegmentWidths(IReadOnlyList<double> values, double totalWidth)
    {
        if (values.Count == 0 || totalWidth <= 0)
        {
            return Array.Empty<double>();
        }

        double[] sanitized = new double[values.Count];
        double sum = 0.0;
        for (int i = 0; i < values.Count; i++)
        {
            double v = double.IsFinite(values[i]) && values[i] > 0 ? values[i] : 0.0;
            sanitized[i] = v;
            sum += v;
        }

        double[] widths = new double[values.Count];
        if (sum <= 1e-9)
        {
            return widths;
        }

        for (int i = 0; i < sanitized.Length; i++)
        {
            widths[i] = totalWidth * (sanitized[i] / sum);
        }

        return widths;
    }
}
