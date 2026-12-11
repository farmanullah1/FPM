// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Layout;

/// <summary>The four shell layouts from v8.2 §4, in DIP.</summary>
public enum LayoutMode
{
    /// <summary>360–439: bottom navigation, no rail.</summary>
    Compact,

    /// <summary>440–640: the default window (460×680) lives here.</summary>
    Standard,

    /// <summary>641–959: wider content, same 64 DIP rail (§4).</summary>
    Mid,

    /// <summary>960 and up: 220 DIP sidebar with icon + title + subtitle.</summary>
    Expanded
}

/// <summary>
/// Breakpoints and rail width in one place (v8.2 §4, SH-01/SH-02). The window and the rail read the
/// same numbers, so a resize can never land between two layouts.
/// </summary>
public static class ResponsiveLayout
{
    public const double MinWidth = 360;
    public const double StandardFrom = 440;
    public const double MidFrom = 641;
    public const double ExpandedFrom = 960;

    public const double DefaultWidth = 460;
    public const double DefaultHeight = 680;

    /// <summary>Icon-over-label rail width; labels wrap to two lines inside it.</summary>
    public const double RailWidth = 64;

    /// <summary>Expanded sidebar width (icon, title and subtitle).</summary>
    public const double ExpandedSidebarWidth = 220;

    /// <summary>Compact gets a bottom bar instead of the rail.</summary>
    public const double CompactRailWidth = 0;

    public static LayoutMode ModeFor(double width)
    {
        if (width < StandardFrom)
        {
            return LayoutMode.Compact;
        }

        if (width < MidFrom)
        {
            return LayoutMode.Standard;
        }

        return width < ExpandedFrom ? LayoutMode.Mid : LayoutMode.Expanded;
    }

    public static double RailWidthFor(LayoutMode mode) => mode switch
    {
        LayoutMode.Compact => CompactRailWidth,
        LayoutMode.Expanded => ExpandedSidebarWidth,
        _ => RailWidth
    };

    /// <summary>True when the bottom navigation bar replaces the rail.</summary>
    public static bool UsesBottomBar(LayoutMode mode) => mode == LayoutMode.Compact;
}
