// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Theme;

/// <summary>
/// WHICH PALETTE IS ACTIVE (v8.2 SH-03, §4).
///
/// The rule is deliberately pure so the live follow can be tested without touching the registry:
/// System follows Windows, an explicit Light/Dark choice wins, and a --dev capture override is the
/// only thing that may replace the user's choice (and never persists).
/// </summary>
public static class ThemeResolution
{
    public static bool FollowsSystem(ThemeOption current, ThemeOption? devOverride)
        => devOverride is null && current is ThemeOption.System or ThemeOption.Default;

    public static bool IsDark(ThemeOption option, bool systemDark, ThemeOption? devOverride = null)
    {
        ThemeOption effective = devOverride ?? option;

        return effective switch
        {
            ThemeOption.Dark => true,
            ThemeOption.Light => false,
            _ => systemDark
        };
    }
}
