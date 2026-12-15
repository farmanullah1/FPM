// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Controls;
using Xunit;

namespace PCManager.Tests;

public sealed class DataVizAndStateViewTests
{
    [Fact]
    public void NormalizeSparkline_HandlesEmptySingleFlatAndSeries()
    {
        Assert.Empty(DataVizMath.NormalizeSparkline([], 100, 40));

        IReadOnlyList<DataPoint2D> single = DataVizMath.NormalizeSparkline([42], 100, 40, 2);
        Assert.Single(single);
        Assert.Equal(50, single[0].X, 3);
        Assert.Equal(20, single[0].Y, 3);

        IReadOnlyList<DataPoint2D> flat = DataVizMath.NormalizeSparkline([5, 5, 5], 100, 40, 2);
        Assert.Equal(3, flat.Count);
        Assert.All(flat, p => Assert.Equal(20, p.Y, 3));

        IReadOnlyList<DataPoint2D> ramp = DataVizMath.NormalizeSparkline([0, 50, 100], 104, 44, 2);
        Assert.Equal(2, ramp[0].X, 3);
        Assert.Equal(42, ramp[0].Y, 3);
        Assert.Equal(52, ramp[1].X, 3);
        Assert.Equal(22, ramp[1].Y, 3);
        Assert.Equal(102, ramp[2].X, 3);
        Assert.Equal(2, ramp[2].Y, 3);
    }

    [Fact]
    public void ComputeGaugeArc_ClampsRangeAndSetsLargeArcPast180Degrees()
    {
        GaugeArcGeometry zero = DataVizMath.ComputeGaugeArc(-10, 0, 100, 30, 36, 36);
        Assert.Equal(0, zero.ClampedRatio, 4);
        Assert.False(zero.IsLargeArc);

        GaugeArcGeometry half = DataVizMath.ComputeGaugeArc(50, 0, 100, 30, 36, 36);
        Assert.Equal(0.5, half.ClampedRatio, 4);
        Assert.False(half.IsLargeArc); // 135 deg < 180

        GaugeArcGeometry full = DataVizMath.ComputeGaugeArc(150, 0, 100, 30, 36, 36);
        Assert.Equal(1.0, full.ClampedRatio, 4);
        Assert.True(full.IsLargeArc); // 270 deg > 180
    }

    [Fact]
    public void ComputeSegmentWidths_NormalizesPositiveValuesAndIgnoresNegatives()
    {
        Assert.Empty(DataVizMath.ComputeSegmentWidths([], 200));

        IReadOnlyList<double> zeroSum = DataVizMath.ComputeSegmentWidths([0, -5, double.NaN], 200);
        Assert.All(zeroSum, w => Assert.Equal(0, w, 4));

        IReadOnlyList<double> widths = DataVizMath.ComputeSegmentWidths([10, 30, -2, 60], 200);
        Assert.Equal(20, widths[0], 3);
        Assert.Equal(60, widths[1], 3);
        Assert.Equal(0, widths[2], 3);
        Assert.Equal(120, widths[3], 3);
    }
}
