// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;

namespace PCManager.Controls.Tour;

/// <summary>
/// V8-19: marks a visible element as a coach-mark target. The shell discovers the anchor after
/// navigating to the step's page, so a hidden or compact control simply yields no target.
/// </summary>
public static class TourAnchor
{
    public static readonly DependencyProperty KeyProperty = DependencyProperty.RegisterAttached(
        "Key",
        typeof(string),
        typeof(TourAnchor),
        new FrameworkPropertyMetadata(string.Empty));

    public static string GetKey(DependencyObject element) =>
        (string)element.GetValue(KeyProperty);

    public static void SetKey(DependencyObject element, string value) =>
        element.SetValue(KeyProperty, value);
}
