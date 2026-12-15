// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using PCManager.Views;

namespace PCManager.Services;

/// <summary>Keeps one local-tool window open at a time and focuses it when a tool is relaunched.</summary>
public sealed class AiToolWindowService(Func<AiToolWindowViewModel> viewModelFactory) : IAiToolWindowService
{
    private AiToolWindow? _window;

    public void Open(string toolId)
    {
        if (_window is { IsLoaded: true })
        {
            _window.SelectTool(toolId);
            if (_window.WindowState == WindowState.Minimized)
            {
                _window.WindowState = WindowState.Normal;
            }

            _window.Activate();
            return;
        }

        var window = new AiToolWindow(viewModelFactory(), toolId);
        if (Application.Current?.MainWindow is { IsVisible: true } owner)
        {
            window.Owner = owner;
        }

        window.Closed += (_, _) => _window = null;
        _window = window;
        window.Show();
    }
}