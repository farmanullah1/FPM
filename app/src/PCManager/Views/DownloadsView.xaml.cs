// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

public partial class DownloadsView : UserControl
{
    public DownloadsView()
    {
        InitializeComponent();
    }

    /// <summary>The feature window already owns the chrome; a second Pop-out there would open itself.</summary>
    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
