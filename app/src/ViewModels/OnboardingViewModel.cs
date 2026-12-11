// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// First-run choices. Nothing is applied until Finish; Skip only records that onboarding was
/// dismissed. The schedule choice feeds the existing local preview, never a Windows task.
/// </summary>
public sealed class OnboardingViewModel : ObservableObject
{
    private readonly ISettingsService _settings;
    private readonly IThemeService _theme;
    private readonly IFloatingToolbarHost _toolbar;
    private readonly IAppLogger _logger;
    private bool _completed;
    private ThemeOption _selectedTheme;
    private bool _showFloatingToolbar;
    private CleanupScheduleCadence _scheduleCadence;

    public OnboardingViewModel(
        ISettingsService settings,
        IThemeService theme,
        IFloatingToolbarHost toolbar,
        IAppLogger logger)
    {
        _settings = settings;
        _theme = theme;
        _toolbar = toolbar;
        _logger = logger;

        _selectedTheme = settings.Current.Theme;
        _showFloatingToolbar = settings.Current.ShowFloatingToolbar;
        _scheduleCadence = settings.Current.CleanupSchedule.Cadence;
    }

    public IReadOnlyList<ThemeOption> ThemeOptions { get; } = new[]
    {
        ThemeOption.System,
        ThemeOption.Light,
        ThemeOption.Dark,
    };

    public IReadOnlyList<CleanupScheduleCadence> ScheduleCadences { get; } =
        Enum.GetValues<CleanupScheduleCadence>();

    public ThemeOption SelectedTheme
    {
        get => _selectedTheme;
        set => SetProperty(ref _selectedTheme, value);
    }

    public bool ShowFloatingToolbar
    {
        get => _showFloatingToolbar;
        set => SetProperty(ref _showFloatingToolbar, value);
    }

    public CleanupScheduleCadence ScheduleCadence
    {
        get => _scheduleCadence;
        set => SetProperty(ref _scheduleCadence, value);
    }

    public string CoexistenceText =>
        "FPM is independent of Microsoft PC Manager. It never edits Microsoft PC Manager's files, " +
        "registry entries or startup task, and both apps can run side by side.";

    public string PrivacyText =>
        "Settings, logs, cleanup history and quarantine stay in %LOCALAPPDATA%\\FarmanullahPCManager. " +
        "FPM has no telemetry and makes no remote calls unless you start a network action.";

    public string ScheduleText =>
        "The schedule is preview-only. It never creates a Windows task, and a scheduled scan never " +
        "approves or executes cleanup.";

    /// <summary>V8-19: true when the user chose Show me around rather than Skip.</summary>
    public bool ShowTour { get; private set; }

    /// <summary>Applies the draft choices, then asks the shell to start the coach-mark tour.</summary>
    public void FinishAndShowTour()
    {
        ShowTour = true;
        Finish();
    }

    /// <summary>Applies the chosen settings, marks onboarding complete and saves once.</summary>
    public void Finish()
    {
        if (_completed)
        {
            return;
        }

        AppSettings current = _settings.Current;
        current.Theme = SelectedTheme;
        current.ShowFloatingToolbar = ShowFloatingToolbar;
        current.CleanupSchedule.Cadence = ScheduleCadence;
        current.CleanupSchedule.ScanOnly = true;
        current.OnboardingCompleted = true;
        _settings.Save();

        _theme.Apply(SelectedTheme);

        try
        {
            if (ShowFloatingToolbar)
            {
                _toolbar.Show();
            }
            else
            {
                _toolbar.Hide();
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Onboarding could not apply the toolbar choice.", ex);
        }

        _completed = true;
    }

    /// <summary>Dismisses onboarding without applying any draft choices.</summary>
    public void Skip()
    {
        if (_completed)
        {
            return;
        }

        _settings.Current.OnboardingCompleted = true;
        _settings.Save();
        _completed = true;
    }
}
