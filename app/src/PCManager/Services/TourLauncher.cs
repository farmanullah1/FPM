// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.ViewModels;

namespace PCManager.Services;

/// <summary>
/// Keeps page view models away from the main window. The shell subscribes once and owns the overlay.
/// </summary>
public sealed class TourLauncher : ITourLauncher
{
    public event EventHandler? Requested;

    public bool IsAvailable => Requested is not null;

    public void Launch() => Requested?.Invoke(this, EventArgs.Empty);
}
