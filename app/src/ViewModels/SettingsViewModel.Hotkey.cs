// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// V8-21c9: the system-wide shortcut toggle. The service is shared with the shell, so switching it
/// here registers or releases the chord immediately and no restart is needed.
/// </summary>
public sealed partial class SettingsViewModel
{
    private readonly IGlobalHotkeyService? _hotkeys;

    /// <summary>Off only when the user turns it off; a chord held by another app stays on but honest.</summary>
    public bool GlobalHotkeyEnabled
    {
        get => _settings.Current.GlobalHotkeyEnabled;
        set
        {
            if (_settings.Current.GlobalHotkeyEnabled == value)
            {
                return;
            }

            _settings.Current.GlobalHotkeyEnabled = value;
            _settings.Save();
            _hotkeys?.SetEnabled(value);
            OnPropertyChanged();
            OnPropertyChanged(nameof(HotkeyStatusText));
            StatusMessage = value
                ? "Ctrl+Alt+Shift+H opens Health check from any app."
                : "The global shortcut is off.";
        }
    }

    /// <summary>Reads the live registration state so a taken chord is never shown as working.</summary>
    public string HotkeyStatusText => _hotkeys?.StatusText
        ?? "Unavailable. The shortcut starts with the main window.";
}
