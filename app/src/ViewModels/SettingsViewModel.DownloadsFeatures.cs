// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;

namespace PCManager.ViewModels;

/// <summary>
/// V9-84: optional Downloads features are off by default and require a one-time explainer before
/// they can be enabled. This slice stores the preference only; no engine or listener runs yet.
/// </summary>
public sealed partial class SettingsViewModel
{
    private bool _isDownloadsVideosExplainerOpen;
    private bool _isDownloadsTorrentsExplainerOpen;
    private bool _isDownloadsLocalApiExplainerOpen;
    private bool _isDownloadsMcpExplainerOpen;

    public event EventHandler? DownloadsFeaturesChanged;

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

    public string DownloadsFeatureStatusText =>
        $"Videos: {(_settings.Current.DownloadsVideosEnabled ? "On" : "Off")} · " +
        $"Torrents: {(_settings.Current.DownloadsTorrentsEnabled ? "On" : "Off")} · " +
        $"Local API: {(_settings.Current.DownloadsLocalApiEnabled ? "On" : "Off")} · " +
        $"MCP: {(_settings.Current.DownloadsMcpEnabled ? "On" : "Off")}. " +
        "Turning a feature on only saves the preference; its page and engine are not available in this build yet.";

    public RelayCommand TurnOnDownloadsVideosCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsVideosCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsTorrentsCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsTorrentsCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsLocalApiCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsLocalApiCommand { get; private set; } = null!;
    public RelayCommand TurnOnDownloadsMcpCommand { get; private set; } = null!;
    public RelayCommand CancelDownloadsMcpCommand { get; private set; } = null!;

    private void InitializeDownloadsFeatures()
    {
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

    private void SetDownloadsVideos(bool value)
    {
        _settings.Current.DownloadsVideosEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsVideosEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Videos is on in Settings. The Videos page and tool runner are not available in this build yet."
            : "Videos is off. Nothing will run.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsTorrents(bool value)
    {
        _settings.Current.DownloadsTorrentsEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsTorrentsEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Torrents is on in Settings. The torrent engine is not available in this build yet."
            : "Torrents is off. Nothing will run.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }

    private void SetDownloadsLocalApi(bool value)
    {
        _settings.Current.DownloadsLocalApiEnabled = value;
        _settings.Save();
        OnPropertyChanged(nameof(IsDownloadsLocalApiEnabled));
        OnPropertyChanged(nameof(DownloadsFeatureStatusText));
        StatusMessage = value
            ? "Local API is on in Settings. The loopback API is not available in this build yet; no listener is active."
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
            ? "MCP server is on in Settings. The MCP server is not available in this build yet; no listener is active."
            : "MCP server is off; no listener is active.";
        DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
    }
}
