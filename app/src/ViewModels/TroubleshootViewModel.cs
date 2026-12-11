// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Elevation;
using PCManager.Core.Troubleshoot;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

public sealed partial class TroubleshootViewModel : ViewModelBase
{
    private readonly ITroubleshootService _troubleshoot;
    private readonly IAppLogger _logger;
    private TroubleshootFix? _selectedFix;
    private bool _isConfirmVisible;
    private string _category = TroubleshootCatalog.CategoryLabel(TroubleshootCategory.Internet);

    public TroubleshootViewModel(ITroubleshootService troubleshoot, IAppLogger logger)
    {
        _troubleshoot = troubleshoot;
        _logger = logger;
        SelectCategoryCommand = new RelayCommand<string>(SelectCategory);
        SelectFixCommand = new RelayCommand<TroubleshootFix>(SelectFix);
        ConfirmCommand = new AsyncRelayCommand(RunSelectedAsync, () => _selectedFix is not null && !IsBusy);
        CancelCommand = new RelayCommand(CancelPreview);
        BackCommand = new RelayCommand(CancelPreview, () => _isConfirmVisible);
        RefreshCommand = new RelayCommand(RefreshCatalog);
        RefreshCatalog();
    }

    public ObservableCollection<TroubleshootFix> Fixes { get; } = new();

    public ObservableCollection<TroubleshootFix> VisibleFixes { get; } = new();

    public RelayCommand<string> SelectCategoryCommand { get; }

    public RelayCommand<TroubleshootFix> SelectFixCommand { get; }

    public AsyncRelayCommand ConfirmCommand { get; }

    public RelayCommand CancelCommand { get; }

    public RelayCommand BackCommand { get; }

    public RelayCommand RefreshCommand { get; }

    public string Category
    {
        get => _category;
        private set => SetProperty(ref _category, value);
    }

    public bool IsConfirmVisible
    {
        get => _isConfirmVisible;
        private set
        {
            if (SetProperty(ref _isConfirmVisible, value))
            {
                BackCommand.NotifyCanExecuteChanged();
            }
        }
    }

    public TroubleshootFix? SelectedFix
    {
        get => _selectedFix;
        private set
        {
            if (SetProperty(ref _selectedFix, value))
            {
                ConfirmCommand.NotifyCanExecuteChanged();
                OnPropertyChanged(nameof(SelectedTitle));
                OnPropertyChanged(nameof(SelectedExplanation));
                OnPropertyChanged(nameof(SelectedPreview));
            }
        }
    }

    public string SelectedTitle => SelectedFix?.Title ?? "Choose a fix";

    public string SelectedExplanation => SelectedFix?.Explanation ?? "Choose a category, then review one fix.";

    public string SelectedPreview => SelectedFix?.Preview ?? "No fix is selected.";

    [ObservableProperty]
    private string _runResult = "No troubleshoot action has been run.";

    protected override void OnBusyChanged()
    {
        ConfirmCommand.NotifyCanExecuteChanged();
    }

    private void RefreshCatalog()
    {
        Fixes.Clear();
        foreach (TroubleshootFix fix in TroubleshootCatalog.All)
        {
            Fixes.Add(fix);
        }

        ApplyCategoryFilter(TroubleshootCategory.Internet);
        StatusMessage = "Choose a fix to see exactly what it will run.";
    }

    private void SelectCategory(string? category)
    {
        foreach (TroubleshootCategory item in Enum.GetValues<TroubleshootCategory>())
        {
            if (string.Equals(
                    TroubleshootCatalog.CategoryLabel(item),
                    category,
                    StringComparison.OrdinalIgnoreCase))
            {
                ApplyCategoryFilter(item);
                return;
            }
        }
    }

    private void ApplyCategoryFilter(TroubleshootCategory category)
    {
        Category = TroubleshootCatalog.CategoryLabel(category);
        VisibleFixes.Clear();
        foreach (TroubleshootFix fix in Fixes.Where(item => item.Category == category))
        {
            VisibleFixes.Add(fix);
        }
    }

    private void SelectFix(TroubleshootFix? fix)
    {
        if (fix is null)
        {
            return;
        }

        SelectedFix = fix;
        IsConfirmVisible = true;
    }

    private void CancelPreview()
    {
        IsConfirmVisible = false;
        SelectedFix = null;
        RunResult = "Fix cancelled. Nothing was run.";
    }

    private async Task RunSelectedAsync()
    {
        if (SelectedFix is not { } fix || IsBusy)
        {
            return;
        }

        IsBusy = true;
        RunResult = $"Running {fix.Title}...";
        StatusMessage = RunResult;

        try
        {
            ElevationOutcome outcome = await _troubleshoot.RunAsync(fix);
            RunResult = outcome.Cancelled
                ? $"SKIPPED_ELEVATION — {outcome.Message}"
                : outcome.Success
                    ? $"Verified · {outcome.Message}"
                    : $"Failed · {outcome.Message}";
            StatusMessage = RunResult;
            _logger.Info($"Troubleshoot {fix.Id}: {RunResult}");
        }
        catch (Exception ex)
        {
            RunResult = $"Failed · {ex.Message}";
            StatusMessage = RunResult;
            _logger.Error($"Troubleshoot {fix.Id} failed.", ex);
        }
        finally
        {
            IsBusy = false;
            IsConfirmVisible = false;
            SelectedFix = null;
        }
    }
}
