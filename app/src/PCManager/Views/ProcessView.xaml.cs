// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

/// <summary>§7.4 in-app Process page; the same view is hosted by its Pop-out window.</summary>
public partial class ProcessView : UserControl
{
    public ProcessView()
    {
        InitializeComponent();
    }

    /// <summary>Inside its own window a Pop-out button would only focus that same window.</summary>
    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
