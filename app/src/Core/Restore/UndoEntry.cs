// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Restore;

public sealed record UndoEntry(
    string Id,
    string Type,
    string Title,
    string Detail,
    DateTime OccurredUtc,
    bool UndoAvailable,
    string ActionText,
    string Reason,
    bool CanAct = false);

public sealed record RestoreDefaultSettingItem(
    string Id,
    string Title,
    string Description,
    string ActionText,
    bool Accepted,
    bool IsChanged = false,
    bool IsAvailable = true,
    string CurrentValue = "",
    string BaselineValue = "",
    string AvailabilityReason = "");

/// <summary>A startup toggle FPM already made, kept so the Restore timeline can undo it later.</summary>
public sealed record StartupChangeRecord(
    string Id,
    string AppId,
    string AppName,
    bool EnabledBefore,
    bool EnabledAfter,
    DateTime ChangedUtc,
    bool Undone);
