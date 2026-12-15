// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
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
    public void Unread_and_read_state_survive_a_new_service()
    {
        var settings = new MemorySettings();
        var first = new NotificationCenterService(settings);
        first.Add(NotificationKind.HealthCheck, "Health", "Done");

        var second = new NotificationCenterService(settings);
        Assert.Single(second.Entries);
        Assert.Equal(1, second.UnreadCount);

        second.MarkAllRead();
        var third = new NotificationCenterService(settings);
        Assert.Equal(0, third.UnreadCount);
        Assert.True(third.Entries[0].IsRead);
        Assert.True(settings.SaveCount >= 2);
    }

    [Fact]
    public void Clear_survives_a_new_service()
    {
        var settings = new MemorySettings();
        var first = new NotificationCenterService(settings);
        first.Add(NotificationKind.Cleanup, "Cleanup", "Done");
        first.Clear();

        var second = new NotificationCenterService(settings);

        Assert.Empty(second.Entries);
        Assert.Equal(0, second.UnreadCount);
    }

    [Fact]
    public void Add_raises_one_notification_added_event()
    {
        var service = new NotificationCenterService();
        NotificationEntry? raised = null;
        int count = 0;
        service.NotificationAdded += (_, entry) =>
        {
            raised = entry;
            count++;
        };

        service.Add(NotificationKind.HealthCheck, "Health", "Done");

        Assert.Equal(1, count);
        Assert.NotNull(raised);
        Assert.Equal("Health", raised!.Title);
        Assert.Contains("Health check results", raised.AutomationName);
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

    private sealed class MemorySettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public int SaveCount { get; private set; }

        public void Save() => SaveCount++;
    }
}
