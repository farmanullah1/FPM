// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Specialized;
using System.Windows;
using System.Windows.Media;
using PCManager.Core.Controls;

namespace PCManager.Controls;

/// <summary>One proportional segment in a <see cref="SegmentedBar"/>.</summary>
public sealed record SegmentedBarSegment(string Label, double Value, Brush? Brush = null);

/// <summary>Horizontal rounded proportional bar for drive usage and category splits (X6).</summary>
public sealed class SegmentedBar : FrameworkElement
{
    private static readonly string[] DefaultChartTokens =
    [
        "Chart.1", "Chart.2", "Chart.3", "Chart.4", "Chart.5", "Chart.6"
    ];

    public static readonly DependencyProperty SegmentsProperty = DependencyProperty.Register(
        nameof(Segments),
        typeof(IEnumerable<SegmentedBarSegment>),
        typeof(SegmentedBar),
        new FrameworkPropertyMetadata(null, FrameworkPropertyMetadataOptions.AffectsRender, OnSegmentsChanged));

    public SegmentedBar()
    {
        Height = 10;
        MinWidth = 48;
        SnapsToDevicePixels = true;
    }

    public IEnumerable<SegmentedBarSegment>? Segments
    {
        get => (IEnumerable<SegmentedBarSegment>?)GetValue(SegmentsProperty);
        set => SetValue(SegmentsProperty, value);
    }

    private static void OnSegmentsChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        var self = (SegmentedBar)d;
        if (e.OldValue is INotifyCollectionChanged oldNotify)
        {
            oldNotify.CollectionChanged -= self.OnCollectionChanged;
        }

        if (e.NewValue is INotifyCollectionChanged newNotify)
        {
            newNotify.CollectionChanged += self.OnCollectionChanged;
        }
    }

    private void OnCollectionChanged(object? sender, NotifyCollectionChangedEventArgs e) => InvalidateVisual();

    protected override void OnRender(DrawingContext dc)
    {
        base.OnRender(dc);

        if (ActualWidth <= 0 || ActualHeight <= 0)
        {
            return;
        }

        double radius = ActualHeight * 0.5;
        Brush track = (TryFindResource("App.Track") as Brush) ?? Brushes.Gray;
        var clip = new RectangleGeometry(new Rect(0, 0, ActualWidth, ActualHeight), radius, radius);
        clip.Freeze();

        dc.PushClip(clip);
        dc.DrawRectangle(track, null, new Rect(0, 0, ActualWidth, ActualHeight));

        if (Segments is not null)
        {
            SegmentedBarSegment[] items = Segments.ToArray();
            double[] values = items.Select(s => s.Value).ToArray();
            IReadOnlyList<double> widths = DataVizMath.ComputeSegmentWidths(values, ActualWidth);

            double x = 0;
            for (int i = 0; i < widths.Count; i++)
            {
                double w = widths[i];
                if (w <= 0)
                {
                    continue;
                }

                Brush fill = items[i].Brush
                    ?? (TryFindResource(DefaultChartTokens[i % DefaultChartTokens.Length]) as Brush)
                    ?? Brushes.Goldenrod;

                dc.DrawRectangle(fill, null, new Rect(x, 0, w, ActualHeight));
                x += w;
            }
        }

        dc.Pop();
    }
}
