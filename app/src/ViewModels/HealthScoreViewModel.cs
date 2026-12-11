// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §9 Health Score card. It shows the deterministic score, the band word and every deduction with
/// its explanation; until a reading arrives it shows no number rather than a guess.
/// </summary>
public sealed class HealthScoreViewModel : ObservableObject
{
    private readonly IHealthScoreService _service;
    private readonly IAppLogger _logger;

    private bool _loaded;
    private bool _isBusy;
    private string _scoreText = "--";
    private string _bandWord = "Not scored yet";
    private string _summaryText = "The score is built from this PC's own readings.";
    private string _message = "Refresh to calculate the score from the current readings.";
    private string _statusMessage = string.Empty;

    public HealthScoreViewModel(IHealthScoreService service, IAppLogger logger)
    {
        _service = service;
        _logger = logger;
        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
    }

    public ObservableCollection<HealthFactor> Factors { get; } = new();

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

    public string ScoreText
    {
        get => _scoreText;
        private set => SetProperty(ref _scoreText, value);
    }

    public string BandWord
    {
        get => _bandWord;
        private set => SetProperty(ref _bandWord, value);
    }

    public string SummaryText
    {
        get => _summaryText;
        private set => SetProperty(ref _summaryText, value);
    }

    public string Message
    {
        get => _message;
        private set => SetProperty(ref _message, value);
    }

    public string StatusMessage
    {
        get => _statusMessage;
        private set => SetProperty(ref _statusMessage, value);
    }

    public bool HasFactors => Factors.Count > 0;

    public bool HasDeductions => Factors.Any(factor => factor.Deduction > 0);

    public async Task LoadAsync()
    {
        if (_loaded)
        {
            return;
        }

        _loaded = true;
        await RefreshAsync();
    }

    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            HealthScoreReport report = await _service.EvaluateAsync();
            Apply(report);
            StatusMessage = "Health score refreshed.";
        }
        catch (Exception ex)
        {
            _logger.Error("The health score could not be calculated.", ex);
            StatusMessage = $"The health score could not be calculated: {ex.Message}";
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void Apply(HealthScoreReport report)
    {
        ScoreText = report.ScoreText;
        BandWord = report.BandWord;
        SummaryText = report.SummaryText;
        Message = report.Message;

        Factors.Clear();
        foreach (HealthFactor factor in report.Factors)
        {
            Factors.Add(factor);
        }

        OnPropertyChanged(nameof(HasFactors));
        OnPropertyChanged(nameof(HasDeductions));
    }
}
