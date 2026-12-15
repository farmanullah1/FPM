// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Windows;
using PCManager.ViewModels;

namespace PCManager.Views;

/// <summary>
/// One-page first-run onboarding. Show me around applies the draft choices and then asks the shell
/// for the coach-mark tour; Skip and closing only record that onboarding was dismissed.
/// </summary>
public partial class OnboardingWindow : FpmWindow
{
    private readonly OnboardingViewModel _viewModel;
    private bool _completed;

    public OnboardingWindow(OnboardingViewModel viewModel)
    {
        InitializeComponent();
        _viewModel = viewModel;
        DataContext = viewModel;
    }

    public bool ShowTour => _viewModel.ShowTour;

    private void Tour_Click(object sender, RoutedEventArgs e)
    {
        _viewModel.FinishAndShowTour();
        _completed = true;
        DialogResult = true;
    }

    private void Skip_Click(object sender, RoutedEventArgs e)
    {
        _viewModel.Skip();
        _completed = true;
        DialogResult = true;
    }

    protected override void OnClosing(CancelEventArgs e)
    {
        if (!_completed)
        {
            _viewModel.Skip();
            _completed = true;
        }

        base.OnClosing(e);
    }
}
