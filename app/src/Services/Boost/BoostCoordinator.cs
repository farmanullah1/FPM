// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Boost;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Boost;

/// <summary>
/// One Boost run for the whole app (U7/W5). Home and the floating toolbar both call this, so they
/// share the state machine, the temporary-file rule and the result text instead of each running
/// their own trim.
/// </summary>
public sealed class BoostCoordinator
{
    private readonly IPcBoostService _boost;
    private readonly IAppLogger _logger;
    private readonly TimeSpan _settleDelay;
    private readonly object _gate = new();
    private CancellationTokenSource? _runCancellation;

    public BoostCoordinator(IPcBoostService boost, IAppLogger logger, TimeSpan? settleDelay = null)
    {
        _boost = boost;
        _logger = logger;
        _settleDelay = settleDelay ?? BoostVisualPolicy.SettleDelay;
    }

    public event EventHandler? Changed;

    public BoostPhase Phase { get; private set; } = BoostPhase.Idle;

    public string Headline { get; private set; } = "Ready";

    public string ResultText { get; private set; } = string.Empty;

    public long TempFreedBytes { get; private set; }

    public MemoryTrimResult? LastResult { get; private set; }

    public bool IsBusy => BoostPolicy.IsBusy(Phase);

    /// <summary>True when the last run stopped on request, so the button lands instead of flying out.</summary>
    public bool WasCancelled { get; private set; }

    public void Cancel()
    {
        lock (_gate)
        {
            if (!IsBusy)
            {
                return;
            }

            _runCancellation?.Cancel();
        }
    }

    /// <summary>
    /// Runs one Boost. A second press while busy is ignored rather than queued, and temporary files
    /// are only released when the trigger is manual and the §4 consent decision allows it.
    /// </summary>
    public async Task RunAsync(
        BoostTrigger trigger,
        bool allowTempCleanup = false,
        CancellationToken cancellationToken = default)
    {
        lock (_gate)
        {
            if (IsBusy)
            {
                return;
            }

            WasCancelled = false;
            _runCancellation = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
            SetPhase(BoostPhase.Measuring, "Measuring memory…");
        }

        CancellationToken runToken = _runCancellation!.Token;
        try
        {
            MemorySnapshot before = _boost.GetMemorySnapshot();
            SetPhase(BoostPhase.Working, "Trimming process working sets…");

            MemoryTrimResult trim = await _boost.OptimizeAsync(runToken).ConfigureAwait(false);
            long freed = 0;

            // The shared rule: only an explicit press with consent may delete temporary files,
            // and only the Safe-tier user temp folder.
            if (BoostPolicy.AllowsTempCleanup(trigger, allowTempCleanup))
            {
                SetPhase(BoostPhase.Working, "Releasing temporary files…");
                freed = await _boost.CleanSafeTempFilesAsync(runToken).ConfigureAwait(false);
            }

            LastResult = trim;
            TempFreedBytes = freed;
            ResultText =
                $"{ByteFormatter.Format(freed)} of temporary files were released · memory " +
                $"{trim.Before.LoadPercent:0}% → {trim.After.LoadPercent:0}%";
            SetPhase(BoostPhase.Completed, Describe(trim, freed));
            _ = ReturnToIdleAfterResultAsync();

            _logger.Info(
                $"Boost ({trigger}): {trim.WorkingSetsTrimmed} working sets trimmed, available " +
                $"{before.AvailableBytes} -> {trim.After.AvailableBytes} bytes, {freed} bytes of temp removed.");
        }
        catch (OperationCanceledException)
        {
            WasCancelled = true;
            SetPhase(BoostPhase.Idle, "Boost cancelled.");
        }
        catch (Exception ex)
        {
            SetPhase(BoostPhase.Failed, $"Boost failed: {ex.Message}");
            _logger.Error("Boost failed.", ex);
        }
        finally
        {
            lock (_gate)
            {
                _runCancellation?.Dispose();
                _runCancellation = null;
            }
        }
    }

    private async Task ReturnToIdleAfterResultAsync()
    {
        await Task.Delay(_settleDelay).ConfigureAwait(false);

        lock (_gate)
        {
            if (Phase == BoostPhase.Completed)
            {
                SetPhase(BoostPhase.Idle, "Ready");
            }
        }
    }

    private static string Describe(MemoryTrimResult trim, long freed)
    {
        // §7.2.4: the status line counts real values — temp released and the memory move.
        string files = freed > 0
            ? $"{ByteFormatter.Format(freed)} of temporary files were released"
            : "No temporary files were released";
        string memory = $"memory {trim.Before.LoadPercent:0}% → {trim.After.LoadPercent:0}%";
        return $"{files} · {memory}";
    }

    private void SetPhase(BoostPhase phase, string headline)
    {
        Phase = phase;
        Headline = headline;
        Changed?.Invoke(this, EventArgs.Empty);
    }
}
