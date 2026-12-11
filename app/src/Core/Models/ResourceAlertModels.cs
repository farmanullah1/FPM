// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>V8-21c9c: the two tray alerts the toolbar/sensor pipeline raises on its own.</summary>
public enum ResourceAlertKind
{
    LowBattery,
    HighMemory,
}

/// <summary>
/// The shipped thresholds: one alert each per 30 minutes so a low battery or a busy day cannot
/// turn into a stream of balloons. Percentages are the point at which the alert fires (inclusive).
/// </summary>
public sealed record ResourceAlertThresholds(
    int LowBatteryPercent,
    int HighMemoryPercent,
    TimeSpan Cooldown)
{
    public static ResourceAlertThresholds Default { get; } = new(20, 90, TimeSpan.FromMinutes(30));
}

/// <summary>One evaluation's readings; a null percentage means Windows did not report it.</summary>
public readonly record struct ResourceAlertReading(
    bool HasBattery,
    int? BatteryPercent,
    bool PluggedIn,
    int? MemoryLoadPercent);

/// <summary>What to raise, if anything. A null kind means "stay quiet".</summary>
public readonly record struct ResourceAlertDecision(
    ResourceAlertKind? Kind,
    string Title,
    string Message)
{
    public bool ShouldAlert => Kind is not null;

    public static ResourceAlertDecision None { get; } = new(null, string.Empty, string.Empty);
}

/// <summary>
/// Pure threshold/cooldown state so the alert rules are testable without sensors. The notification
/// switch and quiet mode are enforced later by <see cref="NotificationPolicy"/> through the tray.
/// </summary>
public sealed class ResourceAlertState
{
    private DateTime? _batteryShownUtc;
    private DateTime? _memoryShownUtc;

    public ResourceAlertDecision Evaluate(
        ResourceAlertReading reading,
        DateTime nowUtc,
        ResourceAlertThresholds thresholds)
    {
        if (ShouldRaiseBattery(reading, nowUtc, thresholds))
        {
            _batteryShownUtc = nowUtc;
            int percent = reading.BatteryPercent!.Value;
            return new ResourceAlertDecision(
                ResourceAlertKind.LowBattery,
                "Battery is low",
                $"Battery is at {percent}% and the PC is unplugged. Plug in soon.");
        }

        if (ShouldRaiseMemory(reading, nowUtc, thresholds))
        {
            _memoryShownUtc = nowUtc;
            int load = reading.MemoryLoadPercent!.Value;
            return new ResourceAlertDecision(
                ResourceAlertKind.HighMemory,
                "Memory is nearly full",
                $"Memory is at {load}%. Open Memory to see what is using it.");
        }

        return ResourceAlertDecision.None;
    }

    private bool ShouldRaiseBattery(
        ResourceAlertReading reading,
        DateTime nowUtc,
        ResourceAlertThresholds thresholds)
        => reading.HasBattery
            && !reading.PluggedIn
            && reading.BatteryPercent is { } percent
            && percent <= thresholds.LowBatteryPercent
            && CooldownElapsed(_batteryShownUtc, nowUtc, thresholds.Cooldown);

    private bool ShouldRaiseMemory(
        ResourceAlertReading reading,
        DateTime nowUtc,
        ResourceAlertThresholds thresholds)
        => reading.MemoryLoadPercent is { } load
            && load >= thresholds.HighMemoryPercent
            && CooldownElapsed(_memoryShownUtc, nowUtc, thresholds.Cooldown);

    private static bool CooldownElapsed(DateTime? lastUtc, DateTime nowUtc, TimeSpan cooldown)
        => lastUtc is not { } last || nowUtc - last >= cooldown;
}
