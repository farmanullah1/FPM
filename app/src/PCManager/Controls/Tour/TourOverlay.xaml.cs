// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using PCManager.ViewModels;

namespace PCManager.Controls.Tour;

/// <summary>
/// V8-19 coach-mark surface. The shell resolves an anchor and gives this control its screen-relative
/// rectangle; the overlay dims everything else, outlines the target and places the step card nearby.
/// </summary>
public partial class TourOverlay : UserControl
{
    private TourViewModel? _tour;
    private Rect? _target;

    public TourOverlay()
    {
        InitializeComponent();
        DataContextChanged += OnDataContextChanged;
        SizeChanged += (_, _) => Reposition();
    }

    public event EventHandler? NextRequested;

    public event EventHandler? BackRequested;

    public event EventHandler? SkipRequested;

    public void ShowStep(Rect? target)
    {
        _target = target;
        UpdateDots();

        // The overlay becomes visible in the same dispatcher turn as the step. Wait for the
        // layout pass so the scrim geometry and the card use the real control size, not 0×0.
        Dispatcher.BeginInvoke(
            new Action(() =>
            {
                UpdateLayout();
                DrawSpotlight(_target);
                PositionCard(_target);
                Keyboard.Focus(TourCard);
            }),
            DispatcherPriority.Loaded);
    }

    public void HideStep()
    {
        _target = null;
        SpotlightRing.Visibility = Visibility.Collapsed;
        ScrimPath.Data = null;
    }

    private void OnDataContextChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        if (_tour is not null)
        {
            _tour.PropertyChanged -= OnTourPropertyChanged;
        }

        _tour = e.NewValue as TourViewModel;

        if (_tour is not null)
        {
            _tour.PropertyChanged += OnTourPropertyChanged;
        }

        UpdateDots();
    }

    private void OnTourPropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        if (e.PropertyName == nameof(TourViewModel.CurrentIndex))
        {
            UpdateDots();
        }
    }

    private void Reposition()
    {
        if (_tour?.IsOpen == true && _target is not null)
        {
            DrawSpotlight(_target);
            PositionCard(_target);
        }
    }

    private void DrawSpotlight(Rect? target)
    {
        var full = new RectangleGeometry(new Rect(0, 0, ActualWidth, ActualHeight));
        ScrimPath.Fill = new SolidColorBrush(Color.FromArgb(168, 15, 15, 18));

        if (target is not { Width: > 0, Height: > 0 } rect)
        {
            ScrimPath.Data = full;
            SpotlightRing.Visibility = Visibility.Collapsed;
            return;
        }

        // The shell resolves bounds in the window's logical (mirrored) space. Canvas.Left is
        // physical, so mirror the rectangle before drawing it in an RTL window.
        Rect hole = ToOverlayCoordinates(rect);
        hole.Inflate(6, 6);
        var cutout = new RectangleGeometry(hole, 8, 8);
        ScrimPath.Data = new CombinedGeometry(GeometryCombineMode.Exclude, full, cutout);

        Canvas.SetLeft(SpotlightRing, hole.Left);
        Canvas.SetTop(SpotlightRing, hole.Top);
        SpotlightRing.Width = hole.Width;
        SpotlightRing.Height = hole.Height;
        SpotlightRing.Visibility = Visibility.Visible;
    }

    private void PositionCard(Rect? target)
    {
        double available = Math.Max(240, ActualWidth - 32);
        TourCard.Width = Math.Min(320, available);
        TourCard.UpdateLayout();

        double cardHeight = TourCard.ActualHeight > 0 ? TourCard.ActualHeight : TourCard.DesiredSize.Height;
        double cardWidth = TourCard.ActualWidth > 0 ? TourCard.ActualWidth : TourCard.Width;
        Rect? placedTarget = target is null ? null : ToOverlayCoordinates(target.Value);
        double left = placedTarget is null ? (ActualWidth - cardWidth) / 2 : placedTarget.Value.Left + (placedTarget.Value.Width - cardWidth) / 2;
        double top = placedTarget is null ? 72 : placedTarget.Value.Bottom + 14;

        left = Math.Clamp(left, 12, Math.Max(12, ActualWidth - cardWidth - 12));

        if (placedTarget is not null && top + cardHeight > ActualHeight - 12)
        {
            top = placedTarget.Value.Top - cardHeight - 14;
        }

        top = Math.Clamp(top, 12, Math.Max(12, ActualHeight - cardHeight - 12));
        Canvas.SetLeft(TourCard, left);
        Canvas.SetTop(TourCard, top);
    }

    private Rect ToOverlayCoordinates(Rect bounds) =>
        FlowDirection == FlowDirection.RightToLeft
            ? new Rect(ActualWidth - bounds.Right, bounds.Top, bounds.Width, bounds.Height)
            : bounds;

    private void UpdateDots()
    {
        DotsPanel.Children.Clear();

        if (_tour is null)
        {
            return;
        }

        for (int index = 0; index < _tour.Steps.Count; index++)
        {
            var dot = new Ellipse
            {
                Width = index == _tour.CurrentIndex ? 14 : 6,
                Height = 6,
                Margin = new Thickness(0, 0, 5, 0),
                Fill = (Brush)FindResource(index == _tour.CurrentIndex ? "App.Accent" : "App.Track"),
            };

            DotsPanel.Children.Add(dot);
        }
    }

    private void Root_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        switch (e.Key)
        {
            case Key.Escape:
                SkipRequested?.Invoke(this, EventArgs.Empty);
                e.Handled = true;
                break;

            case Key.Right:
            case Key.Down:
                if (FlowDirection == FlowDirection.RightToLeft)
                {
                    BackRequested?.Invoke(this, EventArgs.Empty);
                }
                else
                {
                    NextRequested?.Invoke(this, EventArgs.Empty);
                }

                e.Handled = true;
                break;

            case Key.Left:
            case Key.Up:
                if (FlowDirection == FlowDirection.RightToLeft)
                {
                    NextRequested?.Invoke(this, EventArgs.Empty);
                }
                else
                {
                    BackRequested?.Invoke(this, EventArgs.Empty);
                }

                e.Handled = true;
                break;

            case Key.Enter when e.OriginalSource is not Button:
                NextRequested?.Invoke(this, EventArgs.Empty);
                e.Handled = true;
                break;
        }
    }

    private void Next_Click(object sender, RoutedEventArgs e) =>
        NextRequested?.Invoke(this, EventArgs.Empty);

    private void Back_Click(object sender, RoutedEventArgs e) =>
        BackRequested?.Invoke(this, EventArgs.Empty);

    private void Skip_Click(object sender, RoutedEventArgs e) =>
        SkipRequested?.Invoke(this, EventArgs.Empty);
}
