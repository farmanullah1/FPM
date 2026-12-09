using PCManager.Core.Models;
using Xunit;
using PCManager.Services.Notifications;
using PCManager.ViewModels;

namespace PCManager.Tests;

public sealed class NotificationCenterTests
{
    [Fact]
    public void Add_keeps_newest_first_and_counts_unread()
    {
        var service = new NotificationCenterService();

        service.Add(NotificationKind.Boost, "Boost", "First");
        service.Add(NotificationKind.HealthCheck, "Health", "Second");

        Assert.Equal(2, service.Entries.Count);
        Assert.Equal("Health", service.Entries[0].Title);
        Assert.Equal(2, service.UnreadCount);
    }

    [Fact]
    public void MarkAllRead_clears_the_unread_count()
    {
        var service = new NotificationCenterService();
        service.Add(NotificationKind.Cleanup, "Cleanup", "Done");

        service.MarkAllRead();

        Assert.Equal(0, service.UnreadCount);
        Assert.True(service.Entries[0].IsRead);
    }

    [Fact]
    public void Clear_removes_every_entry()
    {
        var service = new NotificationCenterService();
        service.Add(NotificationKind.Boost, "Boost", "Done");

        service.Clear();

        Assert.Empty(service.Entries);
        Assert.Equal(0, service.UnreadCount);
    }

    [Fact]
    public void Opening_the_centre_marks_entries_read()
    {
        var service = new NotificationCenterService();
        service.Add(NotificationKind.Boost, "Boost", "Done");
        var viewModel = new NotificationCenterViewModel(service);

        viewModel.ToggleCommand.Execute(null);

        Assert.True(viewModel.IsOpen);
        Assert.Equal(0, viewModel.UnreadCount);
        Assert.False(viewModel.HasUnread);
    }
}
