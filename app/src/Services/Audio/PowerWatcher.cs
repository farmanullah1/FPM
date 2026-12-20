// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using PCManager.Services.Interop;

namespace PCManager.Services.Audio;

/// <summary>
/// Real power/session watcher (card V9-11). It owns a hidden top-level window, registers the
/// battery-saver, lid-switch and WTS session-lock notifications, and releases all of them on
/// <see cref="Stop"/>. Nothing exists until <see cref="Start"/> is called (Audio Guard is off by
/// default).
/// </summary>
public sealed class PowerWatcher : IPowerWatcher
{
    private const uint NoBatteryFlag = 0x80;
    private const byte ChargingFlag = 0x08;
    private const byte PercentUnknown = 0xFF;

    [StructLayout(LayoutKind.Sequential)]
    private struct PowerBroadcastSetting
    {
        public Guid PowerSetting;
        public uint DataLength;
        public uint Data;
    }

    private readonly object _gate = new();
    private NativeMethods.WndProcDelegate? _wndProc;
    private IntPtr _hwnd = IntPtr.Zero;
    private IntPtr _powerSavingNotify = IntPtr.Zero;
    private IntPtr _lidNotify = IntPtr.Zero;
    private bool _wtsRegistered;
    private bool _started;
    private bool _disposed;
    private bool _batterySaver;
    private bool _lidClosed;
    private bool _sessionLocked;

    public event Action<string>? Changed;

    public bool IsRunning
    {
        get
        {
            lock (_gate)
            {
                return _started;
            }
        }
    }

    public PowerSnapshot Read()
    {
        int? percent = null;
        bool? charging = null;
        bool statusSaver = false;
        if (NativeMethods.GetSystemPowerStatus(out NativeMethods.SYSTEM_POWER_STATUS status))
        {
            bool hasBattery = (status.BatteryFlag & NoBatteryFlag) == 0 &&
                              status.BatteryLifePercent != PercentUnknown;
            if (hasBattery)
            {
                percent = status.BatteryLifePercent;
                charging = (status.BatteryFlag & ChargingFlag) != 0;
            }

            statusSaver = (status.SystemStatusFlag & 1) != 0;
        }

        lock (_gate)
        {
            return new PowerSnapshot(
                percent,
                charging,
                _started ? _batterySaver || statusSaver : statusSaver,
                _lidClosed,
                _sessionLocked);
        }
    }

    public void Start()
    {
        lock (_gate)
        {
            if (_disposed || _started)
            {
                return;
            }

            _hwnd = NativeMethods.CreateWindowExW(
                0, "STATIC", "FPM.AudioPower", 0, 0, 0, 0, 0, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
            if (_hwnd == IntPtr.Zero)
            {
                return;
            }

            _wndProc = WndProc;
            NativeMethods.SetWindowLongPtr(
                _hwnd, NativeMethods.GWLP_WNDPROC, Marshal.GetFunctionPointerForDelegate(_wndProc));

            Guid saverGuid = NativeMethods.GuidPowerSavingStatus;
            _powerSavingNotify = NativeMethods.RegisterPowerSettingNotification(
                _hwnd, ref saverGuid, NativeMethods.DEVICE_NOTIFY_WINDOW_HANDLE);
            Guid lidGuid = NativeMethods.GuidLidSwitchStateChange;
            _lidNotify = NativeMethods.RegisterPowerSettingNotification(
                _hwnd, ref lidGuid, NativeMethods.DEVICE_NOTIFY_WINDOW_HANDLE);
            _wtsRegistered = NativeMethods.WTSRegisterSessionNotification(
                _hwnd, NativeMethods.NOTIFY_FOR_THIS_SESSION);

            if (_powerSavingNotify == IntPtr.Zero || _lidNotify == IntPtr.Zero || !_wtsRegistered)
            {
                CleanupLocked();
                return;
            }

            if (NativeMethods.GetSystemPowerStatus(out NativeMethods.SYSTEM_POWER_STATUS status))
            {
                _batterySaver = (status.SystemStatusFlag & 1) != 0;
            }

            _started = true;
        }
    }

    public void Stop()
    {
        lock (_gate)
        {
            if (!_started)
            {
                return;
            }

            _started = false;
            CleanupLocked();
        }
    }

    public void Dispose()
    {
        lock (_gate)
        {
            if (_disposed)
            {
                return;
            }

            _disposed = true;
            _started = false;
            CleanupLocked();
        }
    }

    private void CleanupLocked()
    {
        if (_powerSavingNotify != IntPtr.Zero)
        {
            NativeMethods.UnregisterPowerSettingNotification(_powerSavingNotify);
            _powerSavingNotify = IntPtr.Zero;
        }

        if (_lidNotify != IntPtr.Zero)
        {
            NativeMethods.UnregisterPowerSettingNotification(_lidNotify);
            _lidNotify = IntPtr.Zero;
        }

        if (_wtsRegistered && _hwnd != IntPtr.Zero)
        {
            NativeMethods.WTSUnRegisterSessionNotification(_hwnd);
            _wtsRegistered = false;
        }

        if (_hwnd != IntPtr.Zero)
        {
            NativeMethods.DestroyWindow(_hwnd);
            _hwnd = IntPtr.Zero;
        }

        _wndProc = null;
    }

    private IntPtr WndProc(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam)
    {
        string? reason = null;

        if (msg == NativeMethods.WM_POWERBROADCAST &&
            (uint)wParam == NativeMethods.PBT_POWERSETTINGCHANGE &&
            lParam != IntPtr.Zero)
        {
            PowerBroadcastSetting setting = Marshal.PtrToStructure<PowerBroadcastSetting>(lParam);
            bool value = setting.Data != 0;
            lock (_gate)
            {
                if (_started)
                {
                    if (setting.PowerSetting == NativeMethods.GuidPowerSavingStatus &&
                        _batterySaver != value)
                    {
                        _batterySaver = value;
                        reason = value ? "Battery saver turned on" : "Battery saver turned off";
                    }
                    else if (setting.PowerSetting == NativeMethods.GuidLidSwitchStateChange &&
                             _lidClosed != value)
                    {
                        _lidClosed = value;
                        reason = value ? "Lid closed" : "Lid opened";
                    }
                }
            }
        }
        else if (msg == NativeMethods.WM_WTSSESSION_CHANGE)
        {
            int eventCode = (int)wParam;
            if (eventCode is NativeMethods.WTS_SESSION_LOCK or NativeMethods.WTS_SESSION_UNLOCK)
            {
                bool locked = eventCode == NativeMethods.WTS_SESSION_LOCK;
                lock (_gate)
                {
                    if (_started && _sessionLocked != locked)
                    {
                        _sessionLocked = locked;
                        reason = locked ? "Session locked" : "Session unlocked";
                    }
                }
            }
        }

        if (reason is not null)
        {
            Changed?.Invoke(reason);
        }

        return NativeMethods.DefWindowProcW(hWnd, msg, wParam, lParam);
    }
}
