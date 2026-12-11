// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Core.Troubleshoot;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Troubleshoot;

public sealed class TroubleshootService : ITroubleshootService
{
    private readonly IElevationService _elevation;
    private readonly INetworkDiagnosticsService? _network;
    private readonly ISystemRepairService? _repair;
    private readonly IMaintenanceReadinessService? _readiness;
    private readonly IAppLogger _logger;

    public TroubleshootService(
        IElevationService elevation,
        IAppLogger logger,
        INetworkDiagnosticsService? network = null,
        ISystemRepairService? repair = null,
        IMaintenanceReadinessService? readiness = null)
    {
        _elevation = elevation;
        _logger = logger;
        _network = network;
        _repair = repair;
        _readiness = readiness;
    }

    public async Task<ElevationOutcome> RunAsync(
        TroubleshootFix fix,
        CancellationToken cancellationToken = default)
    {
        if (fix.RequiresElevation)
        {
            if (fix.HelperCommand is not { } command ||
                fix.Request is not { } request)
            {
                return ElevationOutcome.Failed("This fix does not define a typed helper request.");
            }

            ElevationOutcome outcome = await _elevation.RunTroubleshootAsync(
                command,
                request,
                cancellationToken);
            _logger.Info($"Troubleshoot {fix.Id}: cancelled={outcome.Cancelled}, success={outcome.Success}, {outcome.Message}");
            return outcome;
        }

        ElevationOutcome direct;
        switch (fix.Id)
        {
            case "network-diagnose":
                if (_network is null)
                {
                    direct = ElevationOutcome.Failed("Network diagnostics are unavailable.");
                    break;
                }

                var diagnosis = await _network.RunDiagnosticsAsync(cancellationToken);
                direct = new ElevationOutcome(
                    true,
                    false,
                    0,
                    0,
                    0,
                    diagnosis.OverallStatus);
                break;

            case "network-flush-dns":
                if (_network is null)
                {
                    direct = ElevationOutcome.Failed("Network diagnostics are unavailable.");
                    break;
                }

                OperationResult dns = await _network.FlushDnsCacheAsync(cancellationToken);
                direct = dns.Success
                    ? new ElevationOutcome(true, false, 0, 0, 0, dns.Message)
                    : ElevationOutcome.Failed(dns.Message);
                break;

            case "taskbar-restart-explorer":
                OperationResult explorer = _repair?.RestartExplorer()
                    ?? OperationResult.Fail("Taskbar repair service is unavailable.");
                direct = explorer.Success
                    ? new ElevationOutcome(true, false, 0, 0, 0, explorer.Message)
                    : ElevationOutcome.Failed(explorer.Message);
                break;

            case "fpm-readiness":
                if (_readiness is null)
                {
                    direct = ElevationOutcome.Failed("Maintenance readiness is unavailable.");
                    break;
                }

                var readiness = await _readiness.CheckReadinessAsync(cancellationToken);
                direct = new ElevationOutcome(
                    readiness.IsReady,
                    false,
                    0,
                    0,
                    0,
                    readiness.Summary);
                break;

            default:
                direct = ElevationOutcome.Failed("This troubleshoot fix is not implemented.");
                break;
        }

        _logger.Info($"Troubleshoot {fix.Id}: success={direct.Success}, cancelled={direct.Cancelled}, {direct.Message}");
        return direct;
    }
}
