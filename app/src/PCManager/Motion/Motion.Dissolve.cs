// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Media.Animation;

namespace PCManager.Motion;

/// <summary>
/// Attached switch for §7.3's "rows dissolve as they finish": when the bound flag becomes true,
/// the row fades out through the shared motion policy, so reduced motion keeps only the fade and
/// an animation-off environment applies the final state instantly.
/// </summary>
public static partial class Motion
{
    public static readonly DependencyProperty DissolveProperty = DependencyProperty.RegisterAttached(
        "Dissolve",
        typeof(bool),
        typeof(Motion),
        new PropertyMetadata(false, OnDissolveChanged));

    public static void SetDissolve(DependencyObject element, bool value) =>
        element.SetValue(DissolveProperty, value);

    public static bool GetDissolve(DependencyObject element) =>
        (bool)element.GetValue(DissolveProperty);

    private static void OnDissolveChanged(DependencyObject element, DependencyPropertyChangedEventArgs args)
    {
        if (element is not UIElement visual)
        {
            return;
        }

        if (args.NewValue is true)
        {
            FadeOut(visual, TimeSpan.FromMilliseconds(180));
            return;
        }

        // A recycled row must start visible again rather than inherit the previous fade's end state.
        visual.BeginAnimation(UIElement.OpacityProperty, null);
        visual.Opacity = 1;
    }
}
