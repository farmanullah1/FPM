// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;
using PCManager.ViewModels;

namespace PCManager.Views;

/// <summary>V9-12 in-app Audio Guard page; the same view is hosted by its Pop-out window.</summary>
public partial class AudioGuardView : UserControl
{
    public AudioGuardView()
    {
        InitializeComponent();
        Loaded += (_, _) => (DataContext as AudioGuardViewModel)?.Refresh();
    }

    /// <summary>Inside its own window a Pop-out button would only focus that same window.</summary>
    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
