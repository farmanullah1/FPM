// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Restore;

namespace PCManager.ViewModels;

public sealed partial class RestoreViewModel
{
    private void ApplyTimelineFilter()
    {
        DateTime cutoff = TimelineDateFilter switch
        {
            "Last 7 days" => DateTime.UtcNow.AddDays(-7),
            "Last 30 days" => DateTime.UtcNow.AddDays(-30),
            _ => DateTime.MinValue,
        };

        VisibleTimeline.Clear();
        foreach (UndoEntry entry in Timeline.Where(entry =>
                     TimelineFilter == "All" ||
                     string.Equals(entry.Type, TimelineFilter, StringComparison.OrdinalIgnoreCase))
                 .Where(entry => entry.OccurredUtc >= cutoff))
        {
            VisibleTimeline.Add(entry);
        }
    }

    private async Task UndoAsync(UndoEntry? entry)
    {
        if (entry is null)
        {
            return;
        }

        if (entry.UndoAvailable)
        {
            OperationResult result = await _timeline.UndoAsync(entry.Id);
            StatusMessage = result.Message;
            await RefreshAsync();
            return;
        }

        RouteToOwner(entry);
    }

    private void RouteToOwner(UndoEntry entry)
    {
        switch (entry.Type)
        {
            case "Debloat":
            case "Android":
                _navigation.Navigate(PageKeys.Debloat);
                StatusMessage = entry.Reason;
                break;
            case "Restore point":
                OpenSystemProtection();
                break;
            default:
                StatusMessage = entry.Reason;
                break;
        }
    }
}
