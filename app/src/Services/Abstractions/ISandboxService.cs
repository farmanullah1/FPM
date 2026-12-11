// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Agents;
using PCManager.Core.Elevation;

namespace PCManager.Services.Abstractions;

/// <summary>
/// Detects the real Windows Sandbox feature, enables the optional feature through the elevated
/// helper when the edition supports it, and writes a .wsb. It refuses on Windows Home and never
/// restarts Windows.
/// </summary>
public interface ISandboxService
{
    SandboxAvailability GetAvailability();

    Task<SandboxDeploymentResult> CreateAndDeployAsync(
        AiAgentInfo? agent,
        SandboxOptions options,
        CancellationToken cancellationToken = default);

    /// <summary>One confirmed, typed helper command; declined UAC is returned, never retried.</summary>
    Task<ElevationOutcome> EnableFeatureAsync(CancellationToken cancellationToken = default);
}
