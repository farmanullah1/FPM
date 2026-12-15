// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Models;

namespace PCManager.ViewModels;
/// <summary>§7.3 compact row: stable number, title, size, path, detail and the safety note.</summary>
public sealed class CleanupRowViewModel : ObservableObject
{
    private readonly CleanupCandidate _candidate;
    private readonly Action _changed;
    private bool _isWhyVisible;

    public CleanupRowViewModel(CleanupCandidate candidate, Action changed)
    {
        _candidate = candidate;
        _changed = changed;
        ToggleWhyCommand = new RelayCommand(() => IsWhyVisible = !IsWhyVisible);
    }

    public CleanupCandidate Candidate => _candidate;

    public RelayCommand ToggleWhyCommand { get; }

    public int Number => _candidate.Number;

    public string NumberText => $"#{_candidate.Number}";

    public string Title => _candidate.Title;

    public string SizeText => _candidate.SizeText;

    public string PathText => _candidate.PathText;

    /// <summary>One compact line: the first measured root plus how many others the row covers.</summary>
    public string PathSummary
    {
        get
        {
            if (_candidate.Roots.Count == 0)
            {
                return "Recycle Bin";
            }

            string first = _candidate.Roots[0];
            return _candidate.Roots.Count == 1 ? first : $"{first}  +{_candidate.Roots.Count - 1} more";
        }
    }

    public string DetailText => _candidate.DetailText;

    public string SafetyText => _candidate.SafetyText;

    public string RebuildText => _candidate.RebuildText;

    public string TierText => _candidate.TierText;

    public CleanupTier Tier => _candidate.Tier;

    public bool IsCaution => _candidate.Tier == CleanupTier.Caution;

    public bool IsOptIn => _candidate.Tier == CleanupTier.OptIn;

    public string AutomationName => $"{NumberText} {Title}";

    /// <summary>The first measured root, or empty for the Recycle Bin row.</summary>
    public string OpenTarget => _candidate.Roots.FirstOrDefault() ?? string.Empty;

    public bool CanOpenFolder => OpenTarget.Length > 0;

    public bool IsSelected
    {
        get => _candidate.IsSelected;
        set
        {
            if (_candidate.IsSelected == value)
            {
                return;
            }

            _candidate.IsSelected = value;
            OnPropertyChanged();
            _changed();
        }
    }

    public bool IsWhyVisible
    {
        get => _isWhyVisible;
        set
        {
            if (SetProperty(ref _isWhyVisible, value))
            {
                OnPropertyChanged(nameof(WhyText));
            }
        }
    }

    public string WhyText => _isWhyVisible ? "Hide why it is safe" : "Why is it safe?";

    /// <summary>Called when a mode or a group checkbox changed the candidate behind this row.</summary>
    public void RefreshSelection() => OnPropertyChanged(nameof(IsSelected));
}

/// <summary>One category header with its own tri-state checkbox and rows.</summary>
public sealed class CleanupGroupViewModel : ObservableObject
{
    private readonly Action _changed;
    private bool _isExpanded = true;

    public CleanupGroupViewModel(CleanupGroup group, Action changed)
    {
        Group = group;
        _changed = changed;
        Rows = group.Rows.Select(candidate => new CleanupRowViewModel(candidate, OnRowChanged)).ToList();
        ToggleExpandedCommand = new RelayCommand(() => IsExpanded = !IsExpanded);
    }

    public CleanupGroup Group { get; }

    public IReadOnlyList<CleanupRowViewModel> Rows { get; }

    public RelayCommand ToggleExpandedCommand { get; }

    public string Title => Group.Title;

    public string IconKey => Group.IconKey;

    public string SizeText => Group.SizeText;

    public string CountText => Group.CountText;

    public string TierText => Group.TierText;

    public bool IsCaution => Group.Tier == CleanupTier.Caution;

    public bool IsOptIn => Group.Tier == CleanupTier.OptIn;

    public string SelectAllName => $"Select every row in {Title}";

    /// <summary>Reads the real state of a partially ticked group next to its checkbox.</summary>
    public string SelectedText => $"{Rows.Count(row => row.IsSelected)} of {Rows.Count} ticked";

    public bool IsExpanded
    {
        get => _isExpanded;
        set
        {
            if (SetProperty(ref _isExpanded, value))
            {
                OnPropertyChanged(nameof(ExpandText));
            }
        }
    }

    public string ExpandText => _isExpanded ? "Hide" : "Show";

    /// <summary>True, false or null (some rows ticked); setting a bool ticks or clears every row.</summary>
    public bool? IsSelected
    {
        get
        {
            int selected = Rows.Count(row => row.IsSelected);

            if (selected == 0)
            {
                return false;
            }

            return selected == Rows.Count ? true : null;
        }
        set
        {
            if (value is not bool target)
            {
                return;
            }

            foreach (CleanupRowViewModel row in Rows)
            {
                row.IsSelected = target;
            }

            OnPropertyChanged();
        }
    }

