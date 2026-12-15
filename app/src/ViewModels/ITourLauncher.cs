// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.ViewModels;

/// <summary>
/// Lets a page ask the shell to start the guided tour without referencing the window. The shell
/// owns the overlay and resolves the anchors after navigation.
/// </summary>
public interface ITourLauncher
{
    event EventHandler? Requested;

    void Launch();

    bool IsAvailable { get; }
}
