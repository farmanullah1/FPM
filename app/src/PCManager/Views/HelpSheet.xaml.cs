// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using PCManager.ViewModels;

namespace PCManager.Views;

/// <summary>V8-19: the shell's page help and once-per-update What's New sheet.</summary>
public partial class HelpSheet : UserControl
{
    private HelpSheetViewModel? _viewModel;

    public HelpSheet()
    {
        InitializeComponent();
        DimLayer.Background = new SolidColorBrush(Color.FromArgb(148, 15, 15, 18));
        DataContextChanged += OnDataContextChanged;
        SizeChanged += (_, _) => ResizeSheet();
    }

    private void OnDataContextChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        if (_viewModel is not null)
        {
            _viewModel.PropertyChanged -= OnViewModelPropertyChanged;
        }

        _viewModel = e.NewValue as HelpSheetViewModel;

        if (_viewModel is not null)
        {
            _viewModel.PropertyChanged += OnViewModelPropertyChanged;
        }

        ResizeSheet();
    }

    private void OnViewModelPropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        if (e.PropertyName != nameof(HelpSheetViewModel.IsOpen) || _viewModel?.IsOpen != true)
        {
            return;
        }

        ResizeSheet();
        Dispatcher.BeginInvoke(new Action(() => Keyboard.Focus(SheetCard)), DispatcherPriority.Input);
    }

    private void ResizeSheet()
    {
        SheetCard.Width = Math.Min(430, Math.Max(280, ActualWidth - 32));
        SheetCard.MaxHeight = Math.Max(280, ActualHeight - 48);
    }

    private void Root_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Escape && _viewModel?.IsOpen == true)
        {
            _viewModel.Close();
            e.Handled = true;
        }
    }

    private void Close_Click(object sender, RoutedEventArgs e) => _viewModel?.Close();
}
