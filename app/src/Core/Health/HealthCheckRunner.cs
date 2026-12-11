// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Health;

/// <summary>
/// Runs the seven health-check probes in order, isolating each one: a probe that throws becomes an
/// Unavailable stage with its reason, and cancelling stops the run and returns a partial report.
///
/// This class lives in Core and takes the probes as delegates, so it has no reference to any cleanup,
/// deletion or shell service — the stages it runs can only report.
/// </summary>
public sealed class HealthCheckRunner
{
    private readonly IReadOnlyList<HealthCheckProbe> _probes;

    public HealthCheckRunner(IEnumerable<HealthCheckProbe> probes)
    {
        ArgumentNullException.ThrowIfNull(probes);

        _probes = probes
            .OrderBy(probe => HealthCheckStages.OrderOf(probe.Stage))
            .ToList();

        if (_probes.Select(probe => probe.Stage).Distinct().Count() != _probes.Count)
        {
            throw new ArgumentException("Each health stage may appear only once.", nameof(probes));
        }
    }

    public IReadOnlyList<HealthCheckProbe> Probes => _probes;

    /// <param name="progress">
    /// Receives each stage the moment it starts, so the window can show the scanning chip before the
    /// slow stage returns. The finished result comes back from the task.
    /// </param>
    public async Task<HealthCheckReport> RunAsync(
        IProgress<HealthCheckStageResult>? progress = null,
        CancellationToken cancellationToken = default)
    {
        var results = _probes
            .Select(probe => new HealthCheckStageResult(
                probe.Stage,
                HealthCheckStages.Title(probe.Stage),
                HealthCheckOutcome.Pending,
                "Not checked yet."))
            .ToList();

        bool cancelled = false;

        for (int index = 0; index < _probes.Count; index++)
        {
            HealthCheckProbe probe = _probes[index];

            if (cancelled || cancellationToken.IsCancellationRequested)
            {
                cancelled = true;
                results[index] = results[index] with
                {
                    Outcome = HealthCheckOutcome.NotRun,
                    Detail = "Not checked — the check was cancelled.",
                };
                continue;
            }

            HealthCheckStageResult running = results[index] with
            {
                Outcome = HealthCheckOutcome.Running,
                Detail = "Scanning…",
            };
            results[index] = running;
            progress?.Report(running);

            try
            {
                HealthCheckStageResult answer = await probe.Run(cancellationToken).ConfigureAwait(false);

                results[index] = answer with
                {
                    Stage = probe.Stage,
                    Title = HealthCheckStages.Title(probe.Stage),
                };
            }
            catch (OperationCanceledException) when (cancellationToken.IsCancellationRequested)
            {
                cancelled = true;
                results[index] = results[index] with
                {
                    Outcome = HealthCheckOutcome.Cancelled,
                    Detail = "Stopped — the check was cancelled.",
                };
            }
            catch (Exception ex)
            {
                results[index] = new HealthCheckStageResult(
                    probe.Stage,
                    HealthCheckStages.Title(probe.Stage),
                    HealthCheckOutcome.Unavailable,
                    "Could not check: " + ex.Message);
            }

            // The window resolves this stage's chip and row the moment it answers instead of
            // leaving every earlier stage on "Scanning…" until the whole run ends.
            progress?.Report(results[index]);
        }

        bool completed = !cancelled && results.All(stage => stage.IsAnswered);
        return new HealthCheckReport(results, completed, cancelled);
    }
}
