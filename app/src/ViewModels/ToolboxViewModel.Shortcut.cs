// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Input;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

public sealed partial class ToolboxViewModel
{
    /// <summary>Called by the view when the shortcut box receives a key chord.</summary>
    public void RecordShortcut(ModifierKeys modifiers, Key key)
    {
        if (key is Key.LeftCtrl or Key.RightCtrl or Key.LeftAlt or Key.RightAlt or
            Key.LeftShift or Key.RightShift or Key.LWin or Key.RWin or Key.None)
        {
            ShortcutStatus = "Finish the shortcut with a non-modifier key.";
            return;
        }

        var parts = new List<string>();
        if (modifiers.HasFlag(ModifierKeys.Control)) parts.Add("Ctrl");
        if (modifiers.HasFlag(ModifierKeys.Alt)) parts.Add("Alt");
        if (modifiers.HasFlag(ModifierKeys.Shift)) parts.Add("Shift");
        if (modifiers.HasFlag(ModifierKeys.Windows)) parts.Add("Win");
        parts.Add(key.ToString());
        string candidate = string.Join("+", parts);

        if (!AiShortcut.TryValidate(candidate, out string error))
        {
            ShortcutStatus = error;
            return;
        }

        CircleToActShortcut = candidate;
        ShortcutStatus = $"{candidate} recorded. It is a preference; Windows registration follows in the later hotkey card.";
    }
}