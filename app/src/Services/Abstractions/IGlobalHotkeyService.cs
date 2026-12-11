// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Input;

namespace PCManager.Services.Abstractions;

/// <summary>What the system-wide shortcut is doing right now.</summary>
public enum HotkeyStatus
{
    /// <summary>The user turned the shortcut off in Settings.</summary>
    Disabled,

    /// <summary>Windows accepted the chord for FPM's window.</summary>
    Registered,

    /// <summary>The chord could not be registered (another app holds it) or no window exists yet.</summary>
    Unavailable,
}

/// <summary>
/// V8-21c9: one system-wide shortcut, registered on the shell window's HWND. Registration is a
/// Win32 call, so the seam is injectable and the state machine can be tested without a desktop.
/// </summary>
public interface IGlobalHotkeyService
{
    HotkeyStatus Status { get; }

    /// <summary>Short, honest status for Settings; never claims the shortcut works when it does not.</summary>
    string StatusText { get; }

    /// <summary>Raised on the UI thread when the user presses the registered chord.</summary>
    event EventHandler? Invoked;

    /// <summary>Binds the service to the window that receives WM_HOTKEY, then applies the current setting.</summary>
    void Attach(IntPtr windowHandle);

    /// <summary>Applies the Settings toggle immediately; no restart is needed.</summary>
    void SetEnabled(bool enabled);

    /// <summary>Unregisters the chord; called when the shell closes.</summary>
    void Detach();
}

/// <summary>The single Win32 call the hotkey service needs, split out so tests never touch the OS.</summary>
public interface IHotkeyRegistration
{
    bool Register(IntPtr windowHandle, int id, HotkeyChord chord);

    void Unregister(IntPtr windowHandle, int id);
}
