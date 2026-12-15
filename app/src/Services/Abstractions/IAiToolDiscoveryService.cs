// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Agents;

namespace PCManager.Services.Abstractions;

/// <summary>
/// V8-16 read-only discovery. It may inspect executable paths, folder sizes, startup registrations,
/// scheduled-task names and listening-port ownership; it never opens an agent configuration file,
/// token store or chat database.
/// </summary>
public interface IAiToolDiscoveryService
{
    Task<AgentDiscoveryResult> DiscoverAsync(
        bool includeFootprint = true,
        CancellationToken cancellationToken = default);

    /// <summary>Writes the redacted Markdown report to an explicit path and returns the path.</summary>
    Task<string> ExportMarkdownAsync(
        AgentFootprintReport report,
        SandboxAvailability sandbox,
        string destinationPath,
        CancellationToken cancellationToken = default);
}
