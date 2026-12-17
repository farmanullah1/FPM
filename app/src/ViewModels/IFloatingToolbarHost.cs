// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.ViewModels;

/// <summary>
/// Shows or hides the floating toolbar pill. Implemented by the WPF layer because it owns
/// windows; the view models only see this interface.
/// </summary>
public interface IFloatingToolbarHost
{
    bool IsVisible { get; }

    void Show();

    void Hide();

    /// <summary>Shows the main window, or hands off to the full UI when running toolbar-only.</summary>
    void OpenMainWindow();
}
