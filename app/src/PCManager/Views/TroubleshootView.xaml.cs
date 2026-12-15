// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

public partial class TroubleshootView : UserControl
{
    public TroubleshootView()
    {
        InitializeComponent();
    }

    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
