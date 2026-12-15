// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Downloads;

/// <summary>
/// How often FPM restarts the download engine after it stops on its own, and when the counter is
/// forgiven. Kept as a value type with no clock and no process in it, so the schedule can be tested
/// exactly as it will run (`app/tests/PCManager.Tests/SidecarRestartPolicyTests.cs`).
/// </summary>
public sealed class SidecarRestartPolicy
{
    /// <summary>The first wait, doubling on every further attempt.</summary>
    public static readonly TimeSpan InitialDelay = TimeSpan.FromSeconds(1);

    /// <summary>The longest wait between two attempts; a slower retry looks like a hang.</summary>
    public static readonly TimeSpan MaximumDelay = TimeSpan.FromSeconds(30);

    /// <summary>How long the engine must stay up before its crashes stop counting.</summary>
    public static readonly TimeSpan HealthyUptime = TimeSpan.FromSeconds(60);

    /// <summary>How many attempts in a row are made before FPM stops and tells the user.</summary>
    public const int MaximumAttempts = 5;

    private int _attempt;

    /// <summary>How many restarts have been scheduled since the last healthy run or manual start.</summary>
    public int Attempts => _attempt;

    /// <summary>
    /// The wait before attempt <paramref name="attempt"/> (1-based): 1 s, 2 s, 4 s, 8 s, 16 s, then
    /// 30 s. A value below 1 is treated as 1, so the schedule is never empty.
    /// </summary>
    public static TimeSpan DelayFor(int attempt)
    {
        int step = Math.Max(1, attempt);
        double seconds = InitialDelay.TotalSeconds * Math.Pow(2, step - 1);
        return seconds >= MaximumDelay.TotalSeconds ? MaximumDelay : TimeSpan.FromSeconds(seconds);
    }

    /// <summary>
    /// True while another restart is allowed. Once <see cref="MaximumAttempts"/> is reached the
    /// engine is left stopped and the user is told, instead of a silent loop that keeps respawning a
    /// binary that cannot start.
    /// </summary>
    public bool CanRestart => _attempt < MaximumAttempts;

    /// <summary>
    /// Records that the engine stopped on its own and returns the wait before the next start, or
    /// <c>null</c> when the policy has given up.
    /// </summary>
    public TimeSpan? NextDelay()
    {
        if (!CanRestart)
        {
            return null;
        }

        _attempt++;
        return DelayFor(_attempt);
    }

    /// <summary>
    /// Forgets the crash history: called when the engine has run for <see cref="HealthyUptime"/>, or
    /// when the user starts it by hand.
    /// </summary>
    public void Reset() => _attempt = 0;

    /// <summary>
    /// True when a run of <paramref name="uptime"/> is long enough to count as healthy, so the next
    /// crash starts the schedule over instead of carrying old failures into a working engine.
    /// </summary>
    public static bool IsHealthy(TimeSpan uptime) => uptime >= HealthyUptime;
}
