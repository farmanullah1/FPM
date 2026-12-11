// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Agents;
using PCManager.Core.Cleanup;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>Scan wiring: the drive chip, one read-only scan, and the categories it produces.</summary>
public sealed partial class DeepCleanupViewModel
{
    private HealthCleanupRequest? _healthRequest;
    private AgentCacheCleanupRequest? _agentRequest;
    private bool _agentFilterEmpty;
    private bool _isFromHealthCheck;
    private int _healthCards;

    public override Task LoadAsync() => StartAsync();

    /// <summary>
    /// V8-06c2: the health check handed over its ticked cards instead of a profile preset. The next
    /// scan ticks exactly the rows those cards measured; an already-scanned window reticks at once.
    /// </summary>
    public void OpenFromHealthCheck(HealthCleanupRequest request)
    {
        ArgumentNullException.ThrowIfNull(request);

        _healthRequest = request;
        _healthCards = request.Cards;
        IsFromHealthCheck = true;

        if (HasGroups)
        {
            ApplyHealthTicks(request);
        }
    }

    /// <summary>
    /// V8-16: an agent row hands its measured cache rule to the one existing Deep cleanup window.
    /// The scan stays read-only and the approved-plan path is unchanged; only the visible rows are
    /// narrowed to the app that was clicked.
    /// </summary>
    public void OpenFromAgentCache(AgentCacheCleanupRequest request)
    {
        ArgumentNullException.ThrowIfNull(request);

        _agentRequest = request;
        _healthRequest = null;
        IsFromHealthCheck = false;

        if (HasGroups)
        {
            ApplyAgentFilter(request);
        }
    }

    /// <summary>True while the ticked rows came from the health check, not from a preset.</summary>
    public bool IsFromHealthCheck
    {
        get => _isFromHealthCheck;
        private set
        {
            if (SetProperty(ref _isFromHealthCheck, value))
            {
                OnPropertyChanged(nameof(FromHealthCheckText));
            }
        }
    }

    public string FromHealthCheckText => _healthCards == 1
        ? "From Health check · 1 card ticked"
        : $"From Health check · {_healthCards} cards ticked";

    /// <summary>A fresh window scans once; the drive chip is read at the same time.</summary>
    public async Task StartAsync()
    {
        if (IsScanning)
        {
            return;
        }

        await RefreshDriveAsync();
        await ScanAsync();
    }

    /// <summary>Stops the window's scan when it closes; a closed window never keeps working.</summary>
    public void CancelIfScanning() => CancelScan();

