// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Windows;

namespace PCManager.Core.Models;

/// <summary>V8-20 UX-06: the notification groups FPM can actually raise.</summary>
public enum NotificationKind
{
    Boost = 0,
    HealthCheck = 1,
    Cleanup = 2,

    /// <summary>V8-21c9c: low battery and high memory alerts raised by the monitor.</summary>
    ResourceAlerts = 3,

    /// <summary>V9-12: Audio Guard mute/restore and coexistence alerts (off in Audio Guard settings by default).</summary>
    AudioGuard = 4,
}

/// <summary>A user-facing notification type; every row maps to a real producer.</summary>
public sealed record NotificationTypeDefinition(
    NotificationKind Kind,
    string Label,
    string Description);

/// <summary>The per-type switches shown in Settings → Notifications.</summary>
public sealed class NotificationTypeSettings
{
    public bool BoostEnabled { get; set; } = true;

    public bool HealthCheckEnabled { get; set; } = true;

    public bool CleanupEnabled { get; set; } = true;

    public bool ResourceAlertsEnabled { get; set; } = true;

    public bool AudioGuardEnabled { get; set; } = true;

    public bool IsEnabled(NotificationKind kind) => kind switch
    {
        NotificationKind.Boost => BoostEnabled,
        NotificationKind.HealthCheck => HealthCheckEnabled,
        NotificationKind.Cleanup => CleanupEnabled,
        NotificationKind.ResourceAlerts => ResourceAlertsEnabled,
        NotificationKind.AudioGuard => AudioGuardEnabled,
        _ => false,
    };

    public void SetEnabled(NotificationKind kind, bool enabled)
    {
        switch (kind)
        {
            case NotificationKind.Boost:
                BoostEnabled = enabled;
                break;
            case NotificationKind.HealthCheck:
                HealthCheckEnabled = enabled;
                break;
            case NotificationKind.Cleanup:
                CleanupEnabled = enabled;
                break;
            case NotificationKind.ResourceAlerts:
                ResourceAlertsEnabled = enabled;
                break;
            case NotificationKind.AudioGuard:
                AudioGuardEnabled = enabled;
                break;
        }
    }

    public void Reset()
    {
        BoostEnabled = true;
        HealthCheckEnabled = true;
        CleanupEnabled = true;
        ResourceAlertsEnabled = true;
        AudioGuardEnabled = true;
    }

    public NotificationTypeSettings Copy() => new()
    {
        BoostEnabled = BoostEnabled,
        HealthCheckEnabled = HealthCheckEnabled,
        CleanupEnabled = CleanupEnabled,
        ResourceAlertsEnabled = ResourceAlertsEnabled,
        AudioGuardEnabled = AudioGuardEnabled,
    };
}

public static class NotificationCatalog
{
    public static IReadOnlyList<NotificationTypeDefinition> All { get; } = new[]
    {
        new NotificationTypeDefinition(
            NotificationKind.Boost,
            "Boost results",
            "A tray alert after Boost trims memory. Manual Home and toolbar results stay in the page."),
        new NotificationTypeDefinition(
            NotificationKind.HealthCheck,
            "Health check results",
            "A tray alert when a completed check has a result to read. Cancelled checks stay silent."),
        new NotificationTypeDefinition(
            NotificationKind.Cleanup,
            "Cleanup results",
            "A tray alert after a confirmed Deep cleanup finishes, with the measured result."),
        new NotificationTypeDefinition(
            NotificationKind.ResourceAlerts,
            "Resource alerts",
            "A tray alert when the battery drops to 20% while unplugged, or memory reaches 90%. At most one of each every 30 minutes."),
        new NotificationTypeDefinition(
            NotificationKind.AudioGuard,
            "Audio Guard",
            "A tray alert when Audio Guard mutes or restores sound or another audio guard is running. Off in Audio Guard settings until enabled there."),
    };

    public static NotificationTypeDefinition Get(NotificationKind kind) =>
        All.First(definition => definition.Kind == kind);
}

/// <summary>Why an alert was shown or held, so the caller can log an honest reason.</summary>
public readonly record struct NotificationDecision(bool ShouldShow, string Reason);

/// <summary>
/// Pure policy for UX-06: a type switch must be on, and quiet mode must not be holding alerts.
/// No Windows dependency, so every combination is testable.
/// </summary>
public static class NotificationPolicy
{
    public static NotificationDecision Decide(
        NotificationKind kind,
        NotificationTypeSettings settings,
        QuietModeEvaluation quiet)
    {
        if (!settings.IsEnabled(kind))
        {
            return new NotificationDecision(false, "that notification type is turned off");
        }

        if (quiet.IsQuiet)
        {
            string reason = quiet.Trigger == QuietModeTrigger.FullscreenApp
                ? "a full-screen app or presentation is running"
                : "quiet hours are active";
            return new NotificationDecision(false, reason);
        }

        return new NotificationDecision(true, "shown");
    }
}

/// <summary>Target shell page or feature window when a user clicks a tray balloon notification.</summary>
public readonly record struct NotificationBalloonTarget(string? PageKey, string? FeatureSurfaceKey);

/// <summary>Maps each real notification producer to the surface that owns its details.</summary>
public static class NotificationBalloonRoute
{
    public static NotificationBalloonTarget Resolve(NotificationKind kind) => kind switch
    {
        NotificationKind.HealthCheck => new(null, FeatureSurfaces.HealthCheck),
        NotificationKind.Cleanup => new(null, FeatureSurfaces.DeepCleanup),
        NotificationKind.AudioGuard => new("audio-guard", null),
        _ => new("home", null),
    };
}
