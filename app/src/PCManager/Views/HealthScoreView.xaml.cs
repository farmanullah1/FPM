// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

public partial class HealthScoreView : UserControl, IWindowBody
{
    public HealthScoreView()
    {
        InitializeComponent();
    }

    /// <summary>The feature window already prints the header; do not repeat it there.</summary>
    public bool HideHeader
    {
        get => Header.Visibility == System.Windows.Visibility.Collapsed;
        set => Header.Visibility = value ? System.Windows.Visibility.Collapsed : System.Windows.Visibility.Visible;
    }
}
