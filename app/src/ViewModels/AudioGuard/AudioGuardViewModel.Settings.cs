// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Audio;
using PCManager.Core.Input;
using PCManager.Core.Models;
using PCManager.Services.Audio;

namespace PCManager.ViewModels;

/// <summary>V9-12 settings half of the Audio Guard page: every option is opt-in and saved at once.</summary>
public sealed partial class AudioGuardViewModel
{
    private bool _autoStart;
    private bool _notificationsEnabled;
    private bool _restoreOnReconnect = true;
    private string _restoreDelayText = "0";
    private bool _rememberVolumePerDevice;
    private bool _pauseMediaOnDisconnect;
    private bool _quietHoursEnabled;
    private bool _hotkeyEnabled = true;
    private string _hotkeyText = "Ctrl+Alt+M";
    private string _hotkeyErrorText = string.Empty;
    private string _hotkeyStatusText = "On. Ctrl+Alt+M mutes or unmutes Audio Guard from any app.";
    private string _safeVolumeCapText = "40";
    private string _autoStartStatusText = "Off. FPM does not start at sign-in for Audio Guard.";

    public RelayCommand SetWholeSystemCommand { get; private set; } = null!;
    public RelayCommand SetPerAppCommand { get; private set; } = null!;
    public RelayCommand<string> SetRestoreDelayCommand { get; private set; } = null!;
    public RelayCommand<string> SetSafeVolumeCapCommand { get; private set; } = null!;
    public RelayCommand ApplyHotkeyCommand { get; private set; } = null!;

    private void InitializeSettingsCommands()
    {
        SetWholeSystemCommand = new RelayCommand(() => SetMode(AudioGuardMode.WholeSystem));
        SetPerAppCommand = new RelayCommand(() => SetMode(AudioGuardMode.PerApp));
        SetRestoreDelayCommand = new RelayCommand<string>(SetRestoreDelay);
        SetSafeVolumeCapCommand = new RelayCommand<string>(SetSafeVolumeCap);
        ApplyHotkeyCommand = new RelayCommand(ApplyHotkey);
    }

    private void SetMode(AudioGuardMode mode)
    {
        if (_settings.Current.AudioGuardMode == mode)
        {
            return;
        }

        _settings.Current.AudioGuardMode = mode;
        _settings.Save();
        _runtime.ApplySettings();
        StatusMessage = mode == AudioGuardMode.PerApp
            ? "Mode: per app. Only the ticked apps are muted by rules."
            : "Mode: whole system. The default playback device is used by rules.";
        Refresh();
    }

    private void SetRestoreDelay(string? text)
    {
        if (!int.TryParse(text, out int seconds))
        {
            return;
        }

        _settings.Current.AudioGuardRestoreDelaySeconds = Math.Clamp(seconds, 0, 60);
        _settings.Save();
        _runtime.ApplySettings();
        StatusMessage = _settings.Current.AudioGuardRestoreDelaySeconds == 0
            ? "Restore runs at once when earphones reconnect."
            : $"Restore runs {_settings.Current.AudioGuardRestoreDelaySeconds} seconds after earphones reconnect.";
        Refresh();
    }

    private void SetSafeVolumeCap(string? text)
    {
        if (!float.TryParse(text, out float percent))
        {
            return;
        }

        _settings.Current.AudioGuardSafeVolumeCapPercent = Math.Clamp(percent, 5f, 100f);
        _settings.Save();
        _runtime.ApplySettings();
        StatusMessage = $"Safe volume cap is {_settings.Current.AudioGuardSafeVolumeCapPercent:0}%.";
        Refresh();
    }

    private void ApplyHotkey()
    {
        if (!AudioGuardHotkey.TryValidate(HotkeyText, null, out HotkeyChord chord, out string error))
        {
            HotkeyErrorText = error;
            StatusMessage = $"Hotkey not saved: {error}";
            return;
        }

        _settings.Current.AudioGuardHotkey = chord.Display;
        _settings.Current.AudioGuardHotkeyEnabled = HotkeyEnabled;
        _settings.Save();
        HotkeyErrorText = string.Empty;
        HotkeyText = chord.Display;
        HotkeyStatusText = HotkeyEnabled
            ? $"On. {chord.Display} mutes or unmutes Audio Guard from any app."
            : "Off. The hotkey is not registered.";
        HotkeySettingsChanged?.Invoke();
        StatusMessage = $"Hotkey saved: {chord.Display}.";
    }

    /// <summary>The app reports the real registration result here, so the page never overclaims.</summary>
    public void SetHotkeyStatus(string statusText)
    {
        HotkeyStatusText = statusText;
    }

    private void SyncSettingsFields(AppSettings current)
    {
        SetProperty(ref _autoStart, current.AudioGuardAutoStart, nameof(AutoStart));
        SetProperty(ref _notificationsEnabled, current.AudioGuardNotificationsEnabled, nameof(NotificationsEnabled));
        SetProperty(ref _restoreOnReconnect, current.AudioGuardRestoreOnReconnect, nameof(RestoreOnReconnect));
        SetProperty(ref _rememberVolumePerDevice, current.AudioGuardRememberVolumePerDevice, nameof(RememberVolumePerDevice));
        SetProperty(ref _pauseMediaOnDisconnect, current.AudioGuardPauseMediaOnDisconnect, nameof(PauseMediaOnDisconnect));
        SetProperty(ref _quietHoursEnabled, current.AudioGuardQuietHoursEnabled, nameof(QuietHoursEnabled));
        SetProperty(ref _hotkeyEnabled, current.AudioGuardHotkeyEnabled, nameof(HotkeyEnabled));
        SetProperty(ref _restoreDelayText, current.AudioGuardRestoreDelaySeconds.ToString(), nameof(RestoreDelayText));
        SetProperty(
            ref _safeVolumeCapText,
            current.AudioGuardSafeVolumeCapPercent.ToString("0"),
            nameof(SafeVolumeCapText));
        if (!string.Equals(_hotkeyText, current.AudioGuardHotkey, StringComparison.Ordinal) &&
            string.IsNullOrEmpty(_hotkeyErrorText))
        {
            SetProperty(ref _hotkeyText, current.AudioGuardHotkey, nameof(HotkeyText));
        }

        AutoStartStatusText = _runtime.LastError ?? (current.AudioGuardAutoStart
            ? "On. FPM starts in the background at sign-in (FPM.exe --background)."
            : "Off. FPM does not start at sign-in for Audio Guard.");
        if (string.IsNullOrEmpty(_hotkeyErrorText))
        {
            HotkeyStatusText = current.AudioGuardHotkeyEnabled
                ? $"On. {current.AudioGuardHotkey} mutes or unmutes Audio Guard from any app."
                : "Off. The hotkey is not registered.";
        }
    }

