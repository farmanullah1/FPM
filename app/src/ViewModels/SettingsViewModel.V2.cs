// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Models;
using PCManager.Core.Settings;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// V8-18 Settings v2: section search, collapsible groups, per-section reset and the About view.
/// The existing setting setters stay in the main partials so every control keeps one source of truth.
/// </summary>
public sealed partial class SettingsViewModel
{
    private IFloatingToolbarHost? _toolbarHost;
    private INavigationService? _navigation;

    public RelayCommand<string> ResetSectionCommand { get; private set; } = null!;
    public RelayCommand OpenToolbarEditorCommand { get; private set; } = null!;

    public IReadOnlyList<ThemeOption> ThemeOptions { get; } = new[]
    {
        ThemeOption.System,
        ThemeOption.Light,
        ThemeOption.Dark,
    };

    /// <summary>O12 appearance dropdown; System follows Windows without a restart.</summary>
    public ThemeOption SelectedTheme
    {
        get => _settings.Current.Theme == ThemeOption.Default ? ThemeOption.System : _settings.Current.Theme;
        set
        {
            if (SelectedTheme == value)
            {
                return;
            }

            _theme.Apply(value);
            _settings.Current.Theme = value;
            _settings.Save();
            OnPropertyChanged();
            OnPropertyChanged(nameof(ThemeLabel));
            StatusMessage = $"Theme set to {ThemeName(value)}.";
        }
    }

    public string ThemeSummary => SelectedTheme switch
    {
        ThemeOption.Light => "Sunlit Light. The same choice follows you to the next launch.",
        ThemeOption.Dark => "Obsidian & Gold Dark. The same choice follows you to the next launch.",
        _ => "System. FPM follows the Windows app mode and updates live.",
    };

    /// <summary>W3: restore a toolbar left running when Windows signs in.</summary>
    public bool RestoreToolbarAtSignIn
    {
        get => _settings.Current.RestoreToolbarAtSignIn;
        set
        {
            if (_settings.Current.RestoreToolbarAtSignIn == value)
            {
                return;
            }

            _settings.Current.RestoreToolbarAtSignIn = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "The toolbar returns at sign-in when it was left running."
                : "The toolbar does not return at sign-in.";
        }
    }

    /// <summary>V8-08b: keep a restorable copy instead of deleting outright.</summary>
    public bool CleanupQuarantineByDefault
    {
        get => _settings.Current.CleanupQuarantineByDefault;
        set
        {
            if (_settings.Current.CleanupQuarantineByDefault == value)
            {
                return;
            }

            _settings.Current.CleanupQuarantineByDefault = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Cleanup keeps a restorable copy by default."
                : "Cleanup deletes outright after confirmation.";
        }
    }

    /// <summary>V8-08b: ask the helper for a System Restore point before cleaning.</summary>
    public bool CleanupCreateRestorePoint
    {
        get => _settings.Current.CleanupCreateRestorePoint;
        set
        {
            if (_settings.Current.CleanupCreateRestorePoint == value)
            {
                return;
            }

            _settings.Current.CleanupCreateRestorePoint = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Cleanup asks for a System Restore point before applying."
                : "Cleanup no longer requests a System Restore point.";
        }
    }

    /// <summary>HM-01: the tip card on Home; its close button clears this, this switch restores it.</summary>
    public bool ShowHomeTips
    {
        get => _settings.Current.ShowHomeTips;
        set
        {
            if (_settings.Current.ShowHomeTips == value)
            {
                return;
            }

            _settings.Current.ShowHomeTips = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value ? "Tips are shown on Home." : "Tips are hidden on Home.";
        }
    }

    /// <summary>M9: the one toolbar switch, shared with the AI Tools editor.</summary>
    public bool ShowFloatingToolbar
    {
        get => _settings.Current.ShowFloatingToolbar;
        set
        {
            if (_settings.Current.ShowFloatingToolbar == value)
            {
                return;
            }

            _settings.Current.ShowFloatingToolbar = value;
            _settings.Save();

            try
            {
                if (value)
                {
                    _toolbarHost?.Show();
                }
                else
                {
                    _toolbarHost?.Hide();
                }
            }
            catch (Exception ex)
            {
                StatusMessage = "The floating toolbar could not change state: " + ex.Message;
                _logger.Error("Floating toolbar toggle failed from Settings.", ex);
            }

            OnPropertyChanged();
            StatusMessage = value ? "Desktop toolbar shown." : "Desktop toolbar hidden.";
        }
    }

