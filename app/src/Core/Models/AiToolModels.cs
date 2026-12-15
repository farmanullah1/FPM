// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>O11 category chips used by the AI Tools grid.</summary>
public enum AiToolCategory
{
    Capture,
    Text,
    Convert,
    System,
    Web,
}

/// <summary>How a tool is launched. The view model uses this to choose a real surface.</summary>
public enum AiToolLaunchKind
{
    Screenshot,
    OpenFolder,
    Browser,
    External,
    LocalWindow,
    CircleToAct,
    ClipboardSettings,
}

/// <summary>Cross-checks a recorded Capture & Act shortcut before it is persisted.</summary>
public static class AiShortcut
{
    public const string Default = "Ctrl+Alt+Shift+Y";

    private static readonly HashSet<string> Reserved =
        new(StringComparer.OrdinalIgnoreCase)
        {
            "Ctrl+Shift+A",
            "Ctrl+Alt+Shift+H",
            "Ctrl+Shift+Escape",
            "Alt+F4",
        };

    /// <summary>Returns an explanation when the text is not a usable FPM shortcut.</summary>
    public static bool TryValidate(string? shortcut, out string error)
    {
        error = string.Empty;
        string normalized = (shortcut ?? string.Empty).Trim();

        if (normalized.Length == 0)
        {
            error = "Record at least one modifier and a key.";
            return false;
        }

        if (Reserved.Contains(normalized))
        {
            error = $"{normalized} is reserved by Windows or FPM. Choose another shortcut.";
            return false;
        }

        string[] parts = normalized.Split('+', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        if (parts.Length < 2)
        {
            error = "The shortcut needs a modifier (Ctrl, Alt, Shift or Win) and a key.";
            return false;
        }

        bool hasModifier = parts.Take(parts.Length - 1).Any(part =>
            part.Equals("Ctrl", StringComparison.OrdinalIgnoreCase) ||
            part.Equals("Alt", StringComparison.OrdinalIgnoreCase) ||
            part.Equals("Shift", StringComparison.OrdinalIgnoreCase) ||
            part.Equals("Win", StringComparison.OrdinalIgnoreCase));

        if (!hasModifier)
        {
            error = "Include at least one modifier so the shortcut does not steal normal typing.";
            return false;
        }

        if (parts[^1].Equals("Ctrl", StringComparison.OrdinalIgnoreCase) ||
            parts[^1].Equals("Alt", StringComparison.OrdinalIgnoreCase) ||
            parts[^1].Equals("Shift", StringComparison.OrdinalIgnoreCase) ||
            parts[^1].Equals("Win", StringComparison.OrdinalIgnoreCase))
        {
            error = "Finish the shortcut with a non-modifier key.";
            return false;
        }

        return true;
    }
}

/// <summary>Formatting helpers shared by the color picker surface and its tests.</summary>
public static class ColorFormats
{
    public static string Hex(byte r, byte g, byte b) => $"#{r:X2}{g:X2}{b:X2}";

    public static string Rgb(byte r, byte g, byte b) => $"rgb({r}, {g}, {b})";

    public static string Hsl(byte r, byte g, byte b)
    {
        double red = r / 255d;
        double green = g / 255d;
        double blue = b / 255d;
        double max = Math.Max(red, Math.Max(green, blue));
        double min = Math.Min(red, Math.Min(green, blue));
        double lightness = (max + min) / 2;
        double saturation = max == min ? 0 : lightness > 0.5
            ? (max - min) / (2 - max - min)
            : (max - min) / (max + min);
        double hue;

        if (max == min)
        {
            hue = 0;
        }
        else if (max == red)
        {
            hue = (green - blue) / (max - min) + (green < blue ? 6 : 0);
        }
        else if (max == green)
        {
            hue = (blue - red) / (max - min) + 2;
        }
        else
        {
            hue = (red - green) / (max - min) + 4;
        }

        hue *= 60;
        return $"hsl({Math.Round(hue)}, {Math.Round(saturation * 100)}%, {Math.Round(lightness * 100)}%)";
    }
}