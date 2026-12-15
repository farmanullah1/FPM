// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

public sealed partial class DeepUninstallViewModel
{
    public async Task ScanLeftoversForAppAsync(InstalledAppViewModel app)
    {
        LeftoverTargetApp = app.Name;
        await ScanLeftoversAsync(app.Name, app.App.Publisher);
    }

    public async Task ScanLeftoversAsync(string appName, string? publisher = null)
    {
        if (_leftoverScanner is null)
        {
            LeftoverSummary = "Leftovers scanner is not available.";
            return;
        }

        if (string.IsNullOrWhiteSpace(appName))
        {
            LeftoverSummary = "Enter an application name to scan for leftovers.";
            return;
        }

        LeftoverTargetApp = appName;
        IsScanningLeftovers = true;
        LeftoverSummary = $"Scanning for orphaned files, folders, and registry keys for '{appName}'…";

        try
        {
            AppLeftoverScanResult result = await _leftoverScanner.ScanLeftoversAsync(appName, publisher);

            LeftoverItems.Clear();
            foreach (AppLeftoverItem item in result.Items)
            {
                LeftoverItems.Add(item);
            }

            HasLeftoverItems = LeftoverItems.Count > 0;
            LeftoverSummary = result.FoundAny
                ? $"Found {result.Items.Count} leftover remnants for '{appName}': " +
                  $"{ByteFormatter.Format(result.TotalBytes)} in folders and {result.RegKeyCount} registry key(s)."
                : $"No orphaned remnants or leftovers detected for '{appName}'.";
        }
        catch (Exception ex)
        {
            LeftoverSummary = $"Leftovers scan failed: {ex.Message}";
            _logger.Error("Leftovers scan failed.", ex);
        }
        finally
        {
            IsScanningLeftovers = false;
        }
    }

    private async Task CleanLeftoversAsync()
    {
        if (_leftoverScanner is null || LeftoverItems.Count == 0)
        {
            return;
        }

        int count = LeftoverItems.Count(item => item.IsSelected);
        if (count == 0)
        {
            StatusMessage = "No leftover items are selected.";
            return;
        }

        if (!_confirmation.Confirm(
                "Clean App Leftovers",
                $"Clean {count} selected leftover item(s)?\n\nFolders will be moved to the Windows Recycle Bin, " +
                "and any registry keys will be backed up to a .reg file first."))
        {
            return;
        }

        IsBusy = true;
        StatusMessage = "Cleaning app leftovers (Recycle Bin & registry backup)…";

        try
        {
            OperationResult result = await _leftoverScanner.CleanLeftoversAsync(
                LeftoverItems,
                createRegBackup: true);

            StatusMessage = result.Message;
            await ScanLeftoversAsync(LeftoverTargetApp);
        }
        catch (Exception ex)
        {
            StatusMessage = $"Clean leftovers failed: {ex.Message}";
            _logger.Error("Clean leftovers failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private async Task ExportRegBackupAsync()
    {
        if (_leftoverScanner is null)
        {
            return;
        }

        List<string> registryKeys = LeftoverItems
            .Where(item => item.Kind == AppLeftoverKind.RegistryKey)
            .Select(item => item.TargetPath)
            .ToList();

        if (registryKeys.Count == 0)
        {
            StatusMessage = "No registry remnants are in the leftovers list.";
            return;
        }

        string backupDirectory = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "FPM",
            "Backups");
        string backupFile = Path.Combine(
            backupDirectory,
            $"reg_leftovers_{DateTime.Now:yyyyMMdd_HHmmss}.reg");

        OperationResult result = await _leftoverScanner.ExportRegBackupAsync(registryKeys, backupFile);
        StatusMessage = result.Message;
    }

    partial void OnHasLeftoverItemsChanged(bool value)
    {
        CleanLeftoversCommand.NotifyCanExecuteChanged();
        ExportRegBackupCommand.NotifyCanExecuteChanged();
    }

    partial void OnIsScanningLeftoversChanged(bool value)
    {
        ScanLeftoversCommand.NotifyCanExecuteChanged();
        CleanLeftoversCommand.NotifyCanExecuteChanged();
        ExportRegBackupCommand.NotifyCanExecuteChanged();
    }
}
