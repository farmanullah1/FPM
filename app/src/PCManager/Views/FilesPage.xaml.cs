// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

/// <summary>§M3 / ST-04–06: Shared Files page (Downloads · Large files · Duplicates).</summary>
public partial class FilesPage : UserControl
{
    public FilesPage()
    {
        InitializeComponent();
    }

    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
