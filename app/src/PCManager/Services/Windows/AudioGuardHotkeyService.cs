// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using System.Windows.Interop;
using PCManager.Core.Input;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Windows;

/// <summary>
/// V9-12: rebindable system-wide chord that mutes or unmutes Audio Guard. It owns a message-only
/// window, so the chord also works in <c>--background</c> mode with no main window on screen.
/// </summary>
public sealed class AudioGuardHotkeyService : IDisposable
{
    private const int WmHotkey = 0x0312;
    private const uint ModNoRepeat = 0x4000;
    private const int HotkeyId = 0x4650;

    private readonly IAppLogger _logger;
    private readonly IHotkeyRegistration _registration;
    private HwndSource? _source;
    private IntPtr _window;
    private HotkeyChord _chord;
    private bool _hasChord;
    private bool _enabled;
    private bool _registered;
    private bool _disposed;

    public AudioGuardHotkeyService(IAppLogger logger, IHotkeyRegistration? registration = null)
    {
        _logger = logger ?? throw new ArgumentNullException(nameof(logger));
        _registration = registration ?? new NativeHotkeyRegistration();
    }

    public HotkeyStatus Status { get; private set; } = HotkeyStatus.Disabled;

    public string StatusText => Status switch
    {
        HotkeyStatus.Registered => $"On. {_chord.Display} mutes or unmutes Audio Guard from any app.",
        HotkeyStatus.Unavailable =>
            $"Unavailable. Another app already uses {_chord.Display}.",
        _ => "Off. The hotkey is not registered.",
    };

    public event EventHandler? Invoked;

    /// <summary>Applies the saved chord and on/off state; an unavailable chord says so.</summary>
    public void Configure(HotkeyChord chord, bool enabled)
    {
        if (_disposed)
        {
            return;
        }

        if (_hasChord && _chord != chord)
        {
            Unregister();
        }

        _chord = chord;
        _hasChord = true;
        _enabled = enabled;
        Apply();
    }

    private void Apply()
    {
        if (!_enabled)
        {
            Unregister();
            Status = HotkeyStatus.Disabled;
            _logger.Info("Audio Guard hotkey is off.");
            return;
        }

        if (_registered)
        {
            Status = HotkeyStatus.Registered;
            return;
        }

        if (!EnsureWindow())
        {
            Status = HotkeyStatus.Unavailable;
            return;
        }

        if (_registration.Register(_window, HotkeyId, _chord))
        {
            _registered = true;
            Status = HotkeyStatus.Registered;
            _logger.Info($"Audio Guard hotkey {_chord.Display} registered.");
            return;
        }

        Status = HotkeyStatus.Unavailable;
        _logger.Info(
            $"Audio Guard hotkey {_chord.Display} could not be registered; another app may already use it.");
    }

    private bool EnsureWindow()
    {
        if (_source is not null && _window != IntPtr.Zero)
        {
            return true;
        }

        try
        {
            var parameters = new HwndSourceParameters("FPM Audio Guard Hotkey")
            {
                WindowStyle = 0,
                Width = 0,
                Height = 0,
                ParentWindow = new IntPtr(-3),
            };
            _source = new HwndSource(parameters);
            _window = _source.Handle;
            _source.AddHook(OnWindowMessage);
            return _window != IntPtr.Zero;
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard hotkey window could not be created: {ex.Message}");
            _source = null;
            _window = IntPtr.Zero;
            return false;
        }
    }

    private void Unregister()
    {
        if (_registered && _window != IntPtr.Zero)
        {
            _registration.Unregister(_window, HotkeyId);
        }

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

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        Unregister();
        if (_source is not null)
        {
            _source.RemoveHook(OnWindowMessage);
            _source.Dispose();
            _source = null;
        }

        _window = IntPtr.Zero;
        _disposed = true;
        Status = HotkeyStatus.Disabled;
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
