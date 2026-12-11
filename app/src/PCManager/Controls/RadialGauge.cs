// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Windows;
using System.Windows.Media;
using PCManager.Core.Controls;

namespace PCManager.Controls;

/// <summary>Compact 270° radial arc gauge with center value label (X6).</summary>
public sealed class RadialGauge : FrameworkElement
{
    public static readonly DependencyProperty ValueProperty = DependencyProperty.Register(
        nameof(Value),
        typeof(double),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(0.0, FrameworkPropertyMetadataOptions.AffectsRender));

    public static readonly DependencyProperty MinimumProperty = DependencyProperty.Register(
        nameof(Minimum),
        typeof(double),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(0.0, FrameworkPropertyMetadataOptions.AffectsRender));

    public static readonly DependencyProperty MaximumProperty = DependencyProperty.Register(
        nameof(Maximum),
        typeof(double),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(100.0, FrameworkPropertyMetadataOptions.AffectsRender));

    public static readonly DependencyProperty ValueTextProperty = DependencyProperty.Register(
        nameof(ValueText),
        typeof(string),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(string.Empty, FrameworkPropertyMetadataOptions.AffectsRender));

    public static readonly DependencyProperty FillBrushProperty = DependencyProperty.Register(
        nameof(FillBrush),
        typeof(Brush),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(null, FrameworkPropertyMetadataOptions.AffectsRender));

    public static readonly DependencyProperty TrackThicknessProperty = DependencyProperty.Register(
        nameof(TrackThickness),
        typeof(double),
        typeof(RadialGauge),
        new FrameworkPropertyMetadata(6.0, FrameworkPropertyMetadataOptions.AffectsRender));

    public RadialGauge()
    {
        Width = 72;
        Height = 72;
    }

    public double Value
    {
        get => (double)GetValue(ValueProperty);
        set => SetValue(ValueProperty, value);
    }

    public double Minimum
    {
        get => (double)GetValue(MinimumProperty);
        set => SetValue(MinimumProperty, value);
    }

    public double Maximum
    {
        get => (double)GetValue(MaximumProperty);
        set => SetValue(MaximumProperty, value);
    }

    public string ValueText
    {
        get => (string)GetValue(ValueTextProperty);
        set => SetValue(ValueTextProperty, value);
    }

    public Brush? FillBrush
    {
        get => (Brush?)GetValue(FillBrushProperty);
        set => SetValue(FillBrushProperty, value);
    }

    public double TrackThickness
    {
        get => (double)GetValue(TrackThicknessProperty);
        set => SetValue(TrackThicknessProperty, value);
    }

    protected override void OnRender(DrawingContext dc)
    {
        base.OnRender(dc);

        double size = Math.Min(ActualWidth, ActualHeight);
        if (size <= 16)
        {
            return;
        }

        double thickness = Math.Clamp(TrackThickness, 2.0, size * 0.25);
        double radius = (size - thickness) * 0.5;
        double cx = ActualWidth * 0.5;
        double cy = ActualHeight * 0.5;

        Brush trackBrush = (TryFindResource("App.Track") as Brush) ?? Brushes.Gray;
        Brush fillBrush = FillBrush ?? (TryFindResource("App.AccentBar") as Brush) ?? Brushes.Goldenrod;

        GaugeArcGeometry trackArc = DataVizMath.ComputeGaugeArc(1.0, 0.0, 1.0, radius, cx, cy);
        DrawArc(dc, trackBrush, thickness, radius, trackArc);

        GaugeArcGeometry valueArc = DataVizMath.ComputeGaugeArc(Value, Minimum, Maximum, radius, cx, cy);
        if (valueArc.ClampedRatio > 0.005)
        {
            DrawArc(dc, fillBrush, thickness, radius, valueArc);
        }

        string text = string.IsNullOrEmpty(ValueText)
            ? $"{Math.Round(valueArc.ClampedRatio * 100)}%"
            : ValueText;
        Brush textBrush = (TryFindResource("App.Text") as Brush) ?? Brushes.Black;
        double dpi = VisualTreeHelper.GetDpi(this).PixelsPerDip;
        var formatted = new FormattedText(
            text,
            CultureInfo.CurrentUICulture,
            FlowDirection.LeftToRight,
            new Typeface(new FontFamily("Segoe UI Variable Text, Segoe UI"), FontStyles.Normal, FontWeights.SemiBold, FontStretches.Normal),
            Math.Max(11.0, size * 0.2),
            textBrush,
            dpi);

        dc.DrawText(formatted, new Point(cx - (formatted.Width * 0.5), cy - (formatted.Height * 0.5)));
    }

    private static void DrawArc(DrawingContext dc, Brush brush, double thickness, double radius, GaugeArcGeometry arc)
    {
        var pen = new Pen(brush, thickness) { StartLineCap = PenLineCap.Round, EndLineCap = PenLineCap.Round };
        pen.Freeze();

        var geo = new StreamGeometry();
        using (StreamGeometryContext ctx = geo.Open())
        {
            ctx.BeginFigure(new Point(arc.StartX, arc.StartY), isFilled: false, isClosed: false);
            ctx.ArcTo(
                new Point(arc.EndX, arc.EndY),
                new Size(radius, radius),
                0,
                arc.IsLargeArc,
                SweepDirection.Clockwise,
                isStroked: true,
                isSmoothJoin: false);
        }

        geo.Freeze();
        dc.DrawGeometry(null, pen, geo);
    }
}
