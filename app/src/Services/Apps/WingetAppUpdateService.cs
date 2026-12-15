// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;

namespace PCManager.Services.Apps;

/// <summary>
/// A deliberately small winget spike: discover winget, list upgrades read-only, and update only
/// the package the UI explicitly passes after confirmation. Every argument is typed; no command
/// string is assembled from package data.
/// </summary>
public sealed class WingetAppUpdateService : IAppUpdateService
{
    private static readonly TimeSpan VersionTimeout = TimeSpan.FromSeconds(15);
    private static readonly TimeSpan ListTimeout = TimeSpan.FromSeconds(90);
    private static readonly TimeSpan UpgradeTimeout = TimeSpan.FromMinutes(10);

    public Task<AppUpdateScanResult> GetUpdatesAsync(CancellationToken cancellationToken = default) =>
        Task.Run(() =>
        {
            ProcessResult version = ProcessRunner.Run(
                "winget",
                new[] { "--version" },
                VersionTimeout);

            if (!version.Success)
            {
                return AppUpdateScanResult.Unavailable("Unavailable — winget not found.");
            }

            cancellationToken.ThrowIfCancellationRequested();

            ProcessResult listing = ProcessRunner.Run(
                "winget",
                WingetArguments.ListUpgrades,
                ListTimeout);

            if (!listing.Success)
            {
                string combined = listing.StandardOutput + "\n" + listing.StandardError;
                if (combined.Contains("No installed package found matching input criteria", StringComparison.OrdinalIgnoreCase) ||
                    combined.Contains("No applicable upgrade found", StringComparison.OrdinalIgnoreCase))
                {
                    return AppUpdateScanResult.Available(Array.Empty<AppUpdateInfo>());
                }

                return AppUpdateScanResult.Unavailable(
                    "Unavailable — winget could not list updates: " + listing.Message);
            }

            IReadOnlyList<AppUpdateInfo>? updates = WingetOutputParser.Parse(listing.StandardOutput);

            return updates is null
                ? AppUpdateScanResult.Unavailable("Unavailable — winget output could not be parsed.")
                : AppUpdateScanResult.Available(updates);
        }, cancellationToken);

    public Task<OperationResult> UpdateAsync(
        AppUpdateInfo update,
        CancellationToken cancellationToken = default) =>
        Task.Run(() =>
        {
            if (string.IsNullOrWhiteSpace(update.Id))
            {
                return OperationResult.Fail("The selected package has no winget ID.");
            }

            cancellationToken.ThrowIfCancellationRequested();

            ProcessResult result = ProcessRunner.Run(
                "winget",
                WingetArguments.Upgrade(update.Id),
                UpgradeTimeout);

            return result.Success
                ? OperationResult.Ok($"winget finished updating {update.Name}.")
                : OperationResult.Fail($"winget could not update {update.Name}: {result.Message}");
        }, cancellationToken);
}