    /// <summary>O11: the text selection trigger stays off until the owner starts it.</summary>
    public bool TextSelectionToolbarEnabled
    {
        get => _settings.Current.TextSelectionToolbarEnabled;
        set
        {
            if (_settings.Current.TextSelectionToolbarEnabled == value)
            {
                return;
            }

            _settings.Current.TextSelectionToolbarEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            StatusMessage = value
                ? "Text selection toolbar enabled."
                : "Text selection toolbar disabled.";
        }
    }

    private void InitializeSettingsV2(IFloatingToolbarHost? toolbarHost, INavigationService? navigation)
    {
        _toolbarHost = toolbarHost;
        _navigation = navigation;
        InitializeSearch();
        ResetSectionCommand = new RelayCommand<string>(ResetSection);
        OpenToolbarEditorCommand = new RelayCommand(() => _navigation?.Navigate(PageKeys.Toolbox));
    }

    private void ResetSection(string? key)
    {
        string title = SettingsSections.All
            .FirstOrDefault(section => string.Equals(section.Key, key, StringComparison.Ordinal))
            ?.Title ?? "Section";

        switch (key)
        {
            case SettingsSections.General:
                RememberLastPage = true;
                RestoreToolbarAtSignIn = true;
                ShowSplash = true;
                CloseToTray = true;
                Language = "en";
                if (StartWithWindows)
                {
                    StartWithWindows = false;
                }
                break;

            case SettingsSections.Performance:
                SmartBoostEnabled = true;
                SmartBoostThreshold = 75;
                SelectedTempConsent = TempConsentPolicy.Label(TempConsentChoice.Ask);
                UsageTrackingEnabled = true;
                break;

            case SettingsSections.Appearance:
                SelectedTheme = ThemeOption.System;
                ReduceMotion = false;
                IsFahrenheit = false;
                break;

            case SettingsSections.Features:
                if (IsWindowsDebloatEnabled)
                {
                    SetWindowsDebloat(false);
                }
                if (IsAndroidDebloatEnabled)
                {
                    SetAndroidDebloat(false);
                }
                if (IsDownloadsVideosEnabled)
                {
                    SetDownloadsVideos(false);
                }
                if (IsDownloadsTorrentsEnabled)
                {
                    SetDownloadsTorrents(false);
                }
                if (IsDownloadsLocalApiEnabled)
                {
                    SetDownloadsLocalApi(false);
                }
                if (IsDownloadsMcpEnabled)
                {
                    SetDownloadsMcp(false);
                }
                _settings.Current.WindowsDebloatExplainerSeen = false;
                _settings.Current.AndroidDebloatExplainerSeen = false;
                _settings.Current.DownloadsVideosExplainerSeen = false;
                _settings.Current.DownloadsTorrentsExplainerSeen = false;
                _settings.Current.DownloadsLocalApiExplainerSeen = false;
                _settings.Current.DownloadsMcpExplainerSeen = false;
                IsDownloadsVideosExplainerOpen = false;
                IsDownloadsTorrentsExplainerOpen = false;
                IsDownloadsLocalApiExplainerOpen = false;
                IsDownloadsMcpExplainerOpen = false;
                _settings.Save();
                OnPropertyChanged(nameof(DownloadsFeatureStatusText));
                DownloadsFeaturesChanged?.Invoke(this, EventArgs.Empty);
                TextSelectionToolbarEnabled = false;
                break;

            case SettingsSections.DesktopToolbar:
                ShowFloatingToolbar = false;
                ToolbarFollowDesktops = true;
                MainWindowFollowDesktops = false;
                GlobalHotkeyEnabled = true;
                break;

            case SettingsSections.Cleanup:
                CleanupQuarantineByDefault = true;
                CleanupCreateRestorePoint = true;
                SetQuarantineRetention("7");
                SetQuarantineMaxSize("2");
                break;

            case SettingsSections.Notifications:
                IsQuietModeEnabled = false;
                IsQuietDuringFullscreen = true;
                QuietHoursStartText = "22:00";
                QuietHoursEndText = "07:00";
                ApplyQuietHours();
                _settings.Current.Notifications.Reset();
                _settings.Save();
                foreach (NotificationTypeOption option in NotificationTypes)
                {
                    option.Refresh();
                }
                break;

            case SettingsSections.Privacy:
                UsageTrackingEnabled = true;
                break;
        }

        StatusMessage = $"{title} reset to its defaults.";
    }

    private static string ThemeName(ThemeOption option) => option switch
    {
        ThemeOption.Light => "Sunlit Light",
        ThemeOption.Dark => "Obsidian & Gold Dark",
        _ => "System",
    };
}
