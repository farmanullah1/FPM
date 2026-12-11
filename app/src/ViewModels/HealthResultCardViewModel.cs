// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Cleanup;
using PCManager.Core.Health;

namespace PCManager.ViewModels;

/// <summary>
/// V8-06c2: one §7.1 result card plus the checkbox that feeds Optimize now. Only an actionable card
/// (a measured problem the cleanup executor can act on) gets a checkbox; a healthy or unavailable
/// card never does.
/// </summary>
public sealed class HealthResultCardViewModel : ObservableObject
{
    private readonly Action<HealthResultCardViewModel> _selectionChanged;
    private bool _isSelected;

    public HealthResultCardViewModel(HealthResultCard card, Action<HealthResultCardViewModel> selectionChanged)
    {
        Card = card;
        _selectionChanged = selectionChanged;

        // Actionable cards start ticked, as the reference does; clearing every one disables Optimize.
        _isSelected = IsActionable;
    }

    public HealthResultCard Card { get; }

    public HealthStage Stage => Card.Stage;

    public string Title => Card.Title;

    public string Subtitle => Card.Subtitle;

    public string IconKey => Card.IconKey;

    public bool IsProblem => Card.IsProblem;

    public bool IsUnavailable => Card.IsUnavailable;

    public bool IsHealthy => Card.IsHealthy;

    /// <summary>Only a stage the approved plan can cover, and only when it measured something.</summary>
    public bool IsActionable => HealthCleanupSelection.IsActionable(Card.Stage)
        && Card.IsProblem
        && !Card.IsUnavailable;

    public bool IsSelected
    {
        get => _isSelected;
        set
        {
            if (SetProperty(ref _isSelected, value))
            {
                OnPropertyChanged(nameof(SelectionWord));
                _selectionChanged(this);
            }
        }
    }

    /// <summary>Never a bare tick: the card also says the state in words.</summary>
    public string SelectionWord => IsSelected ? "Selected" : "Not selected";
}
