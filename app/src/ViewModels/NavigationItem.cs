// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;

namespace PCManager.ViewModels;

/// <summary>Page identifiers used by <see cref="INavigationService"/>.</summary>
public static class PageKeys
{
    public const string Home = "home";
    public const string Protection = "protection";
    public const string Storage = "storage";
    public const string Apps = "apps";
    public const string Toolbox = "toolbox";
    public const string Settings = "settings";
    public const string Memory = "memory";

    /// <summary>§7.4: the in-app Process page; the Memory key redirects to its Memory tab.</summary>
    public const string Process = "process";
    public const string Startup = "startup";
    public const string Files = "files";

    /// <summary>V9-82: the download queue, its own page beside Files.</summary>
    public const string Downloads = "downloads";
    public const string Debloat = "debloat";
    public const string DeepUninstall = "deep-uninstall";
    public const string AppUpdates = "app-updates";
    public const string Troubleshoot = "troubleshoot";
    public const string Restore = "restore";
    public const string Agents = "agents";

    /// <summary>FB-01: the bottom-rail feedback form.</summary>
    public const string Feedback = "feedback";

    /// <summary>V9-12: the off-by-default Audio Guard page and its Pop-out window.</summary>
    public const string AudioGuard = "audio-guard";
}

/// <summary>Cross-page navigation, implemented by the shell view model.</summary>
public interface INavigationService
{
    void Navigate(string pageKey);
}

/// <summary>One entry of the left navigation rail.</summary>
public sealed class NavigationItem(string key, string title, string subtitle, string icon3DKey, ViewModelBase page)
    : INotifyPropertyChanged
{
    public string Key { get; } = key;
    public string Title { get; } = title;
    public string Subtitle { get; } = subtitle;

    /// <summary>Icon3D inventory name, e.g. "Home" or "ProcessList".</summary>
    public string Icon3DKey { get; } = icon3DKey;

    /// <summary>Re-evaluates a display converter after the application language changes.</summary>
    public void RefreshTitle() =>
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nameof(Title)));

    public ViewModelBase Page { get; } = page;

    private bool _isVisible = true;

    /// <summary>V8-17: hidden surfaces keep their route but leave the rail and palette.</summary>
    public bool IsVisible
    {
        get => _isVisible;
        set
        {
            if (_isVisible == value)
            {
                return;
            }

            _isVisible = value;
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nameof(IsVisible)));
        }
    }

    public event PropertyChangedEventHandler? PropertyChanged;
}
