// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace PCManager.ViewModels;

/// <summary>Reads the icon Windows associates with an executable; returns null when none exists.</summary>
public static class AppIconLoader
{
    public static ImageSource? Load(string? displayIcon)
    {
        string? path = ResolveExecutable(displayIcon);

        if (path is null)
        {
            return null;
        }

        try
        {
            using System.Drawing.Icon? icon = System.Drawing.Icon.ExtractAssociatedIcon(path);

            return icon is null
                ? null
                : Imaging.CreateBitmapSourceFromHIcon(
                    icon.Handle,
                    Int32Rect.Empty,
                    BitmapSizeOptions.FromEmptyOptions());
        }
        catch (Exception)
        {
            // A malformed icon must not fail the details sheet.
            return null;
        }
    }

    /// <summary>
    /// DisplayIcon is often <c>"C:\path\app.exe",0</c>. Strip quotes/index and verify the file
    /// before handing it to the signature reader or icon extractor.
    /// </summary>
    public static string? ResolveExecutable(string? displayIcon)
    {
        if (string.IsNullOrWhiteSpace(displayIcon))
        {
            return null;
        }

        string text = displayIcon.Trim().Trim('"');
        int comma = text.LastIndexOf(',');

        if (comma > 0 && int.TryParse(text[(comma + 1)..].Trim(), out _))
        {
            text = text[..comma].Trim().Trim('"');
        }

        return File.Exists(text) ? text : null;
    }
}
