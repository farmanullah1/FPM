// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Tour;

namespace PCManager.ViewModels;

/// <summary>
/// State for the V8-19 coach-mark overlay. The shell shows the current step's page and resolves its
/// anchor; this view model only tracks the ordered steps, labels and open/closed state.
/// </summary>
public sealed partial class TourViewModel : ObservableObject
{
    private readonly int _stepCount;

    public TourViewModel()
    {
        _stepCount = TourCatalog.Steps.Count;
    }

    public IReadOnlyList<TourStep> Steps => TourCatalog.Steps;

    [ObservableProperty]
    private bool _isOpen;

    [ObservableProperty]
    private int _currentIndex;

    public TourStep? Current =>
        IsOpen && CurrentIndex >= 0 && CurrentIndex < Steps.Count ? Steps[CurrentIndex] : null;

    public bool IsFirst => CurrentIndex <= 0;

    public bool IsNotFirst => !IsFirst;

    public bool IsLast => CurrentIndex >= _stepCount - 1;

    public string NextLabel => IsLast ? "Finish" : "Next";

    public string ProgressText =>
        Current is null ? string.Empty : $"Step {CurrentIndex + 1} of {_stepCount}";

    public event EventHandler? StepChanged;

    public event EventHandler? Closed;

    public void Start()
    {
        if (IsOpen)
        {
            return;
        }

        IsOpen = true;
        CurrentIndex = 0;
        RaiseStep();
    }

    public void GoTo(int index)
    {
        if (!IsOpen)
        {
            return;
        }

        if (index < 0)
        {
            Close();
            return;
        }

        if (index >= Steps.Count)
        {
            index = Steps.Count - 1;
        }

        if (index == CurrentIndex)
        {
            RaiseStep();
            return;
        }

        CurrentIndex = index;
        RaiseStep();
    }

    public void GoNext()
    {
        if (!IsOpen)
        {
            return;
        }

        if (IsLast)
        {
            Close();
            return;
        }

        GoTo(CurrentIndex + 1);
    }

    public void GoBack()
    {
        if (IsOpen && !IsFirst)
        {
            GoTo(CurrentIndex - 1);
        }
    }

    public void Skip() => Close();

    public void Close()
    {
        if (!IsOpen)
        {
            return;
        }

        IsOpen = false;
        OnPropertyChanged(nameof(Current));
        Closed?.Invoke(this, EventArgs.Empty);
    }

    partial void OnCurrentIndexChanged(int value)
    {
        OnPropertyChanged(nameof(Current));
        OnPropertyChanged(nameof(IsFirst));
        OnPropertyChanged(nameof(IsNotFirst));
        OnPropertyChanged(nameof(IsLast));
        OnPropertyChanged(nameof(NextLabel));
        OnPropertyChanged(nameof(ProgressText));
    }

    partial void OnIsOpenChanged(bool value) => OnPropertyChanged(nameof(Current));

    private void RaiseStep()
    {
        OnPropertyChanged(nameof(Current));
        OnPropertyChanged(nameof(IsFirst));
        OnPropertyChanged(nameof(IsNotFirst));
        OnPropertyChanged(nameof(IsLast));
        OnPropertyChanged(nameof(NextLabel));
        OnPropertyChanged(nameof(ProgressText));
        StepChanged?.Invoke(this, EventArgs.Empty);
    }
}
