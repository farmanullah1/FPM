// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-05 §7.2: state → visual mapping, reduced motion and the cancel path.</summary>
public sealed class BoostVisualPolicyTests
{
    [Fact]
    public void Idle_is_a_plain_boost_button()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Idle, double.NaN, MotionLevel.Full);

        Assert.Equal(BoostFillMode.None, visual.Fill);
        Assert.Equal("Boost", visual.Label);
        Assert.False(visual.ShowRocket);
        Assert.False(visual.ShowCheck);
        Assert.False(visual.IsBusy);
    }

    [Fact]
    public void Busy_without_a_denominator_shimmers_and_offers_cancel()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Working, double.NaN, MotionLevel.Full);

        Assert.Equal(BoostFillMode.Indeterminate, visual.Fill);
        Assert.True(visual.IsBusy);
        Assert.True(visual.ShowRocket);
        Assert.True(visual.ShowCancel);
        Assert.Equal("Optimizing…", visual.Label);
    }

    [Fact]
    public void Busy_with_a_denominator_fills_to_the_real_fraction()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Working, 1.7, MotionLevel.Full);

        Assert.Equal(BoostFillMode.Determinate, visual.Fill);
        Assert.Equal(1, visual.Progress);
    }

    [Fact]
    public void Completed_shows_the_check_and_the_leaving_rocket()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Completed, double.NaN, MotionLevel.Full);

        Assert.Equal(BoostFillMode.Complete, visual.Fill);
        Assert.True(visual.RocketLeaving);
        Assert.True(visual.ShowCheck);
        Assert.Equal("Boosted", visual.Label);
        Assert.False(visual.IsBusy);
    }

    [Fact]
    public void Cancelled_result_lands_instead_of_flying_out()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Completed, double.NaN, MotionLevel.Full, cancelled: true);

        Assert.False(visual.ShowRocket);
        Assert.False(visual.RocketLeaving);
        Assert.True(visual.ShowCheck);
    }

    [Fact]
    public void Failure_shakes_and_names_the_state()
    {
        BoostVisual visual = BoostVisualPolicy.For(BoostPhase.Failed, double.NaN, MotionLevel.Full);

        Assert.True(visual.Shake);
        Assert.Equal("Couldn't boost — see details", visual.Label);
        Assert.Equal(BoostFillMode.None, visual.Fill);
    }

    [Fact]
    public void Reduced_motion_keeps_fill_and_check_but_drops_rocket_and_shake()
    {
        BoostVisual busy = BoostVisualPolicy.For(BoostPhase.Working, double.NaN, MotionLevel.Reduced);
        BoostVisual done = BoostVisualPolicy.For(BoostPhase.Completed, double.NaN, MotionLevel.Reduced);
        BoostVisual failed = BoostVisualPolicy.For(BoostPhase.Failed, double.NaN, MotionLevel.Reduced);

        Assert.False(busy.ShowRocket);
        Assert.Equal(BoostFillMode.Indeterminate, busy.Fill);
        Assert.True(done.ShowCheck);
        Assert.False(done.RocketLeaving);
        Assert.False(failed.Shake);
    }

    [Fact]
    public void No_motion_reduces_boost_to_a_text_change()
    {
        BoostVisual busy = BoostVisualPolicy.For(BoostPhase.Working, double.NaN, MotionLevel.None);
        BoostVisual done = BoostVisualPolicy.For(BoostPhase.Completed, double.NaN, MotionLevel.None);

        Assert.Equal(BoostFillMode.None, busy.Fill);
        Assert.False(busy.ShowRocket);
        Assert.Equal("Boost", busy.Label);
        Assert.False(done.ShowCheck);
        Assert.Equal("Boosted", done.Label);
    }

    [Fact]
    public void Compact_labels_fit_a_360_button()
    {
        Assert.Equal("Boost failed",
            BoostVisualPolicy.For(BoostPhase.Failed, double.NaN, MotionLevel.Full).CompactLabel);
        Assert.Equal("Optimizing…",
            BoostVisualPolicy.For(BoostPhase.Working, double.NaN, MotionLevel.Full).CompactLabel);
        Assert.Equal("Boost",
            BoostVisualPolicy.For(BoostPhase.Idle, double.NaN, MotionLevel.Full).CompactLabel);
    }

    [Fact]
    public void Settlement_window_is_two_seconds()
    {
        Assert.Equal(TimeSpan.FromSeconds(2), BoostVisualPolicy.SettleDelay);
    }
}
