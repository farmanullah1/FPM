namespace PCManager.Core.Windows;

/// <summary>Opens the §7.6 feature windows and keeps one live instance per key.</summary>
public interface IFeatureWindowService
{
    void Show(string key);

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
}
