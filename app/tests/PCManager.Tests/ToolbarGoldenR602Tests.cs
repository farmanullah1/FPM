// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vector for V10-R6-02: DockMath and ToolbarRingGeometry.</summary>
public sealed class ToolbarGoldenR602Tests
{
    [Fact]
    public void Toolbar_dock_and_ring_vectors_match_the_oracle()
    {
        const double workLeft = 0;
        const double workTop = 0;
        const double workWidth = 1920;
        const double workHeight = 1040;

        var resolveCases = new (string Name, WindowBounds Bounds)[]
        {
            ("left-snap", new WindowBounds { Left = 10, Top = 200, Width = 300, Height = 56 }),
            ("top-snap", new WindowBounds { Left = 500, Top = 20, Width = 300, Height = 56 }),
            ("right-snap", new WindowBounds { Left = 1610, Top = 200, Width = 300, Height = 56 }),
            ("bottom-snap", new WindowBounds { Left = 500, Top = 970, Width = 300, Height = 56 }),
            ("floating", new WindowBounds { Left = 500, Top = 400, Width = 300, Height = 56 }),
            ("invalid-zero", new WindowBounds { Left = 0, Top = 0, Width = 0, Height = 56 }),
        };

        var resolveRows = new JsonArray();
        foreach ((string name, WindowBounds bounds) in resolveCases)
        {
            resolveRows.Add(new JsonObject
            {
                ["name"] = name,
                ["left"] = bounds.Left,
                ["top"] = bounds.Top,
                ["width"] = bounds.Width,
                ["height"] = bounds.Height,
                ["edge"] = DockMath.Resolve(bounds, workLeft, workTop, workWidth, workHeight).ToString(),
            });
        }

        var edgeRows = new JsonArray();
        foreach (DockEdge edge in Enum.GetValues<DockEdge>())
        {
            WindowBounds strip = DockMath.Strip(edge, workLeft, workTop, workWidth, workHeight);
            WindowBounds expanded = DockMath.Expanded(edge, 320, 420, workLeft, workTop, workWidth, workHeight);
            edgeRows.Add(new JsonObject
            {
                ["edge"] = edge.ToString(),
                ["isVertical"] = DockMath.IsVertical(edge),
                ["strip"] = BoundsJson(strip),
                ["expanded"] = BoundsJson(expanded),
            });
        }

        var ringRows = new JsonArray();
        foreach (double pct in new[] { -10.0, 0.0, 25.0, 50.0, 50.1, 75.0, 100.0, 120.0 })
        {
            RingPoint pt = ToolbarRingGeometry.PointAt(pct);
            ringRows.Add(new JsonObject
            {
                ["percent"] = pct,
                ["x"] = pt.X,
                ["y"] = pt.Y,
                ["isLargeArc"] = ToolbarRingGeometry.IsLargeArc(pct),
            });
        }

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["snapThreshold"] = DockMath.SnapThreshold,
            ["stripThickness"] = DockMath.StripThickness,
            ["stripLength"] = DockMath.StripLength,
            ["ringSize"] = ToolbarRingGeometry.Size,
            ["ringRadius"] = ToolbarRingGeometry.Radius,
            ["workArea"] = new JsonObject
            {
                ["left"] = workLeft,
                ["top"] = workTop,
                ["width"] = workWidth,
                ["height"] = workHeight,
            },
            ["resolveCases"] = resolveRows,
            ["edges"] = edgeRows,
            ["ringCases"] = ringRows,
        };

        GoldenVectorExportIo.ExportOrCompare(
            "toolbar-dock.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "toolbar-dock",
                ["input"] = new JsonObject { ["area"] = "toolbar-dock" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/ToolbarGoldenR602Tests.cs",
            }),
            "fpm-toolbar");
    }

    private static JsonObject BoundsJson(WindowBounds b) => new()
    {
        ["left"] = b.Left,
        ["top"] = b.Top,
        ["width"] = b.Width,
        ["height"] = b.Height,
    };
}
