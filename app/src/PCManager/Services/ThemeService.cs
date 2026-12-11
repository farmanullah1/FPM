// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using Microsoft.Win32;
using PCManager.Controls;
using PCManager.Core.Models;
using PCManager.Core.Theme;
using PCManager.ViewModels;

namespace PCManager.Services;

/// <summary>
/// Swaps the theme resource dictionary at index 0 of the application resources.
/// Light.xaml and Dark.xaml define the same brush keys, so every control binds through
/// DynamicResource and updates instantly.
/// </summary>
public sealed class ThemeService : IThemeService
{
    /// <summary>Raised after a theme swap; true when the dark dictionary is active.</summary>
    public static event Action<bool>? ThemeApplied;

    /// <summary>Raised on a Windows app-mode change; the composition root forwards it to the service.</summary>
    public static event Action? SystemThemeChanged;

    private static readonly Uri LightTheme = new("Styles/Themes/Light.xaml", UriKind.Relative);
    private static readonly Uri DarkTheme = new("Styles/Themes/Dark.xaml", UriKind.Relative);
    private static readonly Uri HighContrastTheme = new("Styles/Themes/HighContrast.xaml", UriKind.Relative);

    private static bool _watchingSystem;

    /// <summary>
    /// v8.2 V8-00b: a dev capture can force a theme without writing settings. Null in every normal
    /// run, so this never changes the owner's theme choice.
    /// </summary>
    public static ThemeOption? Override { get; set; }

    /// <summary>V8-21b dev capture: force the high-contrast palette without changing Windows.</summary>
    public static bool HighContrastOverride { get; set; }

    public ThemeOption Current { get; private set; } = ThemeOption.System;

    public void Apply(ThemeOption option)
    {
        option = Override ?? option;
        Current = option;

        bool highContrast = HighContrastOverride || SystemParameters.HighContrast;
        bool dark = highContrast
            ? false
            : ThemeResolution.IsDark(option, IsSystemDark());

        var dictionary = new ResourceDictionary
        {
            Source = highContrast ? HighContrastTheme : dark ? DarkTheme : LightTheme,
        };
        var merged = Application.Current.Resources.MergedDictionaries;

        if (merged.Count == 0)
        {
            merged.Add(dictionary);
        }
        else
        {
            merged[0] = dictionary;
        }

        // Icon3D bakes the palette into its frozen drawings, so it has to rebuild.
        Icon3D.NotifyThemeChanged();

        // Windows drawing the frame (rounded corners, dark system menu) must follow the app theme.
        ThemeApplied?.Invoke(dark && !highContrast);
    }

    public void ApplyDensity(UiDensity density)
    {
        if (Application.Current?.Resources is not ResourceDictionary res)
        {
            return;
        }

        bool compact = density == UiDensity.Compact;
        res["Card.Padding"] = compact ? new Thickness(12) : new Thickness(16);
        res["Row.Padding"] = compact ? new Thickness(8, 4, 8, 4) : new Thickness(12, 8, 12, 8);
        res["Row.Margin"] = compact ? new Thickness(0, 0, 0, 4) : new Thickness(0, 0, 0, 8);
        res["Row.MinHeight"] = compact ? 38.0 : 48.0;
        res["Row.MinHeightTwoLine"] = compact ? 46.0 : 56.0;
        res["Page.Margin"] = compact ? new Thickness(16) : new Thickness(24);
    }

    /// <summary>
    /// SH-03 live follow: a system app-mode change re-resolves only when the choice is System, so an
    /// explicit Light/Dark pick is never overridden. Re-applying re-raises <see cref="ThemeApplied"/>,
    /// which updates every DWM frame and the tray icon.
    /// </summary>
    public void RefreshFromSystem()
    {
        if (!SystemParameters.HighContrast &&
            !ThemeResolution.FollowsSystem(Current, Override))
        {
            return;
        }

        Apply(Current);
    }

    /// <summary>
    /// Windows raises a user-preference change for the app mode. Subscribed once, lazily, so a
    /// toolbar-only instance follows too.
    /// </summary>
    public static void StartWatchingSystemPreference()
    {
        if (_watchingSystem)
        {
            return;
        }

        _watchingSystem = true;
        SystemEvents.UserPreferenceChanged += (_, _) => SystemThemeChanged?.Invoke();
    }

    /// <summary>
    /// A window received WM_SETTINGCHANGE; raise the same follow path the SystemEvents hook uses.
    /// Public because the window base class lives outside this assembly's DI graph.
    /// </summary>
    public static void NotifySystemThemeChanged() => SystemThemeChanged?.Invoke();

    /// <summary>Windows stores the app theme under Personalize\AppsUseLightTheme (0 = dark).</summary>
    internal static bool IsSystemDark()
    {
        try
        {
            object? value = Registry.GetValue(
                @"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "AppsUseLightTheme",
                1);

            return value is int light && light == 0;
        }
        catch (Exception)
        {
            return false;
        }
    }
}