    public bool AutoStart
    {
        get => _autoStart;
        set
        {
            if (_autoStart == value)
            {
                return;
            }

            _autoStart = value;
            _settings.Current.AudioGuardAutoStart = value;
            _settings.Save();
            _runtime.ApplySettings();
            OnPropertyChanged();
            AutoStartStatusText = _runtime.LastError ?? (value
                ? "On. FPM starts in the background at sign-in (FPM.exe --background)."
                : "Off. FPM does not start at sign-in for Audio Guard.");
            StatusMessage = AutoStartStatusText;
        }
    }

    public string AutoStartStatusText
    {
        get => _autoStartStatusText;
        private set => SetProperty(ref _autoStartStatusText, value);
    }

    public bool NotificationsEnabled
    {
        get => _notificationsEnabled;
        set
        {
            if (_notificationsEnabled == value)
            {
                return;
            }

            _notificationsEnabled = value;
            _settings.Current.AudioGuardNotificationsEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Audio Guard notifications use FPM tray notifications. No sound is played."
                : "Audio Guard notifications are off.";
        }
    }

    public bool RestoreOnReconnect
    {
        get => _restoreOnReconnect;
        set
        {
            if (_restoreOnReconnect == value)
            {
                return;
            }

            _restoreOnReconnect = value;
            _settings.Current.AudioGuardRestoreOnReconnect = value;
            _settings.Save();
            _runtime.ApplySettings();
            OnPropertyChanged();
            StatusMessage = value
                ? "Sound FPM muted is restored when earphones reconnect."
                : "FPM does not restore sound automatically when earphones reconnect.";
        }
    }

    public string RestoreDelayText
    {
        get => _restoreDelayText;
        private set => SetProperty(ref _restoreDelayText, value);
    }

    public bool RememberVolumePerDevice
    {
        get => _rememberVolumePerDevice;
        set
        {
            if (_rememberVolumePerDevice == value)
            {
                return;
            }

            _rememberVolumePerDevice = value;
            _settings.Current.AudioGuardRememberVolumePerDevice = value;
            _settings.Save();
            _runtime.ApplySettings();
            OnPropertyChanged();
            StatusMessage = value
                ? "Per-device volume memory is on."
                : "Per-device volume memory is off.";
        }
    }

    public bool PauseMediaOnDisconnect
    {
        get => _pauseMediaOnDisconnect;
        set
        {
            if (_pauseMediaOnDisconnect == value)
            {
                return;
            }

            _pauseMediaOnDisconnect = value;
            _settings.Current.AudioGuardPauseMediaOnDisconnect = value;
            _settings.Save();
            _runtime.ApplySettings();
            OnPropertyChanged();
            StatusMessage = value
                ? "Media pauses when earphones disconnect."
                : "Media pause on disconnect is off.";
        }
    }

    public bool QuietHoursEnabled
    {
        get => _quietHoursEnabled;
        set
        {
            if (_quietHoursEnabled == value)
            {
                return;
            }

            _quietHoursEnabled = value;
            _settings.Current.AudioGuardQuietHoursEnabled = value;
            _settings.Save();
            _runtime.ApplySettings();
            OnPropertyChanged();
            StatusMessage = value
                ? "Quiet hours are on. Audio rules stay quiet during the schedule."
                : "Quiet hours are off.";
        }
    }

    public bool HotkeyEnabled
    {
        get => _hotkeyEnabled;
        set
        {
            if (_hotkeyEnabled == value)
            {
                return;
            }

            _hotkeyEnabled = value;
            _settings.Current.AudioGuardHotkeyEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            HotkeyStatusText = value
                ? $"On. {_settings.Current.AudioGuardHotkey} mutes or unmutes Audio Guard from any app."
                : "Off. The hotkey is not registered.";
            HotkeySettingsChanged?.Invoke();
            StatusMessage = value ? "The Audio Guard hotkey is on." : "The Audio Guard hotkey is off.";
        }
    }

    public string HotkeyText
    {
        get => _hotkeyText;
        set => SetProperty(ref _hotkeyText, value ?? string.Empty);
    }

    public string HotkeyErrorText
    {
        get => _hotkeyErrorText;
        private set
        {
            if (SetProperty(ref _hotkeyErrorText, value))
            {
                OnPropertyChanged(nameof(HasHotkeyError));
            }
        }
    }

    public bool HasHotkeyError => !string.IsNullOrEmpty(_hotkeyErrorText);

    public string HotkeyStatusText
    {
        get => _hotkeyStatusText;
        private set => SetProperty(ref _hotkeyStatusText, value);
    }

    public string SafeVolumeCapText
    {
        get => _safeVolumeCapText;
        private set => SetProperty(ref _safeVolumeCapText, value);
    }
}
