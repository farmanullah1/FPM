// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;

namespace PCManager.Core.Input;

/// <summary>
/// V9-12: parsing, validation and conflict detection for Audio Guard's rebindable mute/unmute
/// shortcut (default Ctrl+Alt+M). Kept in Core so the rules can be tested without a desktop.
/// </summary>
public static class AudioGuardHotkey
{
    public const string Default = "Ctrl+Alt+M";

    /// <summary>Parses "Ctrl+Alt+M" style text. Requires at least one modifier and an A-Z/0-9 key.</summary>
    public static bool TryParse(string? text, out HotkeyChord chord, out string error)
    {
        chord = default;
        error = string.Empty;

        if (string.IsNullOrWhiteSpace(text))
        {
            error = "Enter a shortcut such as Ctrl+Alt+M.";
            return false;
        }

        uint modifiers = 0;
        uint virtualKey = 0;
        string[] parts = text.Split('+', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);

        if (parts.Length < 2)
        {
            error = "Use at least one modifier (Ctrl, Alt, Shift or Win) plus a letter or number.";
            return false;
        }

        foreach (string part in parts)
        {
            string lower = part.ToLowerInvariant();
            if (lower is "ctrl" or "control")
            {
                modifiers |= HotkeyChord.ModControl;
            }
            else if (lower == "alt")
            {
                modifiers |= HotkeyChord.ModAlt;
            }
            else if (lower == "shift")
            {
                modifiers |= HotkeyChord.ModShift;
            }
            else if (lower is "win" or "windows")
            {
                modifiers |= HotkeyChord.ModWin;
            }
            else if (virtualKey == 0 && TryParseKey(part, out uint key))
            {
                virtualKey = key;
            }
            else
            {
                error = $"'{part}' is not a valid modifier or key.";
                return false;
            }
        }

        if (modifiers == 0 || virtualKey == 0)
        {
            error = "Use at least one modifier (Ctrl, Alt, Shift or Win) plus a letter or number.";
            return false;
        }

        chord = new HotkeyChord(modifiers, virtualKey);
        return true;
    }

    /// <summary>
    /// Checks the shortcut against FPM's other system-wide chords. A conflict names the owner so
    /// the page can explain exactly why the chord was refused.
    /// </summary>
    public static bool TryValidate(
        string? text,
        string? captureShortcut,
        out HotkeyChord chord,
        out string error)
    {
        if (!TryParse(text, out chord, out error))
        {
            return false;
        }

        if (chord == GlobalHotkeys.HealthCheck)
        {
            error = $"{GlobalHotkeys.HealthCheck.Display} is reserved for Health check.";
            return false;
        }

        if (TryParse(captureShortcut, out HotkeyChord capture, out _) && chord == capture)
        {
            error = $"{chord.Display} is already used by Capture & Act.";
            return false;
        }

        return true;
    }

    private static bool TryParseKey(string part, out uint virtualKey)
    {
        virtualKey = 0;

        if (part.StartsWith("0x", StringComparison.OrdinalIgnoreCase) &&
            uint.TryParse(part[2..], NumberStyles.HexNumber, CultureInfo.InvariantCulture, out uint hex) &&
            hex is >= 0x30 and <= 0x5A)
        {
            virtualKey = hex;
            return true;
        }

        if (part.Length != 1)
        {
            return false;
        }

        char upper = char.ToUpperInvariant(part[0]);
        if (upper is >= 'A' and <= 'Z' or >= '0' and <= '9')
        {
            virtualKey = upper;
            return true;
        }

        return false;
    }
}