    private async Task RefreshDriveAsync()
    {
        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync();
            string root = Path.GetPathRoot(Environment.GetFolderPath(Environment.SpecialFolder.Windows)) ?? "C:\\";
            DriveSpace? system = drives.FirstOrDefault(drive =>
                    string.Equals(drive.Name, root, StringComparison.OrdinalIgnoreCase))
                ?? drives.FirstOrDefault();

            DriveChipText = system is null
                ? "No fixed drive reported"
                : $"Local Disk ({system.Name.TrimEnd('\\')}) · {ByteFormatter.Format(system.UsedBytes)} used of {ByteFormatter.Format(system.TotalBytes)}";
        }
        catch (Exception ex)
        {
            DriveChipText = "Drive information unavailable";
            _logger.Error("Deep cleanup drive read failed.", ex);
        }
    }

    private async Task ScanAsync()
    {
        _scanCancellation?.Dispose();
        _scanCancellation = new CancellationTokenSource();

        IsScanning = true;
        IsReviewVisible = false;
        PendingPlan = null;
        RunStatus = string.Empty;
        ScanStateText = "Scanning the supported cleanup roots (read-only)…";
        SetStep(0);

        try
        {
            CleanupScanResult result = await _scanner.ScanAsync(_scanCancellation.Token);
            _scan = result;
            BuildGroups(result);

            if (_agentRequest is { } agentRequest)
            {
                ApplyAgentFilter(agentRequest);
            }
            else if (_healthRequest is { } request)
            {
                // The handoff is a one-scan selection; a later Scan button uses the presets again.
                _healthRequest = null;
                ApplyHealthTicks(request);
            }
            else
            {
                // One-Click describes the Safe set exactly, so the window's ticks never depend on what
                // an individual scanner implementation happened to pre-tick.
                CleanupModes.Apply(CleanupModes.One, result.Items);
                SetActiveMode(CleanupModes.One);
                IsFromHealthCheck = false;

                foreach (CleanupGroupViewModel group in Groups)
                {
                    group.Refresh();
                }

                EvaluateSelection();

                ScanStateText = result.Items.Count == 0
                    ? "Nothing measurable was found in the supported roots."
                    : $"{result.Items.Count} row(s) measured at {result.ScannedUtc.ToLocalTime():HH:mm}. Ticked rows move to review, never straight to deletion.";
            }
            // After a verified run the refreshed numbers keep the Report step lit, so the summary
            // above the bar and the step header still agree.
            SetStep(HasResult ? 4 : _agentFilterEmpty ? 0 : 1);
        }
        catch (OperationCanceledException)
        {
            ScanStateText = "The scan was cancelled. Nothing was measured or removed.";
            SetStep(0);
        }
        catch (Exception ex)
        {
            ScanStateText = $"The scan failed: {ex.Message}";
            _logger.Error("Deep cleanup scan failed.", ex);
            SetStep(0);
        }
        finally
        {
            IsScanning = false;
            OnPropertyChanged(nameof(HasGroups));
            OnPropertyChanged(nameof(IsEmpty));
            OnPropertyChanged(nameof(CanReview));
            ReviewCommand.NotifyCanExecuteChanged();
            RunAdvancedCommand.NotifyCanExecuteChanged();
        }
    }

    /// <summary>Ticks the rows the health check's cards measured and says so above the list.</summary>
    private void ApplyHealthTicks(HealthCleanupRequest request)
    {
        int ticked = HealthCleanupSelection.Apply(
            request,
            Groups.SelectMany(group => group.Rows).Select(row => row.Candidate));

        ClearActiveMode();
        _agentFilterEmpty = false;
        IsFromHealthCheck = true;

        foreach (CleanupGroupViewModel group in Groups)
        {
            group.Refresh();
        }

        EvaluateSelection();

        ScanStateText = ticked == 0
            ? $"From the health check: {request.Cards} card(s) were ticked, but no measured row matches them. Nothing is ticked."
            : $"From the health check: {request.Cards} card(s) ticked {ticked} row(s), {ByteFormatter.Format(_selectedBytes)}. Review them; nothing is deleted until you confirm.";
        AdvancedHint = "Opened from the health check. Only the rows its ticked cards measured are selected.";
        SetStep(1);
    }

    private void ClearActiveMode()
    {
        foreach (DeepCleanupModeViewModel item in Modes)
        {
            item.IsActive = false;
        }
    }

    private void ApplyAgentFilter(AgentCacheCleanupRequest request)
    {
        List<CleanupCandidate> source = (_scan?.Items ?? Groups
                .SelectMany(group => group.Rows)
                .Select(row => row.Candidate))
            .ToList();

        List<CleanupCandidate> matching = source
            .Where(row => string.Equals(row.Rule.Id, request.RuleId, StringComparison.OrdinalIgnoreCase)
                          || string.Equals(row.Application, request.Application, StringComparison.OrdinalIgnoreCase))
            .ToList();

        foreach (CleanupCandidate row in matching)
        {
            row.IsSelected = row.Tier == CleanupTier.Safe && !row.IsRunning && row.Bytes > 0;
        }

        Groups.Clear();

        foreach (CleanupGroup group in CleanupGroups.Build(matching))
        {
            Groups.Add(new CleanupGroupViewModel(group, OnSelectionChanged));
        }

        ClearActiveMode();
        _agentFilterEmpty = matching.Count == 0;
        OnPropertyChanged(nameof(HasGroups));
        OnPropertyChanged(nameof(IsEmpty));
        OnPropertyChanged(nameof(CanReview));
        EvaluateSelection();

        ScanStateText = matching.Count == 0
            ? $"No measured cache row for {request.Application} is in the supported cleanup roots. " +
              "Its data is reported on Agents but left untouched."
            : $"Filtered to {request.Application}: {matching.Count} measured cache row(s), " +
              $"{ByteFormatter.Format(matching.Sum(row => row.Bytes))}. Review and confirm in this window.";
        AdvancedHint = $"Opened from Agent management · {request.Application} cache only. " +
                       "Other cleanup rows are hidden for this handoff.";
        SetStep(matching.Count == 0 ? 0 : 1);
    }

    private void BuildGroups(CleanupScanResult result)
    {
        Groups.Clear();

        foreach (CleanupGroup group in CleanupGroups.Build(result.Items))
        {
            Groups.Add(new CleanupGroupViewModel(group, OnSelectionChanged));
        }
    }

    private void CancelScan()
    {
        if (!IsScanning)
        {
            return;
        }

        _scanCancellation?.Cancel();
    }

}
