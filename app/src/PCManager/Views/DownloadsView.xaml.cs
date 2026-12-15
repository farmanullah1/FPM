// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;
using PCManager.Localization;
using PCManager.ViewModels;

namespace PCManager.Views;

public partial class DownloadsView : UserControl
{
    public DownloadsView()
    {
        InitializeComponent();
        // The page only re-reads the queue while it is on screen, so a closed page cannot keep
        // polling the engine or hold it awake.
        Loaded += (_, _) => (DataContext as DownloadsViewModel)?.StartWatching();
        Unloaded += (_, _) => (DataContext as DownloadsViewModel)?.StopWatching();
    }

    /// <summary>The feature window already owns the chrome; a second Pop-out there would open itself.</summary>
    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;

    /// <summary>
    /// Picks a folder with the shell's own dialog. The view model owns the path; this only asks
    /// Windows, so no view model depends on a window class.
    /// </summary>
    private void ChooseFolder_Click(object sender, RoutedEventArgs e)
    {
        if (DataContext is not DownloadsViewModel page)
        {
            return;
        }

        var dialog = new OpenFolderDialog
        {
            Title = AppLocalization.Get("Downloads_ChooseFolder"),
            InitialDirectory = page.AddFolder,
            Multiselect = false,
        };

        if (dialog.ShowDialog(Window.GetWindow(this)) == true)
        {
            page.AddFolder = dialog.FolderName;
        }
    }
}
