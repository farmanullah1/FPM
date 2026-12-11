// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Windows;

/// <summary>Opens the §7.6 feature windows and keeps one live instance per key.</summary>
public interface IFeatureWindowService
{
    void Show(string key);

    /// <summary>
    /// Opens a window with a request its body understands (V8-06c2 hands the health check's ticked
    /// cards to the Deep cleanup window). An already-open window applies it instead of opening twice.
    /// </summary>
    void Show(string key, object? argument);

    bool IsOpen(string key);

    int OpenCount { get; }

    void CloseAll();
}

/// <summary>
/// Locator so the palette, the tray and a page's Pop-out reach the one service without threading it
/// through every view model. Set once during startup.
/// </summary>
public static class FeatureWindows
{
    public static IFeatureWindowService? Current { get; set; }

    public static void Show(string key)
    {
        if (!string.IsNullOrWhiteSpace(key))
        {
            Current?.Show(key);
        }
    }

    public static void Show(string key, object? argument)
    {
        if (!string.IsNullOrWhiteSpace(key))
        {
            Current?.Show(key, argument);
        }
    }
}
