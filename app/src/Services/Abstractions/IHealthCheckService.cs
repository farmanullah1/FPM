// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Health;

namespace PCManager.Services.Abstractions;

/// <summary>
/// §7.1 Health check: runs the seven read-only stages over the services FPM already has and returns
/// each answer with its evidence. It never cleans, deletes or changes anything — Optimize now is a
/// separate, approved Deep cleanup plan.
/// </summary>
public interface IHealthCheckService
{
    Task<HealthCheckReport> RunAsync(
        IProgress<HealthCheckStageResult>? progress = null,
        CancellationToken cancellationToken = default);
}
