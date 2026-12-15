// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>
/// §7.3 confirm sheet and Advanced tab (V8-08b): each approved row can be reviewed and unticked,
/// the sheet names the method and offers a System Restore point, and the Advanced tab hosts the
/// existing Cleanup Center instead of a second copy of it.
/// </summary>
public sealed partial class DeepCleanupViewModel
{
    private bool _useQuarantine;
    private bool _createRestorePoint;
    private bool _isAdvancedVisible;

    public ObservableCollection<CleanupReviewRowViewModel> ReviewRows { get; } = new();

    /// <summary>The Cleanup Center state, hosted by the Advanced tab; null only in tests.</summary>
    public StorageViewModel? Storage => _storageCenter;

    /// <summary>§7.3 method: quarantine keeps a restorable copy; off deletes outright.</summary>
    public bool UseQuarantine
    {
        get => _useQuarantine;
        set
        {
            if (!SetProperty(ref _useQuarantine, value))
            {
                return;
            }

            OnPropertyChanged(nameof(MethodNote));

            foreach (CleanupReviewRowViewModel row in ReviewRows)
            {
                row.ApplyMethod(value);
            }

            SaveSheetSettings();
        }
    }

    public bool CreateRestorePoint
    {
        get => _createRestorePoint;
        set
        {
            if (SetProperty(ref _createRestorePoint, value))
            {
                SaveSheetSettings();
            }
        }
    }

    public string MethodNote => UseQuarantine
        ? "Files are moved to FPM's quarantine, so they can be restored until it is purged."
        : "Files are deleted permanently; this cannot be undone.";

    /// <summary>§7.3 Advanced tab: the Cleanup Center lives behind the cleanup flow, not beside it.</summary>
    public bool IsAdvancedVisible
    {
        get => _isAdvancedVisible;
        private set
        {
            if (SetProperty(ref _isAdvancedVisible, value))
            {
                OnPropertyChanged(nameof(IsCleanupVisible));
            }
        }
    }

    public bool IsCleanupVisible => !IsAdvancedVisible;

    public void ShowSection(CleanupWindowSection section)
    {
        IsAdvancedVisible = section == CleanupWindowSection.Advanced;

        if (IsAdvancedVisible)
        {
            // The Advanced tab replaces the sheet; a plan built behind it is kept but not shown.
            IsReviewVisible = false;
        }
    }

    private void InitializeSheetSettings()
    {
        _useQuarantine = _settings?.Current.CleanupQuarantineByDefault ?? true;
        _createRestorePoint = _settings?.Current.CleanupCreateRestorePoint ?? false;
    }

    private void SaveSheetSettings()
    {
        if (_settings is null)
        {
            return;
        }

        _settings.Current.CleanupQuarantineByDefault = _useQuarantine;
        _settings.Current.CleanupCreateRestorePoint = _createRestorePoint;
        _settings.Save();
    }

    /// <summary>Builds the sheet's per-row review from the plan the parser approved.</summary>
    private void BuildReviewRows(CleanupPlan plan)
    {
        ReviewRows.Clear();

        foreach (CleanupPlanItem item in plan.Items)
        {
            ReviewRows.Add(new CleanupReviewRowViewModel(item, UseQuarantine, OnReviewRowChanged));
        }
    }

    /// <summary>
    /// Unticking a sheet row clears the same tick the parser reads, then rebuilds the plan with the
    /// parser, so the sheet and the command box can never approve different items.
    /// </summary>
    private void OnReviewRowChanged(CleanupReviewRowViewModel row)
    {
        if (_scan is null || IsApplying)
        {
            return;
        }

        CleanupCandidate? candidate = _scan.Items
            .FirstOrDefault(item => item.Number == row.Item.Number);

        if (candidate is not null)
        {
            candidate.IsSelected = row.IsSelected;
        }

        EvaluateSelection();

        CleanupCommandResult result = _parser.Parse("proceed", _scan);
        PendingPlan = result.Plan;
        ReviewNote = result.Message;

        if (result.Plan is null)
        {
            ReviewHeadline = "Nothing is selected on this sheet";
            ReviewTierText = "Tick at least one row, or go back to the list and reselect.";
        }
        else
        {
            UpdateReviewTierText(result.Plan);
        }

        OnPropertyChanged(nameof(CanConfirm));
        OnPropertyChanged(nameof(ConfirmButtonText));
        ConfirmCommand.NotifyCanExecuteChanged();
    }
}
