// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;

namespace PCManager.ViewModels;

/// <summary>
/// V8-17 feature gates. Both debloat modules are off by default, hidden everywhere until enabled,
/// and show an inline explainer once before the first enable. Nothing is applied by these toggles.
/// </summary>
public sealed partial class SettingsViewModel
{
    private bool _isWindowsDebloatExplainerOpen;
    private bool _isAndroidDebloatExplainerOpen;
    private bool _isDownloadsVideosExplainerOpen;
    private bool _isDownloadsTorrentsExplainerOpen;
    private bool _isDownloadsLocalApiExplainerOpen;
    private bool _isDownloadsMcpExplainerOpen;

    public bool IsWindowsDebloatExplainerOpen
    {
        get => _isWindowsDebloatExplainerOpen;
        set
        {
            if (_isWindowsDebloatExplainerOpen == value)
            {
                return;
            }

            _isWindowsDebloatExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public bool IsAndroidDebloatExplainerOpen
    {
        get => _isAndroidDebloatExplainerOpen;
        set
        {
            if (_isAndroidDebloatExplainerOpen == value)
            {
                return;
            }

            _isAndroidDebloatExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public bool IsDownloadsVideosExplainerOpen
    {
        get => _isDownloadsVideosExplainerOpen;
        set
        {
            if (_isDownloadsVideosExplainerOpen == value)
            {
                return;
            }

            _isDownloadsVideosExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public event EventHandler? DebloatFeaturesChanged;
    public event EventHandler? DownloadsFeaturesChanged;

    public bool IsWindowsDebloatEnabled
    {
        get => _settings.Current.WindowsDebloatEnabled;
        set
        {
            if (_settings.Current.WindowsDebloatEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.WindowsDebloatExplainerSeen)
            {
                IsWindowsDebloatExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the Windows debloat explainer, then choose Turn on.";
                return;
            }

            SetWindowsDebloat(value);
        }
    }

    public bool IsAndroidDebloatEnabled
    {
        get => _settings.Current.AndroidDebloatEnabled;
        set
        {
            if (_settings.Current.AndroidDebloatEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.AndroidDebloatExplainerSeen)
            {
                IsAndroidDebloatExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the Android debloat explainer, then choose Turn on.";
                return;
            }

            SetAndroidDebloat(value);
        }
    }

    public bool IsDownloadsVideosEnabled
    {
        get => _settings.Current.DownloadsVideosEnabled;
        set
        {
            if (_settings.Current.DownloadsVideosEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.DownloadsVideosExplainerSeen)
            {
                IsDownloadsVideosExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the Videos explainer, then choose Turn on.";
                return;
            }

            SetDownloadsVideos(value);
        }
    }

    public bool IsDownloadsTorrentsEnabled
    {
        get => _settings.Current.DownloadsTorrentsEnabled;
        set
        {
            if (_settings.Current.DownloadsTorrentsEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.DownloadsTorrentsExplainerSeen)
            {
                IsDownloadsTorrentsExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the Torrents explainer, then choose Turn on.";
                return;
            }

            SetDownloadsTorrents(value);
        }
    }

    public bool IsDownloadsLocalApiEnabled
    {
        get => _settings.Current.DownloadsLocalApiEnabled;
        set
        {
            if (_settings.Current.DownloadsLocalApiEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.DownloadsLocalApiExplainerSeen)
            {
                IsDownloadsLocalApiExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the Local API explainer, then choose Turn on.";
                return;
            }

            SetDownloadsLocalApi(value);
        }
    }

    public bool IsDownloadsMcpEnabled
    {
        get => _settings.Current.DownloadsMcpEnabled;
        set
        {
            if (_settings.Current.DownloadsMcpEnabled == value)
            {
                return;
            }

            if (value && !_settings.Current.DownloadsMcpExplainerSeen)
            {
                IsDownloadsMcpExplainerOpen = true;
                OnPropertyChanged();
                StatusMessage = "Review the MCP explainer, then choose Turn on.";
                return;
            }

            SetDownloadsMcp(value);
        }
    }

    public bool IsDownloadsTorrentsExplainerOpen
    {
        get => _isDownloadsTorrentsExplainerOpen;
        set
        {
            if (_isDownloadsTorrentsExplainerOpen == value)
            {
                return;
            }

            _isDownloadsTorrentsExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public bool IsDownloadsLocalApiExplainerOpen
    {
        get => _isDownloadsLocalApiExplainerOpen;
        set
        {
            if (_isDownloadsLocalApiExplainerOpen == value)
            {
                return;
            }

            _isDownloadsLocalApiExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public bool IsDownloadsMcpExplainerOpen
    {
        get => _isDownloadsMcpExplainerOpen;
        set
        {
            if (_isDownloadsMcpExplainerOpen == value)
            {
                return;
            }

            _isDownloadsMcpExplainerOpen = value;
            OnPropertyChanged();
        }
    }

    public string DebloatFeatureStatusText =>
        $"Windows debloat: {(_settings.Current.WindowsDebloatEnabled ? "On" : "Off")} · " +
        $"Android debloat: {(_settings.Current.AndroidDebloatEnabled ? "On" : "Off")}. " +
        "Turning a module on only reveals its page; nothing is applied until you review and confirm there.";

    public string DownloadsFeatureStatusText =>
        $"Videos: {(_settings.Current.DownloadsVideosEnabled ? "On" : "Off")} · " +
        $"Torrents: {(_settings.Current.DownloadsTorrentsEnabled ? "On" : "Off")} · " +
        $"Local API: {(_settings.Current.DownloadsLocalApiEnabled ? "On" : "Off")} · " +
        $"MCP: {(_settings.Current.DownloadsMcpEnabled ? "On" : "Off")}. " +
        "Turning a module on only reveals its page; nothing is applied until you review and confirm there.";

    public RelayCommand TurnOnWindowsDebloatCommand { get; private set; } = null!;
    public RelayCommand CancelWindowsDebloatCommand { get; private set; } = null!;
    public RelayCommand TurnOnAndroidDebloatCommand { get; private set; } = null!;
    public RelayCommand CancelAndroidDebloatCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsVideosCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsVideosCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsTorrentsCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsTorrentsCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsLocalApiCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsLocalApiCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsMcpCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsMcpCommand { get; private set; } = null!;

    private void InitializeFeatures()
    {
        TurnOnWindowsDebloatCommand = new RelayCommand(() =>
        {
            _settings.Current.WindowsDebloatExplainerSeen = true;
            SetWindowsDebloat(true);
            IsWindowsDebloatExplainerOpen = false;
        });
        CancelWindowsDebloatCommand = new RelayCommand(() =>
        {
            IsWindowsDebloatExplainerOpen = false;
            OnPropertyChanged(nameof(IsWindowsDebloatEnabled));
            StatusMessage = "Windows debloat stays off; nothing was changed.";
        });
        TurnOnAndroidDebloatCommand = new RelayCommand(() =>
        {
            _settings.Current.AndroidDebloatExplainerSeen = true;
            SetAndroidDebloat(true);
            IsAndroidDebloatExplainerOpen = false;
        });
        CancelAndroidDebloatCommand = new RelayCommand(() =>
        {
            IsAndroidDebloatExplainerOpen = false;
            OnPropertyChanged(nameof(IsAndroidDebloatEnabled));
            StatusMessage = "Android debloat stays off; nothing was changed.";
        });
        TurnOnDownloadsVideosCommand = new RelayCommand(() =>
        {
            _settings.Current.DownloadsVideosExplainerSeen = true;
            SetDownloadsVideos(true);
            IsDownloadsVideosExplainerOpen = false;
        });
        CancelDownloadsVideosCommand = new RelayCommand(() =>
        {
            IsDownloadsVideosExplainerOpen = false;
            OnPropertyChanged(nameof(IsDownloadsVideosEnabled));
            StatusMessage = "Videos stays off; nothing was changed.";
        });
        TurnOnDownloadsTorrentsCommand = new RelayCommand(() =>
        {
            _settings.Current.DownloadsTorrentsExplainerSeen = true;
            SetDownloadsTorrents(true);
            IsDownloadsTorrentsExplainerOpen = false;
        });
        CancelDownloadsTorrentsCommand = new RelayCommand(() =>
        {
            IsDownloadsTorrentsExplainerOpen = false;
            OnPropertyChanged(nameof(IsDownloadsTorrentsEnabled));
            StatusMessage = "Torrents stays off; nothing was changed.";
        });
        TurnOnDownloadsLocalApiCommand = new RelayCommand(() =>
        {
            _settings.Current.DownloadsLocalApiExplainerSeen = true;
            SetDownloadsLocalApi(true);
            IsDownloadsLocalApiExplainerOpen = false;
        });
        CancelDownloadsLocalApiCommand = new RelayCommand(() =>
        {
            IsDownloadsLocalApiExplainerOpen = false;
            OnPropertyChanged(nameof(IsDownloadsLocalApiEnabled));
            StatusMessage = "Local API stays off; nothing was changed.";
        });
        TurnOnDownloadsMcpCommand = new RelayCommand(() =>
        {
            _settings.Current.DownloadsMcpExplainerSeen = true;
            SetDownloadsMcp(true);
            IsDownloadsMcpExplainerOpen = false;
        });
        CancelDownloadsMcpCommand = new RelayCommand(() =>
        {
            IsDownloadsMcpExplainerOpen = false;
            OnPropertyChanged(nameof(IsDownloadsMcpEnabled));
            StatusMessage = "MCP stays off; nothing was changed.";
        });
    }

    private void SetWindowsDebloat(bool value)
    {
        _settings.Current.WindowsDebloatEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsWindowsDebloatEnabled));
        OnPropertyChanged(nameof(DebloatFeatureStatusText));
        StatusMessage = value
            ? "Windows debloat is on. Its nav item and Apps row are now visible."
            : "Windows debloat is off and hidden. Existing history stays readable in Restore.";
        DebloatFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetAndroidDebloat(bool value)
    {
        _settings.Current.AndroidDebloatEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsAndroidDebloatEnabled));
        OnPropertyChanged(nameof(DebloatFeatureStatusText));
        StatusMessage = value
            ? "Android debloat is on. Its tab is now available when a device is connected."
            : "Android debloat is off and hidden.";
        DebloatFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsVideos(bool value)
    {
        _settings.Current.DownloadsVideosEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsVideosEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Videos is on. Its tab is now visible in Downloads."
            : "Videos is off and hidden in Downloads.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsTorrents(bool value)
    {
        _settings.Current.DownloadsTorrentsEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsTorrentsEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Torrents is on. Its tab is now visible in Downloads."
            : "Torrents is off and hidden in Downloads.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsLocalApi(bool value)
    {
        _settings.Current.DownloadsLocalApiEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsLocalApiEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Local API is on. It listens on loopback only with a per-launch random token."
            : "Local API is off; no listener is active.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsMcp(bool value)
    {
        _settings.Current.DownloadsMcpEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsMcpEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "MCP server is on. Only allow-listed tools are available and every call is logged."
            : "MCP server is off; no listener is active.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }
}
