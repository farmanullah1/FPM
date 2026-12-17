// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using PCManager.ViewModels;

namespace PCManager.Views;

public partial class ToolboxView : UserControl
{
    public ToolboxView()
    {
        InitializeComponent();
        Loaded += (_, _) => UpdateColumns(ActualWidth);
        SizeChanged += (_, e) => UpdateColumns(e.NewSize.Width);
    }

    private void UpdateColumns(double width)
    {
        if (DataContext is ToolboxViewModel viewModel)
        {
            viewModel.UpdateColumns(width);
        }
    }

    private void ShortcutBox_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        e.Handled = true;
        if (DataContext is ToolboxViewModel viewModel)
        {
            // Alt chords arrive as Key.System; the pressed key is in SystemKey.
            Key key = e.Key == Key.System ? e.SystemKey : e.Key;
            viewModel.RecordShortcut(Keyboard.Modifiers, key);
        }
    }
}