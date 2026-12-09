using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>V8-21c1: the title-bar notification centre.</summary>
public sealed partial class NotificationCenterViewModel : ObservableObject
{
    private readonly INotificationCenterService _service;

    public NotificationCenterViewModel(INotificationCenterService service)
    {
        _service = service;
        _service.Changed += (_, _) => Refresh();
        ToggleCommand = new RelayCommand(Toggle);
        CloseCommand = new RelayCommand(() => IsOpen = false);
        MarkAllReadCommand = new RelayCommand(_service.MarkAllRead);
        ClearCommand = new RelayCommand(_service.Clear);
        Refresh();
    }

    public ObservableCollection<NotificationEntry> Entries { get; } = new();

    [ObservableProperty]
    private bool _isOpen;

    public int UnreadCount => Entries.Count(entry => !entry.IsRead);

    public bool HasUnread => UnreadCount > 0;

    public bool IsEmpty => Entries.Count == 0;

    public IRelayCommand ToggleCommand { get; }

    public IRelayCommand CloseCommand { get; }

    public IRelayCommand MarkAllReadCommand { get; }

    public IRelayCommand ClearCommand { get; }

    private void Toggle()
    {
        IsOpen = !IsOpen;
        if (IsOpen)
        {
            _service.MarkAllRead();
            Refresh();
        }
    }

    private void Refresh()
    {
        Entries.Clear();
        foreach (NotificationEntry entry in _service.Entries)
        {
            Entries.Add(entry);
        }

        OnPropertyChanged(nameof(UnreadCount));
        OnPropertyChanged(nameof(HasUnread));
        OnPropertyChanged(nameof(IsEmpty));
    }
}
