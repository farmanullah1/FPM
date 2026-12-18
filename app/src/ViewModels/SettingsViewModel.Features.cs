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

    public event EventHandler? DebloatFeaturesChanged;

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

    public string DebloatFeatureStatusText =>
        $"Windows debloat: {(_settings.Current.WindowsDebloatEnabled ? "On" : "Off")} · " +
        $"Android debloat: {(_settings.Current.AndroidDebloatEnabled ? "On" : "Off")}. " +
        "Turning a module on only reveals its page; nothing is applied until you review and confirm there.";

    public RelayCommand TurnOnWindowsDebloatCommand { get; private set; } = null!;
    public RelayCommand CancelWindowsDebloatCommand { get; private set; } = null!;
    public RelayCommand TurnOnAndroidDebloatCommand { get; private set; } = null!;
    public RelayCommand CancelAndroidDebloatCommand { get; private set; } = null!;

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

        InitializeDownloadsFeatures();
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
}
