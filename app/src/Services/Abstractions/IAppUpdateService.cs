// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>
/// Read-only winget update discovery plus one user-confirmed package update at a time.
/// Implementations must never update a package without a separate call from the UI.
/// </summary>
public interface IAppUpdateService
{
    Task<AppUpdateScanResult> GetUpdatesAsync(CancellationToken cancellationToken = default);

    Task<OperationResult> UpdateAsync(AppUpdateInfo update, CancellationToken cancellationToken = default);
}
