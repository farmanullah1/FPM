// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// §7.3 review and confirm: either approval path produces the same <see cref="CleanupPlan"/> through
/// the tested parser, and only the single Confirm hands that plan to the executor.
/// </summary>
public sealed partial class DeepCleanupViewModel
{
    private bool _isReviewVisible;
    private bool _isApplying;
    private string _reviewHeadline = "Review the plan";
    private string _reviewNote = string.Empty;
    private string _reviewTierText = string.Empty;
    private string _runStatus = string.Empty;

    internal CleanupPlan? PendingPlan { get; private set; }

    /// <summary>The review sheet replaces the list until Back or Confirm.</summary>
    public bool IsReviewVisible
    {
        get => _isReviewVisible;
        private set
        {
            if (!SetProperty(ref _isReviewVisible, value))
            {
                return;
            }

            BackCommand.NotifyCanExecuteChanged();
            OnPropertyChanged(nameof(ReviewTitle));
        }
    }

    public string ReviewTitle => "Nothing is deleted until you confirm";

    public string ReviewHeadline
    {
        get => _reviewHeadline;
        private set => SetProperty(ref _reviewHeadline, value);
    }

    public string ReviewNote
    {
        get => _reviewNote;
        private set => SetProperty(ref _reviewNote, value);
    }

    public string ReviewTierText
    {
        get => _reviewTierText;
        private set => SetProperty(ref _reviewTierText, value);
    }

    /// <summary>Progress line while the approved plan runs; also carries the error on failure.</summary>
    public string RunStatus
    {
        get => _runStatus;
        private set => SetProperty(ref _runStatus, value);
    }

    public bool IsApplying
    {
        get => _isApplying;
        private set
        {
            if (!SetProperty(ref _isApplying, value))
            {
                return;
            }

            OnPropertyChanged(nameof(CanConfirm));
            OnPropertyChanged(nameof(CanReview));
            OnPropertyChanged(nameof(ConfirmButtonText));
            ConfirmCommand.NotifyCanExecuteChanged();
            BackCommand.NotifyCanExecuteChanged();
            ScanCommand.NotifyCanExecuteChanged();
            ApplyModeCommand.NotifyCanExecuteChanged();
            RunAdvancedCommand.NotifyCanExecuteChanged();
            ReviewCommand.NotifyCanExecuteChanged();
        }
    }

    public bool CanConfirm => PendingPlan is not null && !IsApplying;

    public string ConfirmButtonText => PendingPlan is null
        ? "Confirm"
        : $"Confirm · delete {PendingPlan.Items.Count} item(s), {PendingPlan.TotalText}";

    /// <summary>§7.3 primary path: the button asks the same parser the command box uses.</summary>
    private void ReviewSelected()
    {
        if (_scan is null)
        {
            AdvancedHint = "Scan first.";
            return;
        }

        Approve(_parser.Parse("proceed", _scan));
    }

    private void RunAdvanced()
    {
        if (_scan is null)
        {
            AdvancedHint = "Scan first.";
            return;
        }

        Approve(_parser.Parse(AdvancedCommand, _scan));
    }

    private void Approve(CleanupCommandResult result)
    {
        if (result.Plan is null)
        {
            AdvancedHint = result.Message;
            return;
        }

        PendingPlan = result.Plan;
        AdvancedHint = result.Message;

        ReviewHeadline = result.Plan.Items.Count == 1
            ? $"You are about to delete 1 item, {result.Plan.TotalText}"
            : $"You are about to delete {result.Plan.Items.Count} items, {result.Plan.TotalText}";

        UpdateReviewTierText(result.Plan);
        ReviewNote = result.Message;
        BuildReviewRows(result.Plan);

        RunStatus = string.Empty;
        IsReviewVisible = true;
        OnPropertyChanged(nameof(CanConfirm));
        OnPropertyChanged(nameof(ConfirmButtonText));
        ConfirmCommand.NotifyCanExecuteChanged();
        SetStep(2);
    }

