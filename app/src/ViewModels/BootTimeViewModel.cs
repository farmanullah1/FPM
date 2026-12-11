// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §16.4 boot-time card on the Apps page. It reads Windows' own boot diagnostics on demand,
/// keeps the newest samples and labels every state (measured, none recorded, unavailable) instead of
/// estimating a duration.
/// </summary>
public sealed class BootTimeViewModel : ObservableObject
{
    private const int HistoryDepth = 5;

    private readonly IBootTimeReader _reader;
    private readonly IAppLogger _logger;

    private BootTimeReport _report = BootTimeReport.Empty;
    private bool _isBusy;
    private bool _loaded;

    public BootTimeViewModel(IBootTimeReader reader, IAppLogger logger)
    {
        _reader = reader;
        _logger = logger;
        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
    }

    public ObservableCollection<BootPerformanceSample> Samples { get; } = new();

    public AsyncRelayCommand RefreshCommand { get; }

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

    public string StatusText => _report.Message;

    public string AvailabilityText => _report.Availability switch
    {
        BootTimeAvailability.Measured => "Measured",
        BootTimeAvailability.NoEvents => "Nothing recorded yet",
        _ => "Unavailable",
    };

    public string LastBootText => _report.LastBootText;

    public string AverageText => _report.AverageText;

    public string TrendText => _report.TrendText;

    public bool HasSamples => _report.HasSamples;

    /// <summary>
    /// Per-app startup impact is not measured by Windows diagnostics, so FPM shows none rather than
    /// presenting an estimate as a measurement.
    /// </summary>
    public string SourceText =>
        "Measured from Windows diagnostics events (ID 100). Per-app startup impact is not measured, so none is shown.";

    public Task EnsureLoadedAsync() => _loaded ? Task.CompletedTask : RefreshAsync();

    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            await Task.Yield();
            BootTimeReadResult result = _reader.ReadRecent(HistoryDepth);
            Apply(BootTimeAnalyzer.Build(result.Samples, HistoryDepth, result.Error));
            _loaded = true;
        }
        catch (Exception ex)
        {
            _logger.Error("Boot time could not be read.", ex);
            Apply(BootTimeAnalyzer.Build(
                null,
                HistoryDepth,
                $"Boot time could not be read: {ex.Message}"));
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void Apply(BootTimeReport report)
    {
        _report = report;

        Samples.Clear();
        foreach (BootPerformanceSample sample in report.Samples)
        {
            Samples.Add(sample);
        }

        OnPropertyChanged(nameof(StatusText));
        OnPropertyChanged(nameof(AvailabilityText));
        OnPropertyChanged(nameof(LastBootText));
        OnPropertyChanged(nameof(AverageText));
        OnPropertyChanged(nameof(TrendText));
        OnPropertyChanged(nameof(HasSamples));
    }
}
