// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Feedback;
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>V8-20 UX-06: one route for all FPM tray alerts; the policy is applied before showing.</summary>
public interface ITrayNotificationService
{
    bool Notify(NotificationKind kind, string title, string message);
}

/// <summary>V8-21c9c: the background sampler behind the low-battery and high-memory alerts.</summary>
public interface IResourceAlertMonitor
{
    void Start();

    void Stop();
}

/// <summary>V8-21c1: in-app notification history shown by the title-bar centre.</summary>
public interface INotificationCenterService
{
    IReadOnlyList<NotificationEntry> Entries { get; }

    int UnreadCount { get; }

    event EventHandler? Changed;

    /// <summary>Raised after a newly arriving notification is stored, never for history loaded at startup.</summary>
    event EventHandler<NotificationEntry>? NotificationAdded;

    void Add(NotificationKind kind, string title, string message);

    void MarkAllRead();

    void Clear();
}

/// <summary>FB-01: writes the local feedback bundle; it never uploads anything.</summary>
public interface IFeedbackBundleService
{
    FeedbackBundleResult Save(FeedbackDraft draft, string diagnosticSummary);
}

/// <summary>Native image picker kept behind an interface so the Feedback view model is testable.</summary>
public interface IImagePickerService
{
    string? PickScreenshot();
}
