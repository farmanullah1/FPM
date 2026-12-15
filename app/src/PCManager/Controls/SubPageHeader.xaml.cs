// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using PCManager.Core.Windows;

namespace PCManager.Controls;

/// <summary>
/// The in-app half of §7.6: breadcrumb plus the icon · title · subtitle · primary · secondary header,
/// with Pop-out opening the same view (and view model) in a feature window.
/// </summary>
public partial class SubPageHeader : UserControl
{
    public SubPageHeader()
    {
        InitializeComponent();
        // A header with no declared surface must not offer a Pop-out that opens nothing.
        PopOutButton.Visibility = string.IsNullOrWhiteSpace(PopOutKey)
            ? Visibility.Collapsed
            : Visibility.Visible;
    }

    public static readonly DependencyProperty BreadcrumbProperty = Register(nameof(Breadcrumb), string.Empty, OnTextChanged);
    public static readonly DependencyProperty IconKeyProperty = Register(nameof(IconKey), string.Empty, OnIconChanged);
    public static readonly DependencyProperty TitleProperty = Register(nameof(Title), string.Empty, OnTitleChanged);
    public static readonly DependencyProperty SubtitleProperty = Register(nameof(Subtitle), string.Empty, OnSubtitleChanged);
    public static readonly DependencyProperty PrimaryTextProperty = Register(nameof(PrimaryText), string.Empty, OnPrimaryChanged);
    // The two commands are registered with their real type: Register derives the property type from the
    // default value, so a null default would have made them string properties and refused every command
    // (V9-82: that kept the primary and secondary header buttons hidden on every page).
    public static readonly DependencyProperty PrimaryCommandProperty = DependencyProperty.Register(
        nameof(PrimaryCommand), typeof(ICommand), typeof(SubPageHeader), new PropertyMetadata(null, OnPrimaryChanged));
    public static readonly DependencyProperty PrimaryAutomationNameProperty = Register(nameof(PrimaryAutomationName), string.Empty, OnPrimaryChanged);
    public static readonly DependencyProperty SecondaryTextProperty = Register(nameof(SecondaryText), string.Empty, OnSecondaryChanged);
    public static readonly DependencyProperty SecondaryCommandProperty = DependencyProperty.Register(
        nameof(SecondaryCommand), typeof(ICommand), typeof(SubPageHeader), new PropertyMetadata(null, OnSecondaryChanged));
    public static readonly DependencyProperty PopOutKeyProperty = Register(nameof(PopOutKey), string.Empty, OnPopOutKeyChanged);
    public static readonly DependencyProperty BadgeTextProperty = Register(nameof(BadgeText), string.Empty, OnBadgeChanged);

    public string Breadcrumb
    {
        get => (string)GetValue(BreadcrumbProperty);
        set => SetValue(BreadcrumbProperty, value);
    }

    public string IconKey
    {
        get => (string)GetValue(IconKeyProperty);
        set => SetValue(IconKeyProperty, value);
    }

    public string Title
    {
        get => (string)GetValue(TitleProperty);
        set => SetValue(TitleProperty, value);
    }

    public string Subtitle
    {
        get => (string)GetValue(SubtitleProperty);
        set => SetValue(SubtitleProperty, value);
    }

    public string PrimaryText
    {
        get => (string)GetValue(PrimaryTextProperty);
        set => SetValue(PrimaryTextProperty, value);
    }

    public ICommand? PrimaryCommand
    {
        get => (ICommand?)GetValue(PrimaryCommandProperty);
        set => SetValue(PrimaryCommandProperty, value);
    }

    /// <summary>UIA name for the primary button; defaults to "{Title}: {PrimaryText}".</summary>
    public string PrimaryAutomationName
    {
        get => (string)GetValue(PrimaryAutomationNameProperty);
        set => SetValue(PrimaryAutomationNameProperty, value);
    }

    public string SecondaryText
    {
        get => (string)GetValue(SecondaryTextProperty);
        set => SetValue(SecondaryTextProperty, value);
    }

    public ICommand? SecondaryCommand
    {
        get => (ICommand?)GetValue(SecondaryCommandProperty);
        set => SetValue(SecondaryCommandProperty, value);
    }

    /// <summary>The feature surface key this header can Pop out to; empty hides the button.</summary>
    public string PopOutKey
    {
        get => (string)GetValue(PopOutKeyProperty);
        set => SetValue(PopOutKeyProperty, value);
    }

    /// <summary>Optional status badge beside the title, e.g. "Preview" for V8-16.</summary>
    public string BadgeText
    {
        get => (string)GetValue(BadgeTextProperty);
        set => SetValue(BadgeTextProperty, value);
    }

    private static DependencyProperty Register(string name, object? defaultValue, PropertyChangedCallback? changed)
    {
        return DependencyProperty.Register(name, defaultValue?.GetType() ?? typeof(string), typeof(SubPageHeader),
            new PropertyMetadata(defaultValue, changed));
    }

    private static void OnTextChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.BreadcrumbText.Text = e.NewValue as string ?? string.Empty;
        }
    }

    private static void OnIconChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.HeaderIcon.Key = e.NewValue as string ?? string.Empty;
        }
    }

    private static void OnTitleChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.TitleText.Text = e.NewValue as string ?? string.Empty;
            header.UpdatePrimaryName();
        }
    }

    private static void OnSubtitleChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.SubtitleText.Text = e.NewValue as string ?? string.Empty;
            header.SubtitleText.Visibility = string.IsNullOrEmpty(header.SubtitleText.Text)
                ? Visibility.Collapsed
                : Visibility.Visible;
        }
    }

    private static void OnPrimaryChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.PrimaryButton.Visibility = header.PrimaryCommand is null ? Visibility.Collapsed : Visibility.Visible;
            header.UpdatePrimaryName();
        }
    }

    private static void OnSecondaryChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            header.SecondaryButton.Visibility = header.SecondaryCommand is null ? Visibility.Collapsed : Visibility.Visible;
        }
    }

    private static void OnPopOutKeyChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            bool hasKey = !string.IsNullOrWhiteSpace(e.NewValue as string);
            header.PopOutButton.Visibility = hasKey ? Visibility.Visible : Visibility.Collapsed;
        }
    }

    private static void OnBadgeChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is SubPageHeader header)
        {
            string text = e.NewValue as string ?? string.Empty;
            header.BadgeTextBlock.Text = text;
            header.BadgeChip.Visibility = string.IsNullOrWhiteSpace(text)
                ? Visibility.Collapsed
                : Visibility.Visible;
        }
    }

    private void UpdatePrimaryName()
    {
        string name = string.IsNullOrWhiteSpace(PrimaryAutomationName)
            ? $"{Title}: {PrimaryText}"
            : PrimaryAutomationName;
        System.Windows.Automation.AutomationProperties.SetName(PrimaryButton, name.Trim());
    }

    private void PopOut_Click(object sender, RoutedEventArgs e)
    {
        FeatureWindows.Show(PopOutKey);
    }
}
