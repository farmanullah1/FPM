using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>V8-21c1: keeps the newest 50 notifications for the title-bar centre.</summary>
public sealed class NotificationCenterService : INotificationCenterService
{
    private const int MaxEntries = 50;
    private readonly List<NotificationEntry> _entries = new();

    public IReadOnlyList<NotificationEntry> Entries => _entries;

    public int UnreadCount => _entries.Count(entry => !entry.IsRead);

    public event EventHandler? Changed;

    public void Add(NotificationKind kind, string title, string message)
    {
        _entries.Insert(0, new NotificationEntry
        {
            Kind = kind,
            Title = title,
            Message = message,
        });

        if (_entries.Count > MaxEntries)
        {
            _entries.RemoveRange(MaxEntries, _entries.Count - MaxEntries);
        }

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
        Changed?.Invoke(this, EventArgs.Empty);
    }
}
