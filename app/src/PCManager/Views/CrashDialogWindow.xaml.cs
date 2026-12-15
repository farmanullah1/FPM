// SPDX-License-Identifier: GPL-3.0-or-later

using System.Windows;

namespace PCManager.Views;

/// <summary>
/// V9-91: local, redacted crash dialog with Restart / Close. Never uploads anything.
/// </summary>
public partial class CrashDialogWindow : FpmWindow
{
    public bool RestartRequested { get; private set; }

    public CrashDialogWindow(string redactedReport, string? savedReportPath)
    {
        InitializeComponent();
        ReportBox.Text = string.IsNullOrWhiteSpace(savedReportPath)
            ? redactedReport
            : $"Saved to: {savedReportPath}{Environment.NewLine}{Environment.NewLine}{redactedReport}";
    }

    private void Restart_Click(object sender, RoutedEventArgs e)
    {
        RestartRequested = true;
        DialogResult = true;
        Close();
    }

    private void Close_Click(object sender, RoutedEventArgs e)
    {
        RestartRequested = false;
        DialogResult = false;
        Close();
    }
}
