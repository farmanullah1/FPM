// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Extensions.DependencyInjection;
using PCManager.ViewModels;
using PCManager.Views;

namespace PCManager.Services;

/// <summary>
/// Owns the singleton floating-toolbar window. The window is created lazily on first use
/// and hidden (not destroyed) afterwards so reopening it is instant.
/// </summary>
public sealed class FloatingToolbarHost : IFloatingToolbarHost
{
    private readonly IServiceProvider _services;
    private FloatingToolbarWindow? _window;

    public FloatingToolbarHost(IServiceProvider services) => _services = services;

    public bool IsVisible => _window?.IsVisible == true;

    public void Show()
    {
        if (_window is null)
        {
            _window = _services.GetRequiredService<FloatingToolbarWindow>();
            _window.Closed += (_, _) => _window = null;
        }

        // W4: the toolbar must never steal focus from the app the user is working in.
        _window.Show();
    }

    public void Hide()
    {
        if (_window is { IsVisible: true })
        {
            _window.Hide();
        }
    }

    public void OpenMainWindow()
    {
        if (System.Windows.Application.Current is App app)
        {
            app.RequestShow();
        }
    }
}
