// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §16.3 Quiet/Focus mode card: local quiet hours plus the full-screen preference, with a status
/// line that says why FPM is or is not quiet. Nothing here schedules or pauses a Windows task.
/// </summary>
public sealed partial class SettingsViewModel
{
    public RelayCommand ApplyQuietHoursCommand { get; private set; } = null!;
    public RelayCommand RefreshQuietModeCommand { get; private set; } = null!;

    private string _quietHoursStartText = "22:00";
    private string _quietHoursEndText = "07:00";
    private string _quietModeStatusText = string.Empty;

    public bool IsQuietModeEnabled
    {
        get => _settings.Current.QuietMode.IsEnabled;
        set
        {
            if (_settings.Current.QuietMode.IsEnabled == value)
            {
                return;
            }

            _settings.Current.QuietMode.IsEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            RefreshQuietModeStatus();
            StatusMessage = value ? "Quiet mode enabled." : "Quiet mode disabled.";
        }
    }

    public bool IsQuietDuringFullscreen
    {
        get => _settings.Current.QuietMode.QuietDuringFullscreen;
        set
        {
            if (_settings.Current.QuietMode.QuietDuringFullscreen == value)
            {
                return;
            }

            _settings.Current.QuietMode.QuietDuringFullscreen = value;
            _settings.Save();
            OnPropertyChanged();
            RefreshQuietModeStatus();
            StatusMessage = value
                ? "FPM stays quiet while a full-screen app runs."
                : "Full-screen apps no longer trigger quiet mode.";
        }
    }

    /// <summary>Quiet-hours start as HH:mm; it is validated by Apply, never on each keystroke.</summary>
    public string QuietHoursStartText
    {
        get => _quietHoursStartText;
        set => SetProperty(ref _quietHoursStartText, value);
    }

    public string QuietHoursEndText
    {
        get => _quietHoursEndText;
        set => SetProperty(ref _quietHoursEndText, value);
    }

    public string QuietModeStatusText
    {
        get => _quietModeStatusText;
        private set => SetProperty(ref _quietModeStatusText, value);
    }

    private void InitializeQuietMode()
    {
        ApplyQuietHoursCommand = new RelayCommand(ApplyQuietHours);
        RefreshQuietModeCommand = new RelayCommand(RefreshQuietModeStatus);

        QuietModeSettings quiet = _settings.Current.QuietMode;
        QuietHoursStartText = CleanupScheduleCalculator.FormatTime(quiet.StartHour, quiet.StartMinute);
        QuietHoursEndText = CleanupScheduleCalculator.FormatTime(quiet.EndHour, quiet.EndMinute);
        RefreshQuietModeStatus();
    }

    private void ApplyQuietHours()
    {
        if (!CleanupScheduleCalculator.TryParseTime(
                QuietHoursStartText,
                out int startHour,
                out int startMinute) ||
            !CleanupScheduleCalculator.TryParseTime(
                QuietHoursEndText,
                out int endHour,
                out int endMinute))
        {
            QuietModeStatusText = "Enter both times as HH:mm, for example 22:00 and 07:00.";
            return;
        }

        if (startHour == endHour && startMinute == endMinute)
        {
            QuietModeStatusText = "The quiet window needs different start and end times.";
            return;
        }

        QuietModeSettings quiet = _settings.Current.QuietMode;
        quiet.StartHour = startHour;
        quiet.StartMinute = startMinute;
        quiet.EndHour = endHour;
        quiet.EndMinute = endMinute;
        _settings.Save();

        QuietHoursStartText = CleanupScheduleCalculator.FormatTime(startHour, startMinute);
        QuietHoursEndText = CleanupScheduleCalculator.FormatTime(endHour, endMinute);
        StatusMessage = "Quiet hours updated.";
        RefreshQuietModeStatus();
    }

    private void RefreshQuietModeStatus()
    {
        QuietModeSettings quiet = _settings.Current.QuietMode;
        if (!quiet.IsEnabled)
        {
            QuietModeStatusText = "Off. FPM notifications are shown at any time.";
            return;
        }

        if (!quiet.IsValid)
        {
            QuietModeStatusText = "The quiet window is invalid, so quiet mode is inactive.";
            return;
        }

        string window =
            $"{CleanupScheduleCalculator.FormatTime(quiet.StartHour, quiet.StartMinute)}–" +
            CleanupScheduleCalculator.FormatTime(quiet.EndHour, quiet.EndMinute);

        QuietModeStatusText = _quietMode.Evaluate(DateTime.Now) switch
        {
            { Trigger: QuietModeTrigger.FullscreenApp } =>
                "Quiet now: a full-screen app or presentation is running. Notifications are held.",
            { Trigger: QuietModeTrigger.QuietHours } =>
                $"Quiet now: inside quiet hours ({window}). Notifications are held.",
            _ => $"Active: outside quiet hours ({window}). Notifications are shown.",
        };
    }
}
