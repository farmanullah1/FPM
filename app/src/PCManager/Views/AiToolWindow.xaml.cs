// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using PCManager.ViewModels;

namespace PCManager.Views;

public partial class AiToolWindow : FpmWindow
{
    private readonly AiToolWindowViewModel _viewModel;

    public AiToolWindow(AiToolWindowViewModel viewModel, string toolId)
    {
        _viewModel = viewModel;
        InitializeComponent();
        DataContext = viewModel;
        viewModel.Configure(toolId);
        ToolTabs.SelectedIndex = viewModel.SelectedTabIndex;
        viewModel.CaptureRequested += OnCaptureRequested;
        Closed += (_, _) => viewModel.CaptureRequested -= OnCaptureRequested;
    }

    public void SelectTool(string toolId)
    {
        _viewModel.Configure(toolId);
        ToolTabs.SelectedIndex = _viewModel.SelectedTabIndex;
        Activate();
    }

    private void OnCaptureRequested(object? sender, AiCapturePurpose purpose)
    {
        var capture = new RegionCaptureWindow(
            purpose == AiCapturePurpose.Color ? RegionCaptureMode.Color : RegionCaptureMode.Region)
        {
            Owner = this,
        };

        if (capture.ShowDialog() == true && capture.Result is { } result)
        {
            _viewModel.HandleCapture(
                result.Screenshot,
                result.Region,
                purpose == AiCapturePurpose.Color);
        }
    }

    private void HashDropBox_Drop(object sender, DragEventArgs e)
    {
        if (e.Data.GetData(DataFormats.FileDrop) is string[] files && files.Length > 0)
        {
            _viewModel.HashFilePath = files[0];
            _viewModel.HashStatus = "Ready to calculate.";
        }
    }
}