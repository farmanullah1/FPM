// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>
/// v7 §9 Health Score: gathers what this PC can report and returns the deterministic score with each
/// deduction explained. It reads only; it never scans, cleans or changes anything.
/// </summary>
public interface IHealthScoreService
{
    Task<HealthScoreReport> EvaluateAsync(CancellationToken cancellationToken = default);
}
