// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Health;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// §7.1 running state. The window starts the V8-06a runner on open, shows the active stage and
/// fills the seven checklist rows as answers arrive. Cancel leaves a partial report labelled
/// Incomplete; nothing in this view model changes the PC.
/// </summary>
public sealed partial class HealthCheckViewModel : ObservableObject
{
    private readonly IHealthCheckService _service;
    private readonly IHealthScoreService _scores;
    private readonly ISettingsService _settings;
    private readonly IAppLogger _logger;
    private readonly Func<bool> _animationsAllowed;
    private readonly ITrayNotificationService? _notifications;

    private CancellationTokenSource? _cancellation;
    private bool _isRunning;
    private bool _hasFinished;
    private bool _isIncomplete;
    private bool _isRailExpanded;
    private string _titleText = "Checking your PC…";
    private string _subtitleText = "Starting the seven checks…";
    private string _summaryText = string.Empty;
    private string _currentStageTitle = string.Empty;
    private double _progressPercent;

    public HealthCheckViewModel(
        IHealthCheckService service,
        IHealthScoreService scores,
        ISettingsService settings,
        IAppLogger logger,
        ITrayNotificationService? notifications = null,
        Func<bool>? animationsAllowed = null)
    {
        _service = service;
        _scores = scores;
        _settings = settings;
        _logger = logger;
        _animationsAllowed = animationsAllowed ?? (() => true);
        _notifications = notifications;

        // Each row is a real stage; the description says only what the stage reads.
        Stages = new ObservableCollection<HealthCheckStageItem>(
            new[]
            {
                new HealthCheckStageItem(0, HealthStage.PcInformation,
                    "OS build, uptime, RAM, drives and thermal", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(1, HealthStage.Network,
                    "Adapter, gateway, DNS and internet reachability", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(2, HealthStage.Space,
                    "Read-only scan of safe and caution cleanup items", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(3, HealthStage.Apps,
                    "Installed apps, sizes and rarely used candidates", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(4, HealthStage.UsageTraces,
                    "Recent items, jump lists and Run dialog history", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(5, HealthStage.Defaults,
                    "Drift from FPM's recorded default settings", !ReduceMotion && _animationsAllowed()),
                new HealthCheckStageItem(6, HealthStage.Startup,
                    "Enabled startup entries and their measured impact", !ReduceMotion && _animationsAllowed()),
            });

        Rail = new ObservableCollection<HealthRailItem>(
            new[]
            {
                new HealthRailItem("Summary", "HealthCheck", null, isSelected: true),
                new HealthRailItem("PC information", "Cpu", HealthStage.PcInformation),
                new HealthRailItem("Network", "Network", HealthStage.Network),
                new HealthRailItem("Space", "DeepCleanup", HealthStage.Space),
                new HealthRailItem("Apps", "ProcessList", HealthStage.Apps),
                new HealthRailItem("Usage traces", "History", HealthStage.UsageTraces),
                new HealthRailItem("Default settings", "Settings", HealthStage.Defaults),
                new HealthRailItem("Report", "Report", null, isReport: true),
            });

        CancelCommand = new RelayCommand(Cancel, () => IsRunning);
        CheckAgainCommand = new AsyncRelayCommand(StartAsync, () => !IsRunning);
        ToggleRailCommand = new RelayCommand(() => IsRailExpanded = !IsRailExpanded);
        SelectRailCommand = new RelayCommand<HealthRailItem>(SelectRail);
        ShowReportCommand = new RelayCommand(ShowReport);
        ShowSummaryCommand = new RelayCommand(ShowSummary);
        ExportMarkdownCommand = new RelayCommand(ExportMarkdown, () => HasFinished);
        OptimizeCommand = new RelayCommand(Optimize, () => CanOptimize);
    }

    public ObservableCollection<HealthCheckStageItem> Stages { get; }

    public ObservableCollection<HealthRailItem> Rail { get; }

    public RelayCommand CancelCommand { get; }

    public AsyncRelayCommand CheckAgainCommand { get; }

    public RelayCommand ToggleRailCommand { get; }

    public RelayCommand<HealthRailItem> SelectRailCommand { get; }

    public bool ReduceMotion => _settings.Current.ReduceMotion;

    public bool IsRunning
    {
        get => _isRunning;
        private set
        {
            if (SetProperty(ref _isRunning, value))
            {
                CancelCommand.NotifyCanExecuteChanged();
                CheckAgainCommand.NotifyCanExecuteChanged();
            }
        }
    }

    /// <summary>True once a run ended, completed or not: the header then offers Check again.</summary>
    public bool HasFinished
    {
        get => _hasFinished;
        private set
        {
            if (SetProperty(ref _hasFinished, value))
            {
                // The running and result panels are chosen by this flag; both bindings must hear it.
                OnPropertyChanged(nameof(IsResultVisible));
                OnPropertyChanged(nameof(IsRunningVisible));
            }
        }
    }

    /// <summary>Cancel, a failed stage loop or an early stop: never shown as a clean result.</summary>
    public bool IsIncomplete
    {
        get => _isIncomplete;
        private set => SetProperty(ref _isIncomplete, value);
    }

    public bool IsRailExpanded
    {
        get => _isRailExpanded;
        private set => SetProperty(ref _isRailExpanded, value);
    }

    public string TitleText
    {
        get => _titleText;
        private set => SetProperty(ref _titleText, value);
    }

    public string SubtitleText
    {
        get => _subtitleText;
        private set => SetProperty(ref _subtitleText, value);
    }

    public string SummaryText
    {
        get => _summaryText;
        private set => SetProperty(ref _summaryText, value);
    }

    public string CurrentStageTitle
    {
        get => _currentStageTitle;
        private set => SetProperty(ref _currentStageTitle, value);
    }

    /// <summary>0–100 over seven known stages, so the hairline is determinate, never a guess.</summary>
    public double ProgressPercent
    {
        get => _progressPercent;
        private set => SetProperty(ref _progressPercent, value);
    }

    public int AnsweredCount => Stages.Count(stage => stage.IsAnswered);

    public string ProgressText => $"{AnsweredCount} of {Stages.Count} checks answered";

    /// <summary>Starts the seven checks; calling it again after a run re-checks from scratch.</summary>
    public async Task StartAsync()
    {
        if (IsRunning)
        {
            return;
        }

        ResetForRun();
        IsRunning = true;

        _cancellation = new CancellationTokenSource();
        var progress = new Progress<HealthCheckStageResult>(ApplyProgress);

        try
        {
            HealthCheckReport report = await _service.RunAsync(progress, _cancellation.Token);
            ApplyReport(report);
            await ApplyResultAsync(report);
        }
        catch (OperationCanceledException)
        {
            MarkStopped("Check incomplete", "The check was cancelled before every stage answered.");
            await ApplyResultAsync(null);
        }
        catch (Exception ex)
        {
            _logger.Error("The health check could not finish.", ex);
            MarkStopped("Check stopped", "The check could not finish: " + ex.Message);
            await ApplyResultAsync(null);
        }
        finally
        {
            _cancellation.Dispose();
            _cancellation = null;
            IsRunning = false;
            RaiseProgressProperties();
        }
    }

    /// <summary>Stops the current run; the runner returns what it has, labelled Incomplete.</summary>
    public void Cancel()
    {
        if (!IsRunning)
        {
            return;
        }

        SubtitleText = "Stopping at the current stage — the report stays incomplete.";
        _cancellation?.Cancel();
    }

    /// <summary>Closing the window mid-run stops the work instead of leaving it orphaned.</summary>
    public void CancelIfRunning() => Cancel();

    private void ResetForRun()
    {
        foreach (HealthCheckStageItem stage in Stages)
        {
            stage.Reset();
        }

        HasFinished = false;
        IsIncomplete = false;
        SummaryText = string.Empty;
        CurrentStageTitle = string.Empty;
        ProgressPercent = 0;
        TitleText = "Checking your PC…";
        SubtitleText = "Starting the seven checks…";
        RaiseProgressProperties();
    }

    private void ApplyProgress(HealthCheckStageResult result)
    {
        // A queued report from just before the final answer must not reopen a finished run.
        if (HasFinished)
        {
            return;
        }

        HealthCheckStageItem? stage = Stages.FirstOrDefault(item => item.Stage == result.Stage);

        if (stage is null)
        {
            return;
        }

        stage.Apply(result);

        if (result.Outcome == HealthCheckOutcome.Running)
        {
            CurrentStageTitle = stage.Title;
            SubtitleText = $"Checking {stage.Title}…";
            ProgressPercent = stage.Index / (double)Stages.Count * 100;
        }

        RaiseProgressProperties();
    }

    private void ApplyReport(HealthCheckReport report)
    {
        foreach (HealthCheckStageResult result in report.Stages)
        {
            Stages.FirstOrDefault(item => item.Stage == result.Stage)?.Apply(result);
        }

        HasFinished = true;
        IsIncomplete = report.IsIncomplete;
        SummaryText = report.SummaryText;
        ProgressPercent = report.Completed
            ? 100
            : report.AnsweredCount / (double)Stages.Count * 100;

        TitleText = report.Cancelled
            ? "Check incomplete"
            : report.Completed
                ? "Check complete"
                : "Check incomplete";
        SubtitleText = report.SummaryText;
        CurrentStageTitle = string.Empty;
        RaiseProgressProperties();

        if (report.Completed && !report.Cancelled)
        {
            _notifications?.Notify(
                NotificationKind.HealthCheck,
                "Health check complete",
                $"{TitleText}: {SummaryText}");
        }
    }

    private void MarkStopped(string title, string subtitle)
    {
        foreach (HealthCheckStageItem stage in Stages.Where(item => item.IsRunning))
        {
            stage.Apply(new HealthCheckStageResult(
                stage.Stage,
                stage.Title,
                HealthCheckOutcome.Cancelled,
                "Stopped — the check ended early."));
        }

        HasFinished = true;
        IsIncomplete = true;
        TitleText = title;
        SubtitleText = subtitle;
        SummaryText = subtitle;
        CurrentStageTitle = string.Empty;
        RaiseProgressProperties();
    }

    private void SelectRail(HealthRailItem? item)
    {
        if (item is null)
        {
            return;
        }

        foreach (HealthRailItem railItem in Rail)
        {
            railItem.IsSelected = ReferenceEquals(railItem, item);
        }

        IsReportSelected = item.IsReport;

        if (item.IsReport)
        {
            foreach (HealthCheckStageItem stage in Stages)
            {
                stage.IsSelected = false;
            }

            return;
        }

        foreach (HealthCheckStageItem stage in Stages)
        {
            stage.IsSelected = item.Stage == stage.Stage;
        }
    }

    private void RaiseProgressProperties()
    {
        OnPropertyChanged(nameof(AnsweredCount));
        OnPropertyChanged(nameof(ProgressText));
    }
}

/// <summary>One icon on the secondary rail; a stage icon highlights that checklist row.</summary>
public sealed class HealthRailItem : ObservableObject
{
    private bool _isSelected;

    public HealthRailItem(
        string label,
        string iconKey,
        HealthStage? stage,
        bool isSelected = false,
        bool isReport = false)
    {
        Label = label;
        IconKey = iconKey;
        Stage = stage;
        IsReport = isReport;
        _isSelected = isSelected;
    }

    public string Label { get; }

    public string IconKey { get; }

    public HealthStage? Stage { get; }

    /// <summary>The Report tab is a panel, not a stage: it never highlights a checklist row.</summary>
    public bool IsReport { get; }

    public bool IsSelected
    {
        get => _isSelected;
        set => SetProperty(ref _isSelected, value);
    }
}
