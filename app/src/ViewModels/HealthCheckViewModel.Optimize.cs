// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Cleanup;
using PCManager.Core.Health;
using PCManager.Core.Windows;

namespace PCManager.ViewModels;

/// <summary>
/// V8-06c2 §7.1: the ticked result cards become one selection, handed to the Deep cleanup window in
/// its "From Health check" mode. Nothing here, and nothing in that window, deletes before its single
/// Confirm (L15).
/// </summary>
public sealed partial class HealthCheckViewModel
{
    public RelayCommand OptimizeCommand { get; }

    /// <summary>§7.1: "Optimize now", or the selection spelled out and disabled at zero.</summary>
    public string OptimizeText => BuildRequest().ButtonText;

    public bool CanOptimize => !BuildRequest().IsEmpty;

    private void OnCardSelectionChanged(HealthResultCardViewModel card) => RaiseOptimizeProperties();

    private HealthCleanupRequest BuildRequest()
    {
        HealthResultCardViewModel[] ticked = Cards
            .Where(card => card.IsActionable && card.IsSelected)
            .ToArray();

        return ticked.Length == 0
            ? HealthCleanupRequest.Empty
            : new HealthCleanupRequest(
                ticked.Select(card => card.Stage).Distinct().ToArray(),
                ticked.Length,
                ticked.Sum(card => card.Card.Bytes));
    }

    private void Optimize()
    {
        HealthCleanupRequest request = BuildRequest();

        if (request.IsEmpty)
        {
            return;
        }

        _logger.Info($"Health check Optimize now: {request.Cards} card(s) handed to Deep cleanup.");
        FeatureWindows.Show(FeatureSurfaces.DeepCleanup, request);
    }

    private void RaiseOptimizeProperties()
    {
        OnPropertyChanged(nameof(OptimizeText));
        OnPropertyChanged(nameof(CanOptimize));
        OptimizeCommand.NotifyCanExecuteChanged();
    }
}
