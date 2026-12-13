// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// A download engine that keeps dying must not become an invisible respawn loop, and one that ran
/// fine for a minute must not carry yesterday's crashes into today's schedule.
/// </summary>
public sealed class SidecarRestartPolicyTests
{
    [Fact]
    public void TheScheduleDoublesUpToTheCeiling()
    {
        TimeSpan[] expected =
        [
            TimeSpan.FromSeconds(1),
            TimeSpan.FromSeconds(2),
            TimeSpan.FromSeconds(4),
            TimeSpan.FromSeconds(8),
            TimeSpan.FromSeconds(16),
            TimeSpan.FromSeconds(30),
            TimeSpan.FromSeconds(30),
        ];

        for (int attempt = 1; attempt <= expected.Length; attempt++)
        {
            Assert.Equal(expected[attempt - 1], SidecarRestartPolicy.DelayFor(attempt));
        }
    }

    [Theory]
    [InlineData(0)]
    [InlineData(-3)]
    public void AnAttemptBelowOneStillWaitsTheFirstDelay(int attempt)
    {
        Assert.Equal(SidecarRestartPolicy.InitialDelay, SidecarRestartPolicy.DelayFor(attempt));
    }

    [Fact]
    public void TheCeilingIsTheLongestWaitEverChosen()
    {
        for (int attempt = 1; attempt <= 40; attempt++)
        {
            Assert.True(SidecarRestartPolicy.DelayFor(attempt) <= SidecarRestartPolicy.MaximumDelay);
        }
    }

    [Fact]
    public void EveryRestartIsCountedAndTheDelaysFollowTheSchedule()
    {
        var policy = new SidecarRestartPolicy();

        Assert.Equal(0, policy.Attempts);

        for (int attempt = 1; attempt <= SidecarRestartPolicy.MaximumAttempts; attempt++)
        {
            Assert.True(policy.CanRestart, $"attempt {attempt} should be allowed");
            Assert.Equal(SidecarRestartPolicy.DelayFor(attempt), policy.NextDelay());
            Assert.Equal(attempt, policy.Attempts);
        }
    }

    [Fact]
    public void ThePolicyGivesUpInsteadOfRespawnLooping()
    {
        var policy = new SidecarRestartPolicy();

        for (int attempt = 1; attempt <= SidecarRestartPolicy.MaximumAttempts; attempt++)
        {
            Assert.NotNull(policy.NextDelay());
        }

        Assert.False(policy.CanRestart);
        Assert.Null(policy.NextDelay());
        Assert.Equal(SidecarRestartPolicy.MaximumAttempts, policy.Attempts);
    }

    [Fact]
    public void ARunThatStayedUpIsForgiven()
    {
        var policy = new SidecarRestartPolicy();

        for (int attempt = 1; attempt <= 3; attempt++)
        {
            policy.NextDelay();
        }

        policy.Reset();

        Assert.Equal(0, policy.Attempts);
        Assert.True(policy.CanRestart);
        Assert.Equal(SidecarRestartPolicy.InitialDelay, policy.NextDelay());
    }

    [Theory]
    [InlineData(59, false)]
    [InlineData(60, true)]
    [InlineData(3600, true)]
    public void OnlyAMinuteOfUptimeCountsAsHealthy(int seconds, bool healthy)
    {
        Assert.Equal(healthy, SidecarRestartPolicy.IsHealthy(TimeSpan.FromSeconds(seconds)));
    }
}
