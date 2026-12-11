// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Input;

/// <summary>
/// V8-21c9: one system-wide shortcut chord. The Windows registration lives in the app layer; this
/// type only carries the chord so its spelling and the shipped shortcuts can be tested without a
/// desktop session.
/// </summary>
public readonly record struct HotkeyChord(uint Modifiers, uint VirtualKey)
{
    public const uint ModAlt = 0x0001;
    public const uint ModControl = 0x0002;
    public const uint ModShift = 0x0004;
    public const uint ModWin = 0x0008;

    /// <summary>Human spelling in the order Windows itself shows modifiers, e.g. "Ctrl+Alt+Shift+H".</summary>
    public string Display => Format(Modifiers, VirtualKey);

    public static string Format(uint modifiers, uint virtualKey)
    {
        var parts = new List<string>(5);
        if ((modifiers & ModControl) != 0)
        {
            parts.Add("Ctrl");
        }

        if ((modifiers & ModAlt) != 0)
        {
            parts.Add("Alt");
        }

        if ((modifiers & ModShift) != 0)
        {
            parts.Add("Shift");
        }

        if ((modifiers & ModWin) != 0)
        {
            parts.Add("Win");
        }

        parts.Add(KeyName(virtualKey));
        return string.Join("+", parts);
    }

    /// <summary>A–Z and 0–9 spell themselves; anything else stays honest about its virtual-key code.</summary>
    public static string KeyName(uint virtualKey) => virtualKey switch
    {
        >= 0x41 and <= 0x5A => ((char)virtualKey).ToString(),
        >= 0x30 and <= 0x39 => ((char)virtualKey).ToString(),
        _ => $"0x{virtualKey:X2}",
    };
}

/// <summary>The shortcuts FPM registers system-wide.</summary>
public static class GlobalHotkeys
{
    /// <summary>V8-06b ruling: Ctrl+Alt+Shift+H opens the Health check window.</summary>
    public static HotkeyChord HealthCheck { get; } = new(
        HotkeyChord.ModControl | HotkeyChord.ModAlt | HotkeyChord.ModShift,
        0x48);
}
