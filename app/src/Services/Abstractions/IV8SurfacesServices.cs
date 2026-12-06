using PCManager.Core.Feedback;
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>V8-20 UX-06: one route for all FPM tray alerts; the policy is applied before showing.</summary>
public interface ITrayNotificationService
{
    bool Notify(NotificationKind kind, string title, string message);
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
