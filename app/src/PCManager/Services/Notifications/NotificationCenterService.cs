// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>V8-21c1: keeps the newest 50 notifications for the title-bar centre.</summary>
public sealed class NotificationCenterService : INotificationCenterService
{
    private const int MaxEntries = 50;
    private readonly List<NotificationEntry> _entries;
    private readonly ISettingsService? _settings;

    public NotificationCenterService(ISettingsService? settings = null)
    {
        _settings = settings;

        List<NotificationEntry>? stored = settings?.Current.NotificationHistory;
        _entries = stored ?? new List<NotificationEntry>();
        if (settings is not null && stored is null)
        {
            settings.Current.NotificationHistory = _entries;
        }

        if (_entries.Count > MaxEntries)
        {
            _entries.RemoveRange(MaxEntries, _entries.Count - MaxEntries);
            Persist();
        }
    }

    public IReadOnlyList<NotificationEntry> Entries => _entries;

    public int UnreadCount => _entries.Count(entry => !entry.IsRead);

    public event EventHandler? Changed;

    public event EventHandler<NotificationEntry>? NotificationAdded;

    public void Add(NotificationKind kind, string title, string message)
    {
        var entry = new NotificationEntry
        {
            Kind = kind,
            Title = title,
            Message = message,
        };
        _entries.Insert(0, entry);

        if (_entries.Count > MaxEntries)
        {
            _entries.RemoveRange(MaxEntries, _entries.Count - MaxEntries);
        }

        Persist();
        NotificationAdded?.Invoke(this, entry);
        Changed?.Invoke(this, EventArgs.Empty);
    }

    public void MarkAllRead()
    {
        bool changed = false;
        foreach (NotificationEntry entry in _entries.Where(entry => !entry.IsRead))
        {
            entry.IsRead = true;
            changed = true;
        }

        if (changed)
        {
            Persist();
            Changed?.Invoke(this, EventArgs.Empty);
        }
    }

    public void Clear()
    {
        if (_entries.Count == 0)
        {
            return;
        }

        _entries.Clear();
        Persist();
        Changed?.Invoke(this, EventArgs.Empty);
    }

    private void Persist()
    {
        if (_settings is null)
        {
            return;
        }

        _settings.Current.NotificationHistory = _entries;
        _settings.Save();
    }
}
