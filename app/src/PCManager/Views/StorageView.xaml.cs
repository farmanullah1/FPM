using System.ComponentModel;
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
        DataContextChanged += OnDataContextChanged;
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
