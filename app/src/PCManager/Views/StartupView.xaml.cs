// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

/// <summary>V8-09 dedicated Startup page and Pop-out body.</summary>
public partial class StartupView : UserControl
{
    public StartupView()
    {
        InitializeComponent();
    }

    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
