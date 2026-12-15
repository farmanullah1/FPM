// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Restore;

namespace PCManager.ViewModels;

public sealed partial class RestoreViewModel
{
    private void BuildDefaultSettings()
    {
        DefaultSettings.Clear();
        DefaultSettingsReport report = _drift.Measure();
        DefaultSettingsSummary = report.Summary;
        DefaultSettingsChangedText = report.ChangedCount == 0
            ? "No changed rows."
            : $"{report.ChangedCount} row(s) need a decision.";
        DefaultSettingsRecommendationText = report.ChangedCount == 1
            ? "Recommend restoring 1 item"
            : $"Recommend restoring {report.ChangedCount} items";

        foreach (DefaultSettingDrift row in report.Rows)
        {
            DefaultSettings.Add(new RestoreDefaultSettingItem(
                row.Id,
                row.Title,
                row.Description,
                row.ActionText,
                false,
                row.IsChanged,
                row.IsAvailable,
                row.CurrentValue,
                row.BaselineValue,
                row.UnavailableReason));
        }
    }

    private async Task RestoreSettingAsync(RestoreDefaultSettingItem? item)
    {
        if (item is null)
        {
            return;
        }

        if (!item.IsAvailable)
        {
            StatusMessage = item.AvailabilityReason;
            return;
        }

        switch (item.Id)
        {
            case "browser":
            case "pdf":
            case "image":
            case "mail":
                _launcher.OpenUri("ms-settings:defaultapps");
                StatusMessage = $"Opened Windows Default apps for {item.Title}.";
                break;
            case "proxy":
                if (!_confirmation.Confirm(
                        "Restore the proxy setting?",
                        $"FPM will write the accepted baseline proxy value: {item.BaselineValue}."))
                {
                    StatusMessage = "Proxy restore cancelled.";
                    return;
                }

                OperationResult result = _drift.Restore(item.Id);
                StatusMessage = result.Message;
                if (result.Success)
                {
                    await RefreshAsync();
                }
                break;
            case "startup":
                _navigation.Navigate(PageKeys.Startup);
                StatusMessage = "Open Startup and review the entries marked New there.";
                break;
            case "hosts":
                _navigation.Navigate(PageKeys.Protection);
                StatusMessage = "Open Protection to remove only FPM's marked hosts block.";
                break;
            case "explorer":
                _navigation.Navigate(PageKeys.Debloat);
                StatusMessage = "Open Debloat to review the FPM journal.";
                break;
            default:
                StatusMessage = "Unknown default-setting row.";
                break;
        }

        await Task.CompletedTask;
    }

    private void KeepSetting(RestoreDefaultSettingItem? item)
    {
        if (item is null)
        {
            return;
        }

        OperationResult result = _drift.Accept(item.Id);
        StatusMessage = result.Success
            ? $"{item.Title} accepted as the current baseline."
            : result.Message;
        if (result.Success)
        {
            BuildDefaultSettings();
        }
    }
}