    /// <summary>§7.3 sheet copy: the caution/opt-in counts and the safety-guard promise, once per plan.</summary>
    private void UpdateReviewTierText(CleanupPlan plan)
    {
        int caution = plan.Items.Count(item => item.Tier == CleanupTier.Caution);
        int optIn = plan.Items.Count(item => item.Tier == CleanupTier.OptIn);

        ReviewTierText = $"{(caution == 0 ? "No" : caution.ToString())} caution row(s) and {optIn} opt-in row(s) in this plan. " +
                         "Files are removed from the measured roots only; the safety guard re-checks every path.";
    }

    private void Back() => CloseReview("Review cancelled. The ticked rows are unchanged; scan again to refresh sizes.");

    private void CloseReview(string note)
    {
        PendingPlan = null;
        ReviewRows.Clear();
        IsReviewVisible = false;
        RunStatus = string.Empty;
        OnPropertyChanged(nameof(CanConfirm));
        OnPropertyChanged(nameof(ConfirmButtonText));
        ConfirmCommand.NotifyCanExecuteChanged();
        SetStep(1);

        if (note.Length > 0)
        {
            AdvancedHint = note;
        }
    }

    /// <summary>The one destructive step: the plan built above, executed once, then a fresh scan.</summary>
    private async Task ConfirmAsync()
    {
        if (PendingPlan is not { } plan || IsApplying)
        {
            return;
        }

        IsApplying = true;
        RunStatus = "Removing the approved items…";
        SetStep(3);

        string restoreNote = string.Empty;

        try
        {
            // §7.3 restore point: offered on the sheet, created through the existing elevated helper.
            if (CreateRestorePoint && _restorePoints is not null)
            {
                RunStatus = "Creating a System Restore point…";
                Core.Elevation.ElevationOutcome restore = await _restorePoints.CreateAsync();
                restoreNote = restore.Success
                    ? "Restore point created. "
                    : $"Restore point not created: {restore.Message} ";
                _logger.Info(restoreNote);
            }

            CleanupReport report = await _executor.ExecuteAsync(
                plan,
                dryRun: false,
                quarantine: UseQuarantine,
                onItemFinished: OnItemFinished);
            _history.Add(report);

            HasResult = true;
            ResultText = $"{restoreNote}{report.Summary} Only the approved rows were touched.";
            AdvancedHint = report.Summary;
            RunStatus = report.Summary;
            BuildReport(report, restoreNote);
            SetStep(4);

            _logger.Info($"Deep cleanup plan {plan.PlanId} finished: {report.Summary}");

            PendingPlan = null;
            IsReviewVisible = false;
            AdvancedCommand = string.Empty;

            await ScanAsync();
        }
        catch (Exception ex)
        {
            RunStatus = $"The cleanup failed: {ex.Message}";
            AdvancedHint = RunStatus;
            _logger.Error("Deep cleanup execution failed.", ex);
            SetStep(2);
        }
        finally
        {
            IsApplying = false;
            OnPropertyChanged(nameof(CanConfirm));
            OnPropertyChanged(nameof(ConfirmButtonText));
        }
    }

    /// <summary>
    /// §7.3/U8: the executor calls this once per item, so that sheet row can dissolve while the
    /// rest are still running instead of all rows disappearing at the end.
    /// </summary>
    private void OnItemFinished(CleanupItemResult result)
    {
        CleanupReviewRowViewModel? row = ReviewRows.FirstOrDefault(candidate => candidate.Item.Number == result.Number);

        if (row is null)
        {
            return;
        }

        void Mark() => row.IsDissolving = true;

        System.Windows.Threading.Dispatcher? dispatcher = System.Windows.Application.Current?.Dispatcher;

        if (dispatcher is null || dispatcher.CheckAccess())
        {
            Mark();
        }
        else
        {
            dispatcher.BeginInvoke(new Action(Mark));
        }
    }

    private static string TierWord(CleanupTier tier) => tier switch
    {
        CleanupTier.Safe => "Safe",
        CleanupTier.Caution => "Caution",
        _ => "Opt-in",
    };
}
