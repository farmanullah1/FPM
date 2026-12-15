// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

public sealed class ToolbarRingGeometryTests
{
    [Fact]
    public void Full_ring_starts_at_the_top_and_clamps_overload()
    {
        RingPoint top = ToolbarRingGeometry.PointAt(0);
        RingPoint overload = ToolbarRingGeometry.PointAt(140);

        Assert.Equal(22, top.X, 3);
        Assert.Equal(4, top.Y, 3);
        Assert.Equal(ToolbarRingGeometry.PointAt(100), overload);
    }

    [Fact]
    public void Quarter_ring_sweeps_clockwise_to_the_right()
    {
        RingPoint right = ToolbarRingGeometry.PointAt(25);

        Assert.Equal(40, right.X, 3);
        Assert.Equal(22, right.Y, 3);
    }

    [Fact]
    public void Half_ring_reaches_the_bottom_and_switches_to_large_arc_after_half()
    {
        RingPoint bottom = ToolbarRingGeometry.PointAt(50);

        Assert.Equal(22, bottom.X, 3);
        Assert.Equal(40, bottom.Y, 3);
        Assert.False(ToolbarRingGeometry.IsLargeArc(50));
        Assert.True(ToolbarRingGeometry.IsLargeArc(51));
    }

    [Fact]
    public void Negative_load_is_treated_as_empty()
    {
        Assert.Equal(ToolbarRingGeometry.PointAt(0), ToolbarRingGeometry.PointAt(-10));
    }
}