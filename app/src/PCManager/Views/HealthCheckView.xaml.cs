// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using PCManager.ViewModels;

namespace PCManager.Views;

/// <summary>
/// §7.1 running state. A run starts when the window opens and stops if the window closes before
/// it ends, so no check keeps working behind a closed window.
/// </summary>
public partial class HealthCheckView : UserControl
{
    private HealthCheckViewModel? _viewModel;

    public HealthCheckView()
    {
        InitializeComponent();
        BuildRingConnectors();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    /// <summary>
    /// The seven spokes are fixed geometry. Building them here avoids parsing a path string, which
    /// would be read with the machine's culture at runtime.
    /// </summary>
    private void BuildRingConnectors()
    {
        var geometry = new StreamGeometry();

        using (StreamGeometryContext context = geometry.Open())
        {
            foreach ((double x1, double y1, double x2, double y2) in HealthCheckRing.Connectors)
            {
                context.BeginFigure(new Point(x1, y1), isFilled: false, isClosed: false);
                context.LineTo(new Point(x2, y2), isStroked: true, isSmoothJoin: false);
            }
        }

        geometry.Freeze();
        RingConnectors.Data = geometry;
    }

    private async void OnLoaded(object sender, RoutedEventArgs e)
    {
        Loaded -= OnLoaded;

        if (DataContext is not HealthCheckViewModel viewModel)
        {
            return;
        }

        _viewModel = viewModel;
        await viewModel.StartAsync();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _viewModel?.CancelIfRunning();
        _viewModel = null;
    }
}
