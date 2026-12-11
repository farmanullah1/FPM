// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

public sealed partial class StorageViewModel
{
    public IReadOnlyList<CleanupScheduleCadence> CleanupScheduleCadences { get; } =
        Enum.GetValues<CleanupScheduleCadence>();

    public IReadOnlyList<DayOfWeek> CleanupScheduleWeekDays { get; } =
        Enum.GetValues<DayOfWeek>();

    public IReadOnlyList<int> CleanupScheduleMonthDays { get; } =
        Enumerable.Range(1, 31).ToArray();

    public RelayCommand ApplyCleanupScheduleTimeCommand { get; private set; } = null!;
    public RelayCommand<string> PauseCleanupScheduleCommand { get; private set; } = null!;
    public RelayCommand ResumeCleanupScheduleCommand { get; private set; } = null!;
    public RelayCommand SkipNextCleanupRunCommand { get; private set; } = null!;
    public AsyncRelayCommand RunScheduledScanNowCommand { get; private set; } = null!;

    private bool _cleanupScheduleCadenceInitialising;
    private string _cleanupScheduleTimeText = "09:00";
    private string _cleanupScheduleStatusText =
        "Preview only: FPM does not create or edit a Windows task.";
    private string _cleanupScheduleNextRunText = "No next run.";
    private string _cleanupScheduleSummary = "Off. Scheduled scans never execute cleanup.";
    private string _cleanupSchedulePausedText = string.Empty;
    private DayOfWeek _cleanupScheduleWeeklyDay;
    private int _cleanupScheduleMonthlyDay = 1;
    private bool _cleanupScheduleScanOnly = true;

    public CleanupScheduleCadence CleanupScheduleCadence
    {
        get => _settings.Current.CleanupSchedule.Cadence;
        set
        {
            if (_cleanupScheduleCadenceInitialising ||
                _settings.Current.CleanupSchedule.Cadence == value)
            {
                return;
            }

            _settings.Current.CleanupSchedule.Cadence = value;
            SaveCleanupSchedule("Cleanup schedule cadence changed.");
        }
    }

    public string CleanupScheduleTimeText
    {
        get => _cleanupScheduleTimeText;
        set => SetProperty(ref _cleanupScheduleTimeText, value);
    }

    public DayOfWeek CleanupScheduleWeeklyDay
    {
        get => _cleanupScheduleWeeklyDay;
        set
        {
            if (_cleanupScheduleWeeklyDay == value)
            {
                return;
            }

            _cleanupScheduleWeeklyDay = value;
            _settings.Current.CleanupSchedule.WeeklyDay = value;
            OnPropertyChanged();
            SaveCleanupSchedule("Weekly cleanup day changed.");
        }
    }

    public int CleanupScheduleMonthlyDay
    {
        get => _cleanupScheduleMonthlyDay;
        set
        {
            if (_cleanupScheduleMonthlyDay == value || value is < 1 or > 31)
            {
                return;
            }

            _cleanupScheduleMonthlyDay = value;
            _settings.Current.CleanupSchedule.MonthlyDay = value;
            OnPropertyChanged();
            SaveCleanupSchedule("Monthly cleanup day changed.");
        }
    }

    public bool CleanupScheduleScanOnly
    {
        get => _cleanupScheduleScanOnly;
        set
        {
            if (_cleanupScheduleScanOnly == value)
            {
                return;
            }

            _cleanupScheduleScanOnly = value;
            _settings.Current.CleanupSchedule.ScanOnly = value;
            OnPropertyChanged();
            SaveCleanupSchedule(value
                ? "Scheduled runs are scan-only."
                : "Scheduled runs would request review before any cleanup.");
        }
    }

    public string CleanupScheduleStatusText
    {
        get => _cleanupScheduleStatusText;
        private set => SetProperty(ref _cleanupScheduleStatusText, value);
    }

    public string CleanupScheduleNextRunText
    {
        get => _cleanupScheduleNextRunText;
        private set => SetProperty(ref _cleanupScheduleNextRunText, value);
    }

    public string CleanupScheduleSummary
    {
        get => _cleanupScheduleSummary;
        private set => SetProperty(ref _cleanupScheduleSummary, value);
    }

    public string CleanupSchedulePausedText
    {
        get => _cleanupSchedulePausedText;
        private set => SetProperty(ref _cleanupSchedulePausedText, value);
    }

    public string CleanupScheduleLastRunText =>
        _settings.Current.CleanupSchedule.LastRunUtc is { } lastRun
            ? $"Last scan run: {lastRun.ToLocalTime():yyyy-MM-dd HH:mm} (local)."
            : "No scheduled scan has run yet.";

    public string CleanupScheduleCategoriesText =>
        "Categories: all measured Cleanup Center rules; no free-form paths.";

    public bool IsCleanupScheduleEnabled => _settings.Current.CleanupSchedule.IsEnabled;
    public bool IsCleanupScheduleWeekly => _settings.Current.CleanupSchedule.Cadence ==
                                           CleanupScheduleCadence.Weekly;
    public bool IsCleanupScheduleMonthly => _settings.Current.CleanupSchedule.Cadence ==
                                            CleanupScheduleCadence.Monthly;
    public bool IsCleanupSchedulePaused => _settings.Current.CleanupSchedule.PausedUntilUtc is not null;