    public void Refresh()
    {
        OnPropertyChanged(nameof(IsSelected));
        OnPropertyChanged(nameof(SelectedText));

        foreach (CleanupRowViewModel row in Rows)
        {
            row.RefreshSelection();
        }
    }

    private void OnRowChanged()
    {
        OnPropertyChanged(nameof(IsSelected));
        OnPropertyChanged(nameof(SelectedText));
        _changed();
    }
}

/// <summary>One button in the mode chooser.</summary>
public sealed class DeepCleanupModeViewModel : ObservableObject
{
    private bool _isActive;

    public DeepCleanupModeViewModel(CleanupMode mode)
    {
        Mode = mode;
    }

    public CleanupMode Mode { get; }

    public string Id => Mode.Id;

    public string Label => Mode.Label;

    public string Hint => Mode.Hint;

    public bool IsActive
    {
        get => _isActive;
        set => SetProperty(ref _isActive, value);
    }
}

/// <summary>One label in the Scan → Review → Confirm → Clean → Report header.</summary>
public sealed class DeepCleanupStepViewModel : ObservableObject
{
    private bool _isCurrent;
    private bool _isDone;

    public DeepCleanupStepViewModel(string label) => Label = label;

    public string Label { get; }

    public bool IsCurrent
    {
        get => _isCurrent;
        set => SetProperty(ref _isCurrent, value);
    }

    public bool IsDone
    {
        get => _isDone;
        set => SetProperty(ref _isDone, value);
    }
}


/// <summary>
/// §7.3 confirm sheet (V8-08b): one approved row with its own tick, stable number, category, size,
/// tier and the method that will be used. Unticking a row removes it from the plan through the same
/// parser the command box uses.
/// </summary>
public sealed class CleanupReviewRowViewModel : ObservableObject
{
    private readonly Action<CleanupReviewRowViewModel> _changed;
    private bool _isSelected = true;
    private bool _isDissolving;
    private string _methodText;

    public CleanupReviewRowViewModel(
        CleanupPlanItem item,
        bool quarantine,
        Action<CleanupReviewRowViewModel> changed)
    {
        Item = item;
        _changed = changed;
        _methodText = MethodFor(item, quarantine);
    }

    public CleanupPlanItem Item { get; }

    public string NumberText => $"#{Item.Number}";

    public string Name => Item.Name;

    public string Category => string.IsNullOrWhiteSpace(Item.Category) ? "Cleanup" : Item.Category;

    public string SizeText => PCManager.Core.Formatting.ByteFormatter.Format(Item.Bytes);

    public string TierText => Item.Tier switch
    {
        CleanupTier.Safe => "Safe",
        CleanupTier.Caution => "Caution",
        _ => "Opt-in",
    };

    public string MethodText => _methodText;

    /// <summary>Set once the executor reports this row finished; the row then fades out (U8).</summary>
    public bool IsDissolving
    {
        get => _isDissolving;
        set => SetProperty(ref _isDissolving, value);
    }

    public bool IsSelected
    {
        get => _isSelected;
        set
        {
            if (SetProperty(ref _isSelected, value))
            {
                _changed(this);
            }
        }
    }

    /// <summary>The method is a property of the approved plan, so the sheet can show it per row.</summary>
    public void ApplyMethod(bool quarantine)
    {
        _methodText = MethodFor(Item, quarantine);
        OnPropertyChanged(nameof(MethodText));
    }

    private static string MethodFor(CleanupPlanItem item, bool quarantine) =>
        item.Action == CleanupActionKind.EmptyRecycleBin
            ? "Empty Recycle Bin"
            : quarantine
                ? "Quarantine (restorable)"
                : "Delete permanently";
}

/// <summary>One verified row in the post-cleanup report.</summary>
public sealed class CleanupReportRowViewModel
{
    public CleanupReportRowViewModel(CleanupItemResult item)
    {
        Item = item;
    }

    public CleanupItemResult Item { get; }

    public string NumberText => $"#{Item.Number}";

    public string Name => Item.Name;

    public string OutcomeText => Item.OutcomeText;

    public string DetailText =>
        Item.BytesDeleted > 0
            ? $"{PCManager.Core.Formatting.ByteFormatter.Format(Item.BytesDeleted)} removed · {Item.FilesDeleted:N0} file(s)"
            : Item.BytesQuarantined > 0
                ? $"{PCManager.Core.Formatting.ByteFormatter.Format(Item.BytesQuarantined)} quarantined · {Item.FilesQuarantined:N0} file(s)"
                : Item.Message;

    public string AutomationName => $"{NumberText} {Name}: {OutcomeText}";

    public bool IsSkipped => Item.Outcome is CleanupItemOutcome.SkippedProtected
        or CleanupItemOutcome.SkippedLocked
        or CleanupItemOutcome.SkippedElevation
        or CleanupItemOutcome.SkippedRunning
        or CleanupItemOutcome.ChangedSinceScan
        or CleanupItemOutcome.Failed;
}
