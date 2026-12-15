// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Specialized;
using System.ComponentModel;
using System.Windows;
using System.Windows.Controls;
using PCManager.ViewModels;
using MotionKit = PCManager.Motion.Motion;

namespace PCManager.Views;

/// <summary>§7.3 Advanced tab (V8-08b): the Cleanup Center as its own view, with its motion intact.</summary>
public partial class CleanupCenterView : UserControl
{
    private StorageViewModel? _viewModel;

    public CleanupCenterView()
    {
        InitializeComponent();
        DataContextChanged += OnDataContextChanged;
    }

    private void OnDataContextChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        if (_viewModel is not null)
        {
            _viewModel.PropertyChanged -= OnViewModelPropertyChanged;
            _viewModel.CleanupItems.CollectionChanged -= OnCleanupItemsChanged;
        }

        _viewModel = e.NewValue as StorageViewModel;
        if (_viewModel is null)
        {
            return;
        }

        _viewModel.PropertyChanged += OnViewModelPropertyChanged;
        _viewModel.CleanupItems.CollectionChanged += OnCleanupItemsChanged;
        ApplyBusyMotion(_viewModel.IsBusy);
    }

    private void OnViewModelPropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        if (e.PropertyName == nameof(StorageViewModel.IsBusy) && sender is StorageViewModel viewModel)
        {
            ApplyBusyMotion(viewModel.IsBusy);
        }
    }

    private void ApplyBusyMotion(bool busy)
    {
        if (busy)
        {
            MotionKit.StartShimmer(CleanupScanIcon);
        }
        else
        {
            MotionKit.StopShimmer(CleanupScanIcon);
        }
    }

    private void OnCleanupItemsChanged(object? sender, NotifyCollectionChangedEventArgs e)
    {
        Dispatcher.BeginInvoke(() =>
        {
            var elements = new List<FrameworkElement>();
            for (int index = 0; index < CleanupItemsList.Items.Count && elements.Count < 12; index++)
            {
                if (CleanupItemsList.ItemContainerGenerator.ContainerFromIndex(index) is FrameworkElement element)
                {
                    elements.Add(element);
                }
            }

            MotionKit.Stagger(elements);
        });
    }
}
