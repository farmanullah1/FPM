// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using PCManager.Services.Settings;

namespace PCManager.ViewModels;

public sealed partial class SettingsViewModel
{
    public RelayCommand ExportSettingsCommand { get; private set; } = null!;
    public RelayCommand ImportSettingsCommand { get; private set; } = null!;

    private void InitializeSettingsTransfer()
    {
        ExportSettingsCommand = new RelayCommand(ExportSettings);
        ImportSettingsCommand = new RelayCommand(ImportSettings);
    }

    private void ExportSettings()
    {
        var dialog = new SaveFileDialog
        {
            Title = "Export FPM settings",
            FileName = "fpm-settings.json",
            Filter = "FPM settings (*.json)|*.json|JSON (*.json)|*.json",
            AddExtension = true,
        };

        if (dialog.ShowDialog() != true)
        {
            return;
        }

        try
        {
            _transfer.ExportToFile(dialog.FileName);
            StatusMessage = "Portable settings exported to " + dialog.FileName;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            StatusMessage = "Settings export failed: " + ex.Message;
            _logger.Error("Settings export failed.", ex);
        }
    }

    private void ImportSettings()
    {
        var dialog = new OpenFileDialog
        {
            Title = "Import FPM settings",
            Filter = "FPM settings (*.json)|*.json|JSON (*.json)|*.json",
            CheckFileExists = true,
        };

        if (dialog.ShowDialog() != true)
        {
            return;
        }

        SettingsImportResult result = _transfer.ImportFromFile(dialog.FileName);
        StatusMessage = result.Message;

        if (!result.Success)
        {
            return;
        }

        _theme.Apply(_settings.Current.Theme);
        Temperature.RefreshUnits();
        RefreshImportedProperties();
    }

    private void RefreshImportedProperties()
    {
        OnPropertyChanged(nameof(IsDark));
        OnPropertyChanged(nameof(ThemeLabel));
        OnPropertyChanged(nameof(SmartBoostEnabled));
        OnPropertyChanged(nameof(SmartBoostThreshold));
        OnPropertyChanged(nameof(SmartBoostThresholdText));
        OnPropertyChanged(nameof(ShowSplash));
        OnPropertyChanged(nameof(CloseToTray));
        OnPropertyChanged(nameof(ReduceMotion));
        OnPropertyChanged(nameof(MainWindowFollowDesktops));
        OnPropertyChanged(nameof(ToolbarFollowDesktops));
        OnPropertyChanged(nameof(QuarantinePolicyText));
        OnPropertyChanged(nameof(IsFahrenheit));
        OnPropertyChanged(nameof(UsageTrackingEnabled));
        OnPropertyChanged(nameof(IsWindowsDebloatEnabled));
        OnPropertyChanged(nameof(IsAndroidDebloatEnabled));
        OnPropertyChanged(nameof(DebloatFeatureStatusText));
        DebloatFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }
}
