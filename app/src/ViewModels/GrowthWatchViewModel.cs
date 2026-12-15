// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.Globalization;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §14 Growth Watch card: snapshots, unusual-growth and budget alerts, and a low-space forecast
/// shown only when the stored samples support it. Every alert is text-only.
/// </summary>
public sealed class GrowthWatchViewModel : ObservableObject
{
    private readonly IGrowthWatchService _service;
    private readonly IToolLauncher _launcher;
    private readonly IUserConfirmationService _confirmation;
    private readonly IAppLogger _logger;

    private bool _loaded;
    private bool _isBusy;
    private bool _isPaused;
    private VolumeGrowthRow? _selectedVolume;
    private string _minimumFreeText = "10";
    private string _budgetUsedText = "0";
    private string _statusMessage = string.Empty;
    private string _snapshotText = "No snapshot has been stored yet.";
    private string _alertsText = "No alerts.";
    private string _exportFolder = string.Empty;

    public GrowthWatchViewModel(
        IGrowthWatchService service,
        IToolLauncher launcher,
        IUserConfirmationService confirmation,
        IAppLogger logger)
    {
        _service = service;
        _launcher = launcher;
        _confirmation = confirmation;
        _logger = logger;

        RefreshCommand = new AsyncRelayCommand(() => RefreshAsync(recordSnapshot: false), () => !IsBusy);
        ClearHistoryCommand = new RelayCommand(ClearHistory);
        ExportCommand = new RelayCommand(Export);
        OpenExportFolderCommand = new RelayCommand(OpenExportFolder);
        SetRetentionCommand = new RelayCommand<string>(SetRetention);
        ApplyLimitsCommand = new RelayCommand(ApplyLimits, () => SelectedVolume is not null);
    }

    public ObservableCollection<VolumeGrowthRow> Volumes { get; } = new();

    public AsyncRelayCommand RefreshCommand { get; }
    public RelayCommand ClearHistoryCommand { get; }
    public RelayCommand ExportCommand { get; }
    public RelayCommand OpenExportFolderCommand { get; }
    public RelayCommand<string> SetRetentionCommand { get; }
    public RelayCommand ApplyLimitsCommand { get; }

    public bool IsBusy
    {
        get => _isBusy;
        private set
        {
            if (SetProperty(ref _isBusy, value))
            {
                RefreshCommand.NotifyCanExecuteChanged();
            }
        }
    }

    /// <summary>Pause stops new snapshots; stored history and forecasts stay visible.</summary>
    public bool IsPaused
    {
        get => _isPaused;
        set
        {
            if (SetProperty(ref _isPaused, value))
            {
                _service.SetPaused(value);
                StatusMessage = value
                    ? "Snapshot recording paused. Stored history stays available."
                    : "Snapshot recording resumed.";
            }
        }
    }

    public VolumeGrowthRow? SelectedVolume
    {
        get => _selectedVolume;
        set
        {
            if (!SetProperty(ref _selectedVolume, value))
            {
                return;
            }

            ApplyLimitsCommand.NotifyCanExecuteChanged();

            if (value is null)
            {
                return;
            }

            _minimumFreeGb = value.Limits.MinimumFreeGb;
            _budgetUsedGb = value.Limits.BudgetUsedGb;
            MinimumFreeText = _minimumFreeGb.ToString("0.#", CultureInfo.CurrentCulture);
            BudgetUsedText = _budgetUsedGb.ToString("0.#", CultureInfo.CurrentCulture);
        }
    }

    public string MinimumFreeText
    {
        get => _minimumFreeText;
        set => SetProperty(ref _minimumFreeText, value);
    }

    public string BudgetUsedText
    {
        get => _budgetUsedText;
        set => SetProperty(ref _budgetUsedText, value);
    }

    public string StatusMessage
    {
        get => _statusMessage;
        private set => SetProperty(ref _statusMessage, value);
    }

    public string SnapshotText
    {
        get => _snapshotText;
        private set => SetProperty(ref _snapshotText, value);
    }

    public string AlertsText
    {
        get => _alertsText;
        private set => SetProperty(ref _alertsText, value);
    }

    public string ExportFolderText => string.IsNullOrEmpty(_exportFolder)
        ? "Exports stay in the data folder."
        : _exportFolder;

