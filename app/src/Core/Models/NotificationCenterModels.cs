// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Serialization;

namespace PCManager.Core.Models;

/// <summary>V8-21c1: one notification kept in the in-app centre.</summary>
public sealed class NotificationEntry
{
    public Guid Id { get; init; } = Guid.NewGuid();

    public NotificationKind Kind { get; init; }

    public string Title { get; init; } = string.Empty;

    public string Message { get; init; } = string.Empty;

    public DateTimeOffset CreatedUtc { get; init; } = DateTimeOffset.UtcNow;

    public bool IsRead { get; set; }

    [JsonIgnore]
    public string KindLabel => NotificationCatalog.Get(Kind).Label;

    [JsonIgnore]
    public string TimeText => CreatedUtc.ToLocalTime().ToString("HH:mm");

    [JsonIgnore]
    public string AutomationName => $"{KindLabel}: {Title}. {Message}";
}
