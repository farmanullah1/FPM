// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using PCManager.Core.Models;

namespace PCManager.Controls;

/// <summary>The V8-13a memory ring; clicking it runs the existing Boost command.</summary>
public partial class ToolbarRing : UserControl
{
    public static readonly DependencyProperty ValueProperty = DependencyProperty.Register(
        nameof(Value), typeof(double), typeof(ToolbarRing),
        new PropertyMetadata(0d, OnValueChanged));

    public ToolbarRing()
    {
        InitializeComponent();
        Loaded += (_, _) => Draw();
    }

    /// <summary>Memory load 0–100, clamped by the control.</summary>
    public double Value
    {
        get => (double)GetValue(ValueProperty);
        set => SetValue(ValueProperty, value);
    }

    private static void OnValueChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is ToolbarRing ring)
        {
            ring.Draw();
        }
    }

    private void Draw()
    {
        double percent = Math.Clamp(Value, 0, 100);
        const double centre = ToolbarRingGeometry.Centre;
        const double radius = ToolbarRingGeometry.Radius;

        if (percent <= 0)
        {
            ValueArc.Data = Geometry.Empty;
            return;
        }

        if (percent >= 100)
        {
            ValueArc.Data = new EllipseGeometry(new Point(centre, centre), radius, radius);
            return;
        }

        RingPoint point = ToolbarRingGeometry.PointAt(percent);
        var end = new Point(point.X, point.Y);

        var figure = new PathFigure { StartPoint = new Point(centre, centre - radius), IsClosed = false };
        figure.Segments.Add(new ArcSegment(
            end,
            new Size(radius, radius),
            rotationAngle: 0,
            isLargeArc: ToolbarRingGeometry.IsLargeArc(percent),
            sweepDirection: SweepDirection.Clockwise,
            isStroked: true));

        var geometry = new PathGeometry();
        geometry.Figures.Add(figure);
        ValueArc.Data = geometry;
    }
}