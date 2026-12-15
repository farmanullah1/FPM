// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>Shared Boost state machine (U7/W5): every Boost surface renders the same phases.</summary>
public enum BoostPhase
{
    Idle,
    Measuring,
    Working,
    Completed,
    Failed,
}

/// <summary>What started a Boost run.</summary>
public enum BoostTrigger
{
    /// <summary>The user pressed Boost: trim, then release temporary files when consent allows.</summary>
    Manual,

    /// <summary>Smart Boost fired automatically: trim only, never delete files unattended.</summary>
    Automatic,
}

/// <summary>
/// The one confirmation rule for temporary files: an explicit Boost press may release them, an
/// automatic Smart Boost never does, and the §4 consent setting decides whether the press does.
/// </summary>
public static class BoostPolicy
{
    public static bool AllowsTempCleanup(BoostTrigger trigger, bool allowTempCleanup) =>
        trigger == BoostTrigger.Manual && allowTempCleanup;

    public static bool IsBusy(BoostPhase phase) => phase is BoostPhase.Measuring or BoostPhase.Working;
}
