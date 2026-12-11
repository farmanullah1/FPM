// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Views;

/// <summary>
/// A page view that can hide its in-app header when a feature window already shows the same
/// header grammar, so the window never renders the title twice (§7.6).
/// </summary>
public interface IWindowBody
{
    bool HideHeader { get; set; }
}
