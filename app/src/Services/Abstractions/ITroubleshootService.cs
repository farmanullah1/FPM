// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Elevation;
using PCManager.Core.Troubleshoot;

namespace PCManager.Services.Abstractions;

public interface ITroubleshootService
{
    Task<ElevationOutcome> RunAsync(
        TroubleshootFix fix,
        CancellationToken cancellationToken = default);
}
