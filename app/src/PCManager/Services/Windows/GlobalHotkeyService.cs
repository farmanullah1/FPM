// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using System.Windows.Interop;
using PCManager.Core.Input;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Windows;

/// <summary>
/// V8-21c9: registers Ctrl+Alt+Shift+H as a system-wide shortcut on the shell window, so the Health
/// check window opens even when FPM is hidden in the tray. Windows allows exactly one owner per
/// chord; when another app already holds it, the service reports that instead of pretending.
/// </summary>
public sealed class GlobalHotkeyService : IGlobalHotkeyService
{
    private const int WmHotkey = 0x0312;
    private const uint ModNoRepeat = 0x4000;
    private const int HotkeyId = 0x464D;

    private readonly IAppLogger _logger;
    private readonly IHotkeyRegistration _registration;
    private readonly HotkeyChord _chord = GlobalHotkeys.HealthCheck;

    private IntPtr _window;
    private HwndSource? _source;
    private bool _enabled;
    private bool _registered;

    public GlobalHotkeyService(IAppLogger logger, IHotkeyRegistration? registration = null)
    {
        _logger = logger;
        _registration = registration ?? new NativeHotkeyRegistration();
    }

    public HotkeyStatus Status { get; private set; } = HotkeyStatus.Disabled;

    public string StatusText => Status switch
    {
        HotkeyStatus.Registered => $"On. {_chord.Display} opens Health check from any app.",
        HotkeyStatus.Unavailable when _window == IntPtr.Zero =>
            "Unavailable. The shortcut starts with the main window.",
        HotkeyStatus.Unavailable =>
            $"Unavailable. Another app already uses {_chord.Display}.",
        _ => "Off. The shortcut is not registered.",
    };

    public event EventHandler? Invoked;

    public void Attach(IntPtr windowHandle)
    {
        if (_window == windowHandle && _source is not null)
        {
            Apply();
            return;
        }

        Detach();
        _window = windowHandle;

        if (windowHandle == IntPtr.Zero)
        {
            Apply();
            return;
        }

        _source = HwndSource.FromHwnd(windowHandle);
        _source?.AddHook(OnWindowMessage);
        Apply();
    }

    public void SetEnabled(bool enabled)
    {
        _enabled = enabled;
        Apply();
    }

    public void Detach()
    {
        Unregister();

        if (_source is not null)
        {
            _source.RemoveHook(OnWindowMessage);
            _source = null;
        }

        _window = IntPtr.Zero;
    }

    private void Apply()
    {
        if (!_enabled)
        {
            Unregister();
            Status = HotkeyStatus.Disabled;
            _logger.Info("Global hotkey is off in Settings.");
            return;
        }

        if (_window == IntPtr.Zero)
        {
            Unregister();
            Status = HotkeyStatus.Unavailable;
            return;
        }

        if (_registered)
        {
            Status = HotkeyStatus.Registered;
            return;
        }

        if (_registration.Register(_window, HotkeyId, _chord))
        {
            _registered = true;
            Status = HotkeyStatus.Registered;
            _logger.Info($"Global hotkey {_chord.Display} registered for the Health check window.");
            return;
        }

        Status = HotkeyStatus.Unavailable;
        _logger.Info(
            $"Global hotkey {_chord.Display} could not be registered; another app may already use it.");
    }

    private void Unregister()
    {
        if (!_registered || _window == IntPtr.Zero)
        {
            _registered = false;
            return;
        }

        _registration.Unregister(_window, HotkeyId);
        _registered = false;
    }

    private IntPtr OnWindowMessage(
        IntPtr hwnd,
        int message,
        IntPtr wParam,
        IntPtr lParam,
        ref bool handled)
    {
        if (message != WmHotkey || wParam.ToInt32() != HotkeyId)
        {
            return IntPtr.Zero;
        }

        handled = true;
        Invoked?.Invoke(this, EventArgs.Empty);
        return IntPtr.Zero;
    }

    /// <summary>The real Win32 calls; MOD_NOREPEAT stops a held chord from firing repeatedly.</summary>
    private sealed class NativeHotkeyRegistration : IHotkeyRegistration
    {
        public bool Register(IntPtr windowHandle, int id, HotkeyChord chord) =>
            RegisterHotKey(windowHandle, id, chord.Modifiers | ModNoRepeat, chord.VirtualKey);

        public void Unregister(IntPtr windowHandle, int id) =>
            UnregisterHotKey(windowHandle, id);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool UnregisterHotKey(IntPtr hWnd, int id);
    }
}