    public bool HasAlerts => !string.Equals(AlertsText, "No alerts.", StringComparison.Ordinal);

    private double _minimumFreeGb = 10;
    private double _budgetUsedGb;

    public async Task LoadAsync()
    {
        if (_loaded)
        {
            return;
        }

        _loaded = true;
        _isPaused = _service.IsPaused;
        OnPropertyChanged(nameof(IsPaused));
        await RefreshAsync(recordSnapshot: true);
    }

    public async Task RefreshAsync(bool recordSnapshot)
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            StorageGrowthReport report = await _service.GetReportAsync(recordSnapshot);
            Volumes.Clear();

            foreach (VolumeGrowthRow row in report.Volumes)
            {
                Volumes.Add(row);
            }

            SnapshotText = report.IsAvailable
                ? report.Message
                : $"Unavailable: {report.UnavailableReason}";

            string[] alerts = report.Alerts.ToArray();
            AlertsText = alerts.Length == 0
                ? "No alerts."
                : string.Join(Environment.NewLine, alerts);
            OnPropertyChanged(nameof(HasAlerts));

            StatusMessage = report.IsAvailable ? "Growth watch refreshed." : SnapshotText;
            SelectedVolume ??= Volumes.FirstOrDefault();
        }
        catch (Exception ex)
        {
            _logger.Error("Growth watch refresh failed.", ex);
            StatusMessage = $"Growth watch could not refresh: {ex.Message}";
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void SetRetention(string? value)
    {
        if (!int.TryParse(value, out int days))
        {
            return;
        }

        SnapshotRetention retention = days switch
        {
            0 => SnapshotRetention.Unlimited,
            7 => SnapshotRetention.Days7,
            90 => SnapshotRetention.Days90,
            _ => SnapshotRetention.Days30,
        };

        _service.SetRetention(retention);
        StatusMessage = retention == SnapshotRetention.Unlimited
            ? "Retention set to unlimited."
            : $"Retention set to {days} days.";
        _ = RefreshAsync(recordSnapshot: false);
    }

    private void ApplyLimits()
    {
        if (SelectedVolume is null)
        {
            return;
        }

        if (!double.TryParse(MinimumFreeText, NumberStyles.Float, CultureInfo.CurrentCulture, out double minimum) ||
            !double.TryParse(BudgetUsedText, NumberStyles.Float, CultureInfo.CurrentCulture, out double budget) ||
            minimum < 0 ||
            budget < 0)
        {
            StatusMessage = "Enter the minimum free GB and budget as positive numbers.";
            return;
        }

        _minimumFreeGb = minimum;
        _budgetUsedGb = budget;
        _service.SetLimits(SelectedVolume.Name, minimum, budget);
        StatusMessage = $"Limits saved for {SelectedVolume.Name}.";
        _ = RefreshAsync(recordSnapshot: false);
    }

    private void ClearHistory()
    {
        if (!_confirmation.Confirm(
                "Clear growth history?",
                "This removes only FPM's stored free-space snapshots. Files are never touched."))
        {
            return;
        }

        _service.ClearHistory();
        StatusMessage = "Growth history cleared.";
        _ = RefreshAsync(recordSnapshot: false);
    }

    private void Export()
    {
        try
        {
            string path = _service.Export();
            _exportFolder = Path.GetDirectoryName(path) ?? string.Empty;
            OnPropertyChanged(nameof(ExportFolderText));
            StatusMessage = $"Exported to {path}";
        }
        catch (Exception ex)
        {
            _logger.Error("Growth watch export failed.", ex);
            StatusMessage = $"Export failed: {ex.Message}";
        }
    }

    private void OpenExportFolder()
    {
        if (string.IsNullOrEmpty(_exportFolder))
        {
            try
            {
                _exportFolder = Path.GetDirectoryName(_service.Export()) ?? string.Empty;
                OnPropertyChanged(nameof(ExportFolderText));
            }
            catch (Exception ex)
            {
                _logger.Error("Growth watch export folder could not be resolved.", ex);
                StatusMessage = $"The export folder is unavailable: {ex.Message}";
                return;
            }
        }

        _launcher.OpenFolder(_exportFolder);
    }
}
