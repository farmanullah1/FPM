using System.Collections;
using System.Globalization;
using System.Resources;
using System.Windows;

namespace PCManager.Localization;

public sealed record LocalizedStrings(string Language, bool RightToLeft);

/// <summary>
/// U10/V8-21b: every user-visible XAML string resolves through <c>{loc:T Key}</c>.
/// The markup extension returns a DynamicResource, so changing the language refreshes
/// already-open pages without recreating them.
/// </summary>
public static class AppLocalization
{
    private const string ResourcePrefix = "Loc.";
    private static readonly ResourceManager Resources =
        new("PCManager.Properties.Strings", typeof(AppLocalization).Assembly);

    public static LocalizedStrings Current { get; private set; } = new("en", false);

    public static event EventHandler? LanguageChanged;

    public static LocalizedStrings Apply(string? language)
    {
        bool urdu = string.Equals(language, "ur", StringComparison.OrdinalIgnoreCase);
        var culture = urdu
            ? CultureInfo.GetCultureInfo("ur-PK")
            : CultureInfo.GetCultureInfo("en-US");

        CultureInfo.CurrentCulture = culture;
        CultureInfo.CurrentUICulture = culture;
        CultureInfo.DefaultThreadCurrentCulture = culture;
        CultureInfo.DefaultThreadCurrentUICulture = culture;

        Current = new LocalizedStrings(urdu ? "ur" : "en", urdu);
        if (Application.Current is { } application)
        {
            application.Resources["App.TextAlignment"] = Current.RightToLeft
                ? TextAlignment.Right
                : TextAlignment.Left;
        }

        RefreshResources();
        ApplyFlowDirectionToOpenWindows();
        ApplyTextDirectionToOpenWindows();
        LocalizedText.Current.Refresh();
        LanguageChanged?.Invoke(null, EventArgs.Empty);
        return Current;
    }

    public static string Get(string key) =>
        Resources.GetString(key, CultureInfo.CurrentUICulture) ?? key;

    /// <summary>Populates one application resource per neutral resx entry.</summary>
    public static void RefreshResources()
    {
        if (Application.Current is not { } application)
        {
            return;
        }

        ResourceSet? neutral = Resources.GetResourceSet(
            CultureInfo.InvariantCulture, createIfNotExists: true, tryParents: false);

        if (neutral is null)
        {
            return;
        }

        foreach (DictionaryEntry entry in neutral)
        {
            if (entry.Key is not string key)
            {
                continue;
            }

            application.Resources[ResourcePrefix + key] = Get(key);
        }
    }

    /// <summary>WPF windows are top-level, so FlowDirection does not inherit from the shell.</summary>
    public static void ApplyFlowDirection(Window window) =>
        window.FlowDirection = Current.RightToLeft
            ? FlowDirection.RightToLeft
            : FlowDirection.LeftToRight;

    /// <summary>
    /// The neutral resource is English. Keep mirrored RTL layout, but do not let bidi reorder
    /// English fallback words, numbers and punctuation; Unicode still shapes actual Urdu runs.
    /// </summary>
    public static void ApplyTextDirection(FrameworkElement element)
    {
        if (!Current.RightToLeft)
        {
            return;
        }

        if (element.FlowDirection != FlowDirection.LeftToRight)
        {
            element.FlowDirection = FlowDirection.LeftToRight;
        }

        // Keep the mirrored card alignment for copy that has no explicit alignment of its own.
        if (element is System.Windows.Controls.TextBlock text &&
            text.ReadLocalValue(System.Windows.Controls.TextBlock.TextAlignmentProperty) ==
                DependencyProperty.UnsetValue)
        {
            text.TextAlignment = TextAlignment.Right;
        }
    }

    private static void ApplyTextDirectionToOpenWindows()
    {
        if (Application.Current is not { } application)
        {
            return;
        }

        foreach (Window window in application.Windows)
        {
            ApplyTextDirectionToVisualTree(window);
        }
    }

    private static void ApplyTextDirectionToVisualTree(DependencyObject parent)
    {
        int count = System.Windows.Media.VisualTreeHelper.GetChildrenCount(parent);
        for (int index = 0; index < count; index++)
        {
            DependencyObject child = System.Windows.Media.VisualTreeHelper.GetChild(parent, index);
            if (child is System.Windows.Controls.TextBlock or System.Windows.Controls.TextBox)
            {
                ApplyTextDirection((FrameworkElement)child);
            }

            ApplyTextDirectionToVisualTree(child);
        }
    }

    private static void ApplyFlowDirectionToOpenWindows()
    {
        if (Application.Current is not { } application)
        {
            return;
        }

        foreach (Window window in application.Windows)
        {
            ApplyFlowDirection(window);
        }
    }
}
