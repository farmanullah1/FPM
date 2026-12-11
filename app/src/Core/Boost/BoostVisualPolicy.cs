// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Boost;

/// <summary>How the in-button Boost fill is painted for the current phase.</summary>
public enum BoostFillMode
{
    /// <summary>No fill: idle or motion level None.</summary>
    None,

    /// <summary>A gold tide driven by a real denominator.</summary>
    Determinate,

    /// <summary>A shimmer because the run has no measurable denominator.</summary>
    Indeterminate,

    /// <summary>Full fill left in place while the result and check show.</summary>
    Complete,
}

/// <summary>
/// §7.2 state → visual mapping, kept in Core so the four states (idle, busy, result, error) and the
/// reduced/none motion paths are testable without a window.
/// </summary>
public sealed record BoostVisual(
    BoostFillMode Fill,
    bool ShowRocket,
    bool RocketLeaving,
    bool ShowCheck,
    bool Shake,
    bool ShowCancel,
    string Label,
    string CompactLabel,
    double Progress)
{
    public bool IsBusy => Fill is BoostFillMode.Determinate or BoostFillMode.Indeterminate;
}

public static class BoostVisualPolicy
{
    public const string IdleLabel = "Boost";
    public const string BusyLabel = "Optimizing…";
    public const string ResultLabel = "Boosted";
    public const string ErrorLabel = "Couldn't boost — see details";
    public const string CancelledLabel = "Boost";

    /// <summary>The 360 px button cannot hold the full error sentence; the tooltip still carries it.</summary>
    public const string ErrorCompactLabel = "Boost failed";

    /// <summary>Result and check stay on screen for 2 s before the button settles (§7.2.5).</summary>
    public static TimeSpan SettleDelay { get; } = TimeSpan.FromSeconds(2);

    /// <param name="progress">
    /// 0–1 when the run has a real denominator; <see cref="double.NaN"/> elsewhere, which is what
    /// selects the indeterminate shimmer instead of an invented percentage.
    /// </param>
    /// <param name="cancelled">The last run was cancelled, so the rocket lands rather than leaving.</param>
    public static BoostVisual For(BoostPhase phase, double progress, MotionLevel motion, bool cancelled = false)
    {
        bool full = motion == MotionLevel.Full;
        bool reduced = motion == MotionLevel.Reduced;
        bool hasProgress = !double.IsNaN(progress) && progress > 0;

        switch (phase)
        {
            case BoostPhase.Measuring:
            case BoostPhase.Working:
                return new BoostVisual(
                    motion == MotionLevel.None
                        ? BoostFillMode.None
                        : hasProgress ? BoostFillMode.Determinate : BoostFillMode.Indeterminate,
                    ShowRocket: full,
                    RocketLeaving: false,
                    ShowCheck: false,
                    Shake: false,
                    ShowCancel: true,
                    Label: motion == MotionLevel.None ? IdleLabel : BusyLabel,
                    CompactLabel: motion == MotionLevel.None ? IdleLabel : BusyLabel,
                    Progress: hasProgress ? Math.Clamp(progress, 0, 1) : 0);

            case BoostPhase.Completed:
                return new BoostVisual(
                    motion == MotionLevel.None ? BoostFillMode.None : BoostFillMode.Complete,
                    ShowRocket: full && !cancelled,
                    RocketLeaving: full && !cancelled,
                    ShowCheck: motion != MotionLevel.None,
                    Shake: false,
                    ShowCancel: false,
                    Label: ResultLabel,
                    CompactLabel: ResultLabel,
                    Progress: 1);

            case BoostPhase.Failed:
                return new BoostVisual(
                    BoostFillMode.None,
                    ShowRocket: false,
                    RocketLeaving: false,
                    ShowCheck: false,
                    Shake: full,
                    ShowCancel: false,
                    Label: ErrorLabel,
                    CompactLabel: ErrorCompactLabel,
                    Progress: 0);

            default:
                return new BoostVisual(
                    BoostFillMode.None,
                    ShowRocket: false,
                    RocketLeaving: false,
                    ShowCheck: false,
                    Shake: false,
                    ShowCancel: false,
                    Label: cancelled ? CancelledLabel : IdleLabel,
                    CompactLabel: cancelled ? CancelledLabel : IdleLabel,
                    Progress: 0);
        }
    }
}
