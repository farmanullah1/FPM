// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using PCManager.ViewModels;

namespace PCManager.Views.Cleanup;

/// <summary>
/// §7.3: a scan starts when the window opens and stops if it closes first, so a closed window never
/// keeps reading the disk.
/// </summary>
public partial class DeepCleanupView : UserControl
{
    private DeepCleanupViewModel? _viewModel;

    public DeepCleanupView()
    {
        InitializeComponent();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private async void OnLoaded(object sender, RoutedEventArgs e)
    {
        Loaded -= OnLoaded;

        if (DataContext is not DeepCleanupViewModel viewModel)
        {
            return;
        }

        _viewModel = viewModel;
        await viewModel.StartAsync();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _viewModel?.CancelIfScanning();
        _viewModel = null;
    }
}
