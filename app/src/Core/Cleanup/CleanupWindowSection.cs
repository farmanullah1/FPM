// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Cleanup;

/// <summary>
/// §7.3/M1: the Deep cleanup window has the cleanup flow and, behind it, the Advanced tab that hosts
/// the Cleanup Center. Routes pass this so the window can open on either section without a second window.
/// </summary>
public enum CleanupWindowSection
{
    Cleanup,
    Advanced,
}
