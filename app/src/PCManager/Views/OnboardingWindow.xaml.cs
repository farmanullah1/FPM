using System.ComponentModel;
using System.Windows;
using PCManager.ViewModels;

namespace PCManager.Views;

/// <summary>
/// One-page first-run onboarding. Finish applies the draft choices; Skip and closing the window
/// only record that onboarding was dismissed, so no setting changes accidentally.
/// </summary>
public partial class OnboardingWindow : Window
{
    private readonly OnboardingViewModel _viewModel;
    private bool _completed;

    public OnboardingWindow(OnboardingViewModel viewModel)
    {
        InitializeComponent();
        _viewModel = viewModel;
        DataContext = viewModel;
    }

    private void Finish_Click(object sender, RoutedEventArgs e)
    {
        _viewModel.Finish();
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
