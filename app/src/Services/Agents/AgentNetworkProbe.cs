// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Agents;

namespace PCManager.Services.Agents;

/// <summary>
/// Reads listening TCP ownership from the in-box netstat command. No socket is opened and no
/// packet is sent; only the table Windows already exposes is parsed.
/// </summary>
public static class AgentNetworkProbe
{
    public static IReadOnlyList<AgentPortFootprint> ReadListeningPorts(
        IReadOnlyDictionary<int, string> processNames)
    {
        ArgumentNullException.ThrowIfNull(processNames);

        string output = ReadNetstat();
        return ParseListeningPorts(output)
            .Where(row => processNames.ContainsKey(row.ProcessId))
            .Select(row => new AgentPortFootprint(
                row.Port,
                row.Protocol,
                processNames[row.ProcessId],
                row.ProcessId))
            .DistinctBy(row => (row.Port, row.Protocol, row.ProcessId))
            .OrderBy(row => row.Port)
            .ToList();
    }

    /// <summary>
    /// Parses the fixed netstat columns:
    /// <c>TCP  0.0.0.0:135  0.0.0.0:0  LISTENING  1234</c>.
    /// </summary>
    public static IReadOnlyList<(int Port, string Protocol, int ProcessId)> ParseListeningPorts(string output)
    {
        var rows = new List<(int Port, string Protocol, int ProcessId)>();

        foreach (string line in output.Split('\n'))
        {
            string[] parts = line.Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);

            if (parts.Length < 5
                || !parts[0].Equals("TCP", StringComparison.OrdinalIgnoreCase)
                || !parts[3].Equals("LISTENING", StringComparison.OrdinalIgnoreCase)
                || !int.TryParse(parts[4], out int pid))
            {
                continue;
            }

            string local = parts[1];
            int colon = local.LastIndexOf(':');

            if (colon < 0 || !int.TryParse(local[(colon + 1)..], out int port))
            {
                continue;
            }

            rows.Add((port, "TCP", pid));
        }

        return rows;
    }

    private static string ReadNetstat()
    {
        try
        {
            var startInfo = new ProcessStartInfo("netstat.exe", "-ano -p tcp")
            {
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
            };

            using Process? process = Process.Start(startInfo);

            if (process is null)
            {
                return string.Empty;
            }

            string output = process.StandardOutput.ReadToEnd();

            if (!process.WaitForExit(10_000))
            {
                try { process.Kill(entireProcessTree: true); } catch { /* already gone */ }
                return string.Empty;
            }

            return output;
        }
        catch
        {
            return string.Empty;
        }
    }
}
