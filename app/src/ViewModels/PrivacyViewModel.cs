// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v8.2 M8 / v7 §18 Privacy &amp; data: the real paths FPM writes with their retention, plus
/// confirmed clears of FPM's own records. Nothing here can touch a user document.
/// </summary>
public sealed class PrivacyViewModel : ObservableObject
{
    private readonly IPrivacyDataService _service;
    private readonly IUserConfirmationService _confirmation;
    private readonly IToolLauncher _launcher;

    private string _dataRootText = string.Empty;
    private string _modeText = string.Empty;
    private string _modeReason = string.Empty;
    private string _networkText = string.Empty;
    private string _notStoredText = string.Empty;
    private string _statusMessage = "Press Refresh to read the stored paths.";

    public PrivacyViewModel(
        IPrivacyDataService service,
        IUserConfirmationService confirmation,
        IToolLauncher launcher)
    {
        _service = service;
        _confirmation = confirmation;
        _launcher = launcher;

        RefreshCommand = new RelayCommand(Refresh);
        OpenDataFolderCommand = new RelayCommand(() => _launcher.OpenFolder(_dataRootText));
        ClearLogsCommand = new RelayCommand(ClearLogs);
        ClearGrowthCommand = new RelayCommand(ClearGrowth);
        ClearHistoryCommand = new RelayCommand(ClearHistory);
    }

    public ObservableCollection<DataLocationStatus> Locations { get; } = new();

    public RelayCommand RefreshCommand { get; }

    public RelayCommand OpenDataFolderCommand { get; }

    public RelayCommand ClearLogsCommand { get; }

    public RelayCommand ClearGrowthCommand { get; }

    public RelayCommand ClearHistoryCommand { get; }

    public string DataRootText
    {
        get => _dataRootText;
        private set => SetProperty(ref _dataRootText, value);
    }

    public string ModeText
    {
        get => _modeText;
        private set => SetProperty(ref _modeText, value);
    }

    public string ModeReason
    {
        get => _modeReason;
        private set => SetProperty(ref _modeReason, value);
    }

    public string NetworkText
    {
        get => _networkText;
        private set => SetProperty(ref _networkText, value);
    }

    public string NotStoredText
    {
        get => _notStoredText;
        private set => SetProperty(ref _notStoredText, value);
    }

    public string StatusMessage
    {
        get => _statusMessage;
        private set => SetProperty(ref _statusMessage, value);
    }

    public void Refresh()
    {
        PrivacyReport report = _service.Inspect();

        DataRootText = report.DataRoot;
        ModeText = report.ModeText;
        ModeReason = report.ModeReason;
        NetworkText = report.NetworkText;
        NotStoredText = report.NotStoredText;

        Locations.Clear();
        foreach (DataLocationStatus location in report.Locations)
        {
            Locations.Add(location);
        }

        StatusMessage = report.LocationCountText;
    }

    private void ClearLogs()
    {
        if (!_confirmation.Confirm(
                "Delete FPM's log files?",
                "This removes only FPM's own log files under the data folder. " +
                "Nothing else on this PC is touched."))
        {
            return;
        }

        Finish(_service.ClearLogs());
    }

    private void ClearGrowth()
    {
        if (!_confirmation.Confirm(
                "Clear growth snapshots?",
                "This removes the stored free-space readings used by the Growth watch forecast. " +
                "Files and settings are untouched."))
        {
            return;
        }

        Finish(_service.ClearGrowthSnapshots());
    }

    private void ClearHistory()
    {
        if (!_confirmation.Confirm(
                "Clear cleanup history?",
                "This removes the list of past cleanup runs. Exported reports and logs stay."))
        {
            return;
        }

        Finish(_service.ClearCleanupHistory());
    }

    private void Finish(OperationResult result)
    {
        StatusMessage = result.Message;
        Refresh();
    }
}
