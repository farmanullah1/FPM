// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Navigation;

/// <summary>One global keyboard shortcut entry displayed in the shortcuts overlay.</summary>
public sealed record KeyboardShortcutSpec(string Keys, string Description);

/// <summary>Typed catalog of real keyboard shortcuts supported by the main window (V8-21c5).</summary>
public static class KeyboardShortcutsCatalog
{
    public static IReadOnlyList<KeyboardShortcutSpec> Items { get; } =
    [
        new("Ctrl + K", "Open the command palette"),
        new("Ctrl + /", "Show keyboard shortcuts"),
        new("Ctrl + 1..7", "Switch between primary pages (Debloat when enabled)"),
        new("Ctrl + ,", "Open Settings"),
        new("Alt + Left / Right", "Navigate back or forward"),
        new("F1", "Open contextual help for the current page"),
        new("F5", "Refresh the current page"),
        new("Esc", "Close the active overlay, help sheet, notification centre, or undo toast")
    ];
}