    private void InitializeCleanupSchedule()
    {
        ApplyCleanupScheduleTimeCommand = new RelayCommand(ApplyCleanupScheduleTime);
        PauseCleanupScheduleCommand = new RelayCommand<string>(PauseCleanupSchedule);
        ResumeCleanupScheduleCommand = new RelayCommand(ResumeCleanupSchedule, () => IsCleanupSchedulePaused);
        SkipNextCleanupRunCommand = new RelayCommand(SkipNextCleanupRun, () => IsCleanupScheduleEnabled);
        RunScheduledScanNowCommand = new AsyncRelayCommand(
            RunScheduledScanNowAsync,
            () => IsCleanupScheduleEnabled && !IsBusy);

        RefreshCleanupSchedule();
    }

    private void ApplyCleanupScheduleTime()
    {
        if (!CleanupScheduleCalculator.TryParseTime(
                CleanupScheduleTimeText,
                out int hour,
                out int minute))
        {
            CleanupScheduleStatusText = "Enter the time as HH:mm, for example 09:30.";
            return;
        }

        _settings.Current.CleanupSchedule.Hour = hour;
        _settings.Current.CleanupSchedule.Minute = minute;
        CleanupScheduleTimeText = CleanupScheduleCalculator.FormatTime(hour, minute);
        SaveCleanupSchedule("Cleanup schedule time changed.");
    }

    private void PauseCleanupSchedule(string? hoursText)
    {
        if (!int.TryParse(hoursText, out int hours) || hours is < 1 or > 168)
        {
            return;
        }

        _settings.Current.CleanupSchedule.PausedUntilUtc = DateTime.UtcNow.AddHours(hours);
        SaveCleanupSchedule($"Cleanup preview paused for {hours} hour(s).");
    }

    private void ResumeCleanupSchedule()
    {
        _settings.Current.CleanupSchedule.PausedUntilUtc = null;
        SaveCleanupSchedule("Cleanup preview resumed.");
    }

    private void SkipNextCleanupRun()
    {
        if (!IsCleanupScheduleEnabled)
        {
            return;
        }

        _settings.Current.CleanupSchedule.SkipNext = true;
        SaveCleanupSchedule("The next cleanup preview run will be skipped.");
    }

    private async Task RunScheduledScanNowAsync()
    {
        if (IsBusy)
        {
            return;
        }

        CleanupScheduleStatusText = "Running a read-only cleanup scan…";
        await ScanCleanupAsync();

        _settings.Current.CleanupSchedule.LastRunUtc = DateTime.UtcNow;
        _settings.Current.CleanupSchedule.SkipNext = false;
        _settings.Save();
        RefreshCleanupSchedule();
        CleanupScheduleStatusText = "Scan finished. Review the candidates before approving cleanup.";
    }

    private void SaveCleanupSchedule(string status)
    {
        _settings.Save();
        CleanupScheduleStatusText = status;
        RefreshCleanupSchedule();
    }

    private void RefreshCleanupSchedule()
    {
        if (_settings.Current.CleanupSchedule is null)
        {
            _settings.Current.CleanupSchedule = new CleanupScheduleSettings();
        }

        CleanupScheduleSettings schedule = _settings.Current.CleanupSchedule;

        _cleanupScheduleCadenceInitialising = true;
        OnPropertyChanged(nameof(CleanupScheduleCadence));
        _cleanupScheduleCadenceInitialising = false;

        _cleanupScheduleWeeklyDay = schedule.WeeklyDay;
        _cleanupScheduleMonthlyDay = schedule.MonthlyDay;
        _cleanupScheduleScanOnly = schedule.ScanOnly;
        CleanupScheduleTimeText = CleanupScheduleCalculator.FormatTime(schedule.Hour, schedule.Minute);
        OnPropertyChanged(nameof(CleanupScheduleWeeklyDay));
        OnPropertyChanged(nameof(CleanupScheduleMonthlyDay));
        OnPropertyChanged(nameof(CleanupScheduleScanOnly));
        OnPropertyChanged(nameof(IsCleanupScheduleEnabled));
        OnPropertyChanged(nameof(IsCleanupScheduleWeekly));
        OnPropertyChanged(nameof(IsCleanupScheduleMonthly));
        OnPropertyChanged(nameof(IsCleanupSchedulePaused));
        OnPropertyChanged(nameof(CleanupScheduleLastRunText));
        OnPropertyChanged(nameof(CleanupScheduleCategoriesText));

        DateTime? nextRun = CleanupScheduleCalculator.GetNextRun(schedule, DateTime.Now);
        string time = CleanupScheduleCalculator.FormatTime(schedule.Hour, schedule.Minute);
        string cadence = schedule.Cadence.ToString();

        CleanupScheduleSummary = schedule.IsEnabled
            ? $"{cadence} at {time} (local) · " +
              (schedule.ScanOnly ? "scan only" : "review before any cleanup")
            : "Off. Scheduled scans never execute cleanup.";
        CleanupScheduleNextRunText = nextRun is null
            ? "No next run."
            : $"Next preview: {nextRun.Value:yyyy-MM-dd HH:mm} (local).";
        CleanupSchedulePausedText = schedule.PausedUntilUtc is { } paused
            ? $"Paused until {paused.ToLocalTime():yyyy-MM-dd HH:mm} (local)."
            : string.Empty;

        ResumeCleanupScheduleCommand.NotifyCanExecuteChanged();
        SkipNextCleanupRunCommand.NotifyCanExecuteChanged();
        RunScheduledScanNowCommand.NotifyCanExecuteChanged();
    }
}
