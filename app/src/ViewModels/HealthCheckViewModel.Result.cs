// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using PCManager.Core.Health;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>
/// §7.1 result state: the verdict above seven measured cards, the report tab with the score and its
/// deductions, and the last-check record the Home card reads. The ticked cards and the Optimize
/// handoff to the consolidated review live in <c>HealthCheckViewModel.Optimize.cs</c> (V8-06c2).
/// </summary>
public sealed partial class HealthCheckViewModel
{
    private HealthCheckReport? _report;
    private HealthScoreReport? _score;
    private HealthVerdict _verdict = HealthVerdict.For(
        new HealthCheckReport(Array.Empty<HealthCheckStageResult>(), false, true), null, 0);

    private bool _isReportSelected;
    private string _verdictTitle = string.Empty;
    private string _verdictSubtitle = string.Empty;
    private string _verdictBadge = string.Empty;
    private string _scoreText = "--";
    private string _scoreBandText = "Not scored yet";
    private string _scoreMessage = "The score is built from this PC's own readings.";
    private string _checkDateText = string.Empty;
    private string _previousCheckText = string.Empty;
    private string _exportText = string.Empty;

    public ObservableCollection<HealthResultCardViewModel> Cards { get; } = new();

    public ObservableCollection<HealthFactor> Factors { get; } = new();

    public RelayCommand ShowReportCommand { get; }

    public RelayCommand ShowSummaryCommand { get; }

    public RelayCommand ExportMarkdownCommand { get; }

    /// <summary>Result and running panels are alternatives; the Report tab replaces both.</summary>
    public bool IsResultVisible => HasFinished && !IsReportSelected;

    public bool IsReportVisible => IsReportSelected;

    public bool IsRunningVisible => !HasFinished && !IsReportSelected;

    /// <summary>True when the Report tab is selected: the rail pill follows it.</summary>
    public bool IsReportSelected
    {
        get => _isReportSelected;
        private set
        {
            if (SetProperty(ref _isReportSelected, value))
            {
                OnPropertyChanged(nameof(IsResultVisible));
                OnPropertyChanged(nameof(IsReportVisible));
                OnPropertyChanged(nameof(IsRunningVisible));
            }
        }
    }

    public string VerdictTitle
    {
        get => _verdictTitle;
        private set => SetProperty(ref _verdictTitle, value);
    }

    public string VerdictSubtitle
    {
        get => _verdictSubtitle;
        private set => SetProperty(ref _verdictSubtitle, value);
    }

    /// <summary>Never colour alone: the badge always spells the verdict out.</summary>
    public string VerdictBadge
    {
        get => _verdictBadge;
        private set => SetProperty(ref _verdictBadge, value);
    }

    public bool ShowsAttentionBadge => _verdict.ShowsAttentionBadge;

    public string ScoreText
    {
        get => _scoreText;
        private set => SetProperty(ref _scoreText, value);
    }

    public string ScoreBandText
    {
        get => _scoreBandText;
        private set => SetProperty(ref _scoreBandText, value);
    }

    public string ScoreMessage
    {
        get => _scoreMessage;
        private set => SetProperty(ref _scoreMessage, value);
    }

    public string CheckDateText
    {
        get => _checkDateText;
        private set => SetProperty(ref _checkDateText, value);
    }

    public string PreviousCheckText
    {
        get => _previousCheckText;
        private set => SetProperty(ref _previousCheckText, value);
    }

    public string ExportText
    {
        get => _exportText;
        private set => SetProperty(ref _exportText, value);
    }

    public bool HasCards => Cards.Count > 0;

    public bool HasFactors => Factors.Count > 0;

    /// <summary>Builds the cards and score once a run ends; also used by a failed run's partial report.</summary>
    private async Task ApplyResultAsync(HealthCheckReport? report)
    {
        _report = report ?? PartialReport();

        Cards.Clear();
        foreach (HealthResultCard card in HealthResultCard.Build(_report))
        {
            Cards.Add(new HealthResultCardViewModel(card, OnCardSelectionChanged));
        }

        OnPropertyChanged(nameof(HasCards));
        RaiseOptimizeProperties();

        // The previous check is described before this one overwrites the record.
        PreviousCheckText = DescribePreviousCheck();

        try
        {
            _score = await _scores.EvaluateAsync();
        }
        catch (Exception ex)
        {
            _score = null;
            _logger.Error("The health score could not be read for the report.", ex);
        }

        ApplyScore(_score);

        _verdict = HealthVerdict.For(_report, _score, Cards.Count(card => card.IsProblem));
        VerdictTitle = _verdict.Title;
        VerdictSubtitle = _verdict.Subtitle;
        VerdictBadge = _verdict.BadgeWord;
        OnPropertyChanged(nameof(ShowsAttentionBadge));

        // §7.1: the header carries the FPM-worded verdict once the run ends, not "Check complete".
        TitleText = _verdict.Title;
        SubtitleText = _verdict.Subtitle;

        CheckDateText = $"Checked {DateTime.Now:yyyy-MM-dd HH:mm}";
        SaveLastCheck(_verdict);
        ExportMarkdownCommand.NotifyCanExecuteChanged();
    }

