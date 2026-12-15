// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>One point on the V8-13a memory ring, in control-local pixels.</summary>
public readonly record struct RingPoint(double X, double Y);

/// <summary>
/// Clockwise arc maths for the floating-toolbar ring. Kept out of WPF so the start point,
/// sweep and large-arc choice can be checked without a desktop.
/// </summary>
public static class ToolbarRingGeometry
{
    public const double Size = 44;
    public const double Radius = 18;
    public const double Centre = Size / 2;

    public static RingPoint PointAt(double percent)
    {
        double clamped = Math.Clamp(percent, 0, 100);
        double radians = ((clamped / 100 * 360) - 90) * Math.PI / 180;
        return new RingPoint(
            Centre + (Radius * Math.Cos(radians)),
            Centre + (Radius * Math.Sin(radians)));
    }

    public static bool IsLargeArc(double percent) => Math.Clamp(percent, 0, 100) > 50;
}