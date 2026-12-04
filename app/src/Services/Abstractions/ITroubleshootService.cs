using PCManager.Core.Elevation;
using PCManager.Core.Troubleshoot;

namespace PCManager.Services.Abstractions;

public interface ITroubleshootService
{
    Task<ElevationOutcome> RunAsync(
        TroubleshootFix fix,
        CancellationToken cancellationToken = default);
}
