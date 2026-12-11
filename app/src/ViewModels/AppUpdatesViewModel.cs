// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// AP-03: a deliberately read-only update list. Nothing runs until the user ticks packages
/// and confirms; each selected package gets its own exact winget command.
/// </summary>
public sealed partial class AppUpdatesViewModel : ViewModelBase
{
    private readonly IAppUpdateService _updates;
    private readonly IUserConfirmationService _confirmation;
    private readonly IAppLogger _logger;

    public AppUpdatesViewModel(
        IAppUpdateService updates,
        IUserConfirmationService confirmation,
        IAppLogger logger)
    {
        _updates = updates;
        _confirmation = confirmation;
        _logger = logger;

        ScanCommand = new AsyncRelayCommand(ScanAsync, () => !IsBusy);
        UpdateSelectedCommand = new AsyncRelayCommand(UpdateSelectedAsync, () => !IsBusy && SelectedCount > 0);
    }

    public ObservableCollection<AppUpdateRowViewModel> Updates { get; } = new();

    public AsyncRelayCommand ScanCommand { get; }
    public AsyncRelayCommand UpdateSelectedCommand { get; }

    [ObservableProperty]
    private bool _isUnavailable;

    [ObservableProperty]
    private string _unavailableMessage = string.Empty;

    [ObservableProperty]
    private string _summary = "Check winget for available app updates. Nothing is updated automatically.";

    public int SelectedCount => Updates.Count(update => update.IsSelected);

    public string SelectionSummary => SelectedCount == 0
        ? "Nothing selected"
        : $"{SelectedCount} app(s) selected";

    public override Task LoadAsync() => ScanAsync();

    protected override void OnBusyChanged()
    {
        ScanCommand.NotifyCanExecuteChanged();
        UpdateSelectedCommand.NotifyCanExecuteChanged();
    }

    private async Task ScanAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;

        try
        {
            await LoadUpdatesCoreAsync();
        }
        finally
        {
            IsBusy = false;
        }
    }

    private async Task LoadUpdatesCoreAsync()
    {
        IsUnavailable = false;
        UnavailableMessage = string.Empty;
        Summary = "Asking winget for upgradable packages…";

        try
        {
            AppUpdateScanResult result = await _updates.GetUpdatesAsync();

            ClearUpdates();

            if (!result.IsAvailable)
            {
                IsUnavailable = true;
                UnavailableMessage = result.Message;
                Summary = "Update availability could not be read.";
                return;
            }

            foreach (AppUpdateInfo update in result.Updates)
            {
                AppUpdateRowViewModel row = new(update);
                row.PropertyChanged += OnRowPropertyChanged;
                Updates.Add(row);
            }

            Summary = result.Message;
            NotifySelectionChanged();
        }
        catch (Exception ex)
        {
            IsUnavailable = true;
            UnavailableMessage = "Unavailable — winget could not be queried.";
            Summary = "Update availability could not be read.";
            _logger.Error("App update scan failed.", ex);
        }
    }

    private async Task UpdateSelectedAsync()
    {
        List<AppUpdateRowViewModel> selected = Updates.Where(update => update.IsSelected).ToList();

        if (selected.Count == 0)
        {
            return;
        }

        if (!_confirmation.Confirm(
                "Update selected apps",
                $"Run winget for {selected.Count} selected app(s)?\n\n" +
                "Each package is updated individually with its exact winget ID. " +
                "No other packages are touched, and this page will not update anything automatically."))
        {
            return;
        }

        IsBusy = true;
        int succeeded = 0;
        List<string> failures = new();

        try
        {
            foreach (AppUpdateRowViewModel row in selected)
            {
                StatusMessage = $"Updating {row.Name} with winget…";
                OperationResult result = await _updates.UpdateAsync(row.Update);

                if (result.Success)
                {
                    succeeded++;
                }
                else
                {
                    failures.Add($"{row.Name}: {result.Message}");
                }
            }

            StatusMessage = failures.Count == 0
                ? $"winget finished {succeeded} selected update(s)."
                : $"winget updated {succeeded} app(s); {failures.Count} failed. " + string.Join(" · ", failures);

            await LoadUpdatesCoreAsync();
        }
        catch (Exception ex)
        {
            StatusMessage = $"App update failed: {ex.Message}";
            _logger.Error("App update failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void ClearUpdates()
    {
        foreach (AppUpdateRowViewModel row in Updates)
        {
            row.PropertyChanged -= OnRowPropertyChanged;
        }

        Updates.Clear();
        NotifySelectionChanged();
    }

    private void OnRowPropertyChanged(object? sender, System.ComponentModel.PropertyChangedEventArgs e)
    {
        if (e.PropertyName == nameof(AppUpdateRowViewModel.IsSelected))
        {
            NotifySelectionChanged();
        }
    }

    private void NotifySelectionChanged()
    {
        OnPropertyChanged(nameof(SelectedCount));
        OnPropertyChanged(nameof(SelectionSummary));
        UpdateSelectedCommand.NotifyCanExecuteChanged();
    }
}