    private HealthCheckReport PartialReport()
    {
        HealthCheckStageResult[] stages = Stages
            .Select(stage => new HealthCheckStageResult(
                stage.Stage, stage.Title, stage.Outcome, stage.Detail))
            .ToArray();

        return new HealthCheckReport(stages, Completed: false, Cancelled: true);
    }

    private void ApplyScore(HealthScoreReport? score)
    {
        Factors.Clear();

        if (score is null)
        {
            ScoreText = "--";
            ScoreBandText = "Score unavailable";
            ScoreMessage = "The health score could not be read; the cards still show the measured checks.";
        }
        else
        {
            ScoreText = score.ScoreText;
            ScoreBandText = score.BandWord;
            ScoreMessage = score.Message;

            foreach (HealthFactor factor in score.Factors)
            {
                Factors.Add(factor);
            }
        }

        OnPropertyChanged(nameof(HasFactors));
    }

    /// <summary>Home reads this record after the window closes; an incomplete run is stored as such.</summary>
    private void SaveLastCheck(HealthVerdict verdict)
    {
        if (_report is null)
        {
            return;
        }

        _settings.Current.LastHealthCheckUtc = DateTime.UtcNow;
        _settings.Current.LastHealthCheckTitle = verdict.Title;
        _settings.Current.LastHealthCheckStatus = verdict.BadgeWord;
        _settings.Save();
    }

    private string DescribePreviousCheck()
    {
        DateTime? previous = _settings.Current.LastHealthCheckUtc;

        if (previous is null)
        {
            return string.Empty;
        }

        string status = _settings.Current.LastHealthCheckStatus;
        string when = Relative(previous.Value.ToLocalTime());
        return string.IsNullOrWhiteSpace(status)
            ? $"Previous check {when}."
            : $"Previous check {when} — {status}.";
    }

    private static string Relative(DateTime local)
    {
        int days = (DateTime.Today - local.Date).Days;

        return days switch
        {
            <= 0 => $"today at {local:HH:mm}",
            1 => $"yesterday at {local:HH:mm}",
            _ => $"{days} days ago",
        };
    }

    private void ShowReport()
    {
        IsReportSelected = true;

        foreach (HealthRailItem railItem in Rail)
        {
            railItem.IsSelected = railItem.IsReport;
        }

        foreach (HealthCheckStageItem stage in Stages)
        {
            stage.IsSelected = false;
        }
    }

    private void ShowSummary()
    {
        IsReportSelected = false;

        foreach (HealthRailItem railItem in Rail)
        {
            railItem.IsSelected = !railItem.IsReport && railItem.Stage is null;
        }
    }

    /// <summary>
    /// §7.1 export: a redacted Markdown copy through the same Save dialog the other reports use.
    /// It never writes without the owner choosing a path.
    /// </summary>
    private void ExportMarkdown()
    {
        if (_report is null)
        {
            return;
        }

        var dialog = new SaveFileDialog
        {
            Title = "Export health report",
            Filter = "Markdown (*.md)|*.md",
            FileName = $"fpm-health-check-{DateTime.Now:yyyyMMdd-HHmm}.md",
            InitialDirectory = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments),
        };

        if (dialog.ShowDialog() != true)
        {
            return;
        }

        try
        {
            File.WriteAllText(
                dialog.FileName,
                HealthCheckMarkdown.Build(_report, _score, _verdict, DateTime.Now));
            ExportText = "Saved to " + dialog.FileName;
            _logger.Info("Health check report exported.");
        }
        catch (Exception ex)
        {
            ExportText = "Could not save the report: " + ex.Message;
            _logger.Error("Could not export the health check report.", ex);
        }
    }
}
