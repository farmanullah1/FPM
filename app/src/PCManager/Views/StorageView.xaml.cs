// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using PCManager.Motion;
using PCManager.ViewModels;
using MotionKit = PCManager.Motion.Motion;

namespace PCManager.Views;

public partial class StorageView : UserControl
{
    private StorageViewModel? _viewModel;

    public StorageView()
    {
        InitializeComponent();
        AllowDrop = true;
        DragOver += OnStorageDragOver;
        Drop += OnStorageDrop;
        DataContextChanged += OnDataContextChanged;
    }

    private void OnStorageDragOver(object sender, DragEventArgs e)
    {
        if (e.Data.GetDataPresent(DataFormats.FileDrop))
        {
            e.Effects = DragDropEffects.Copy;
            e.Handled = true;
        }
    }

    private void OnStorageDrop(object sender, DragEventArgs e)
    {
        if (_viewModel is null || !e.Data.GetDataPresent(DataFormats.FileDrop))
        {
            return;
        }

        if (e.Data.GetData(DataFormats.FileDrop) is string[] paths)
        {
            string? folder = paths.FirstOrDefault(Directory.Exists)
                ?? paths.Select(Path.GetDirectoryName).FirstOrDefault(d => !string.IsNullOrEmpty(d) && Directory.Exists(d));
            if (!string.IsNullOrEmpty(folder))
            {
                _viewModel.ScanPath = folder;
            }
        }
    }

    private void OnDataContextChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        if (_viewModel is not null)
        {
            _viewModel.PropertyChanged -= OnViewModelPropertyChanged;
        }

        _viewModel = e.NewValue as StorageViewModel;
        if (_viewModel is null)
        {
            return;
        }

        _viewModel.PropertyChanged += OnViewModelPropertyChanged;
        ApplyBusyMotion(_viewModel.IsBusy);
    }

    private void OnViewModelPropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        if (e.PropertyName == nameof(StorageViewModel.IsBusy) &&
            sender is StorageViewModel viewModel)
        {
            ApplyBusyMotion(viewModel.IsBusy);
        }
    }

    private void ApplyBusyMotion(bool busy)
    {
        // The Cleanup Center's icon and rows now shimmer inside CleanupCenterView (V8-08b).
        if (busy)
        {
            MotionKit.StartShimmer(StorageStatusText);
        }
        else
        {
            MotionKit.StopShimmer(StorageStatusText);
        }
    }
}
