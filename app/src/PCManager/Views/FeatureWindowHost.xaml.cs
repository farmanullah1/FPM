// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using PCManager.Core.Windows;

namespace PCManager.Views;

/// <summary>Frame shared by every feature window: header grammar from the surface, body from the caller.</summary>
public partial class FeatureWindowHost : UserControl
{
    public FeatureWindowHost()
    {
        InitializeComponent();
    }

    public static readonly DependencyProperty SurfaceProperty = DependencyProperty.Register(
        nameof(Surface),
        typeof(FeatureSurface),
        typeof(FeatureWindowHost),
        new PropertyMetadata(null, OnSurfaceChanged));

    public static readonly DependencyProperty BodyProperty = DependencyProperty.Register(
        nameof(Body),
        typeof(object),
        typeof(FeatureWindowHost),
        new PropertyMetadata(null, OnBodyChanged));

    /// <summary>The surface whose header this frame shows.</summary>
    public FeatureSurface? Surface
    {
        get => (FeatureSurface?)GetValue(SurfaceProperty);
        set => SetValue(SurfaceProperty, value);
    }

    /// <summary>The page view hosted in the window (shares the page's view model).</summary>
    public object? Body
    {
        get => GetValue(BodyProperty);
        set => SetValue(BodyProperty, value);
    }

    private static void OnSurfaceChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is not FeatureWindowHost host || e.NewValue is not FeatureSurface surface)
        {
            return;
        }

        host.HeaderIcon.Key = surface.IconKey;
        host.HeaderTitle.Text = surface.Title;
        host.HeaderSubtitle.Text = surface.Subtitle;
    }

    private static void OnBodyChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is not FeatureWindowHost host)
        {
            return;
        }

        host.BodyHost.Content = e.NewValue;

        if (e.NewValue is IWindowBody body)
        {
            body.HideHeader = true;
        }
    }
}
