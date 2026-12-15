// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;

namespace PCManager.Services.Downloads;

/// <summary>
/// The two filesystem jobs around a sidecar start: waiting for the <c>ipc.json</c> a live engine
/// writes, and removing the one a dead engine left behind. Kept out of the supervisor so the rule
/// "a discovery file is only believed while its pid is alive" can be read in one place.
/// </summary>
public static class SidecarStartup
{
    private static readonly TimeSpan PollInterval = TimeSpan.FromMilliseconds(100);

    /// <summary>
    /// Waits for a discovery file that belongs to a live process. A crash leaves the file behind, and
    /// its pipe name would then point at nobody, so a pid that is gone does not count.
    /// </summary>
    /// <returns>The entry, or <c>null</c> when the timeout passed or the process exited first.</returns>
    public static async Task<DownloadsDiscovery?> WaitForDiscoveryAsync(
        string discoveryPath,
        ISidecarProcess process,
        TimeSpan timeout,
        CancellationToken cancellationToken)
    {
        DateTime deadline = DateTime.UtcNow + timeout;

        while (DateTime.UtcNow < deadline)
        {
            if (DownloadsDiscovery.TryLoad(discoveryPath, out DownloadsDiscovery? discovery)
                && discovery is not null
                && IsAlive(discovery.ProcessId))
            {
                return discovery;
            }

            if (process.HasExited)
            {
                return null;
            }

            await Task.Delay(PollInterval, cancellationToken).ConfigureAwait(false);
        }

        return null;
    }

    /// <summary>True while a process with this id exists; the test for a discovery file's age.</summary>
    public static bool IsAlive(int processId)
    {
        if (processId <= 0)
        {
            return false;
        }

        try
        {
            using Process process = Process.GetProcessById(processId);
            return !process.HasExited;
        }
        catch (ArgumentException)
        {
            return false;
        }
        catch (InvalidOperationException)
        {
            return false;
        }
    }

    /// <summary>Removes a discovery file whose engine is being ended by force.</summary>
    public static void DeleteDiscoveryFile(string path)
    {
        try
        {
            if (File.Exists(path))
            {
                File.Delete(path);
            }
        }
        catch (IOException)
        {
            // The engine deletes it on exit; a locked file is its job, not this method's.
        }
        catch (UnauthorizedAccessException)
        {
            // Same.
        }
    }
}
