// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.IO;
using System.Windows;
using System.Windows.Data;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using PCManager.Localization;

namespace PCManager.Converters;

/// <summary>V8-21b: display title of a rail item, with the resx fallback for untranslated keys.</summary>
public sealed class LocalizedTitleConverter : IValueConverter
{
    public object? Convert(object? value, Type targetType, object? parameter, CultureInfo culture)
        => value is string key ? AppLocalization.Get(key) : value;

    public object ConvertBack(object? value, Type targetType, object? parameter, CultureInfo culture)
        => throw new NotSupportedException();
}

/// <summary>
/// V8-21c1: the undo toast is composed in the view model, so the shell localizes its known
/// startup message at the display boundary. Other fallback copy is returned unchanged.
/// </summary>
public sealed class ToastMessageConverter : IValueConverter
{
    private const string StartSuffix = " will start with Windows.";
    private const string NoStartSuffix = " will not start with Windows.";

    public object? Convert(object? value, Type targetType, object? parameter, CultureInfo culture)
    {
        if (!AppLocalization.Current.RightToLeft || value is not string message)
        {
            return value;
        }

        string language = AppLocalization.Current.Language;
        if (message.EndsWith(StartSuffix, StringComparison.Ordinal))
        {
            return AppLocalization.Get("ToastStart", language)
                .Replace("{0}", message[..^StartSuffix.Length]);
        }

        if (message.EndsWith(NoStartSuffix, StringComparison.Ordinal))
        {
            return AppLocalization.Get("ToastNoStart", language)
                .Replace("{0}", message[..^NoStartSuffix.Length]);
        }

        return value;
    }

    public object ConvertBack(object? value, Type targetType, object? parameter, CultureInfo culture)
        => throw new NotSupportedException();
}

/// <summary>Maps "healthy" to the success/warning brush (used by the protection banner).</summary>
public sealed class HealthyToBrushConverter : IValueConverter
{
    public object? Convert(object? value, Type targetType, object? parameter, CultureInfo culture)
    {
        bool healthy = value is true;
        return Application.Current.TryFindResource(healthy ? "App.Success" : "App.Warning") as Brush ?? Brushes.Gray;
    }

    public object ConvertBack(object? value, Type targetType, object? parameter, CultureInfo culture)
        => throw new NotSupportedException();
}

/// <summary>Inverted BooleanToVisibility converter.</summary>
public sealed class InverseBooleanToVisibilityConverter : IValueConverter
{
    public object Convert(object? value, Type targetType, object? parameter, CultureInfo culture)
    {
        bool b = value is true;
        return b ? Visibility.Collapsed : Visibility.Visible;
    }

    public object ConvertBack(object? value, Type targetType, object? parameter, CultureInfo culture)
        => throw new NotSupportedException();
}

/// <summary>Loads a 48 px local thumbnail without locking the source file (ST-05).</summary>
public sealed class LocalThumbnailConverter : IMultiValueConverter
{
    public object? Convert(object[] values, Type targetType, object parameter, CultureInfo culture)
    {
        if (values.Length < 2 || values[0] is not string path || values[1] is not true)
        {
            return null;
        }

        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return null;
        }

        try
        {
            var bmp = new BitmapImage();
            bmp.BeginInit();
            bmp.CacheOption = BitmapCacheOption.OnLoad;
            bmp.DecodePixelWidth = 48;
            bmp.UriSource = new Uri(path, UriKind.Absolute);
            bmp.EndInit();
            bmp.Freeze();
            return bmp;
        }
        catch
        {
            return null;
        }
    }

    public object[] ConvertBack(object value, Type[] targetTypes, object parameter, CultureInfo culture)
        => throw new NotSupportedException();
}
