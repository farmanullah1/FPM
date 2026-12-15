// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Controls;

namespace PCManager.Views;

/// <summary>HM-01: the list of local tips. The feature window prints the header, so this view has none.</summary>
public partial class TipsView : UserControl, IWindowBody
{
    public TipsView()
    {
        InitializeComponent();
    }

    /// <summary>Kept for the shared body contract; this view never draws its own header.</summary>
    public bool HideHeader { get; set; }
}
