// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Processes;

/// <summary>
/// HM-07: recognises Microsoft PC Manager from an Uninstall entry or a running process. Only
/// identification lives here — FPM never stops, edits or cleans anything of theirs.
/// </summary>
public static class CoexistenceMatch
{
    /// <summary>Process names Microsoft PC Manager ships (also in <see cref="AppInfo"/>'s protect list).</summary>
    private static readonly string[] ProcessNames =
    {
        "MSPCManager",
        "MSPCManagerService",
        "MSPCManagerCore",
        "MPCMDRUN",
    };

    /// <summary>The Uninstall subkey Microsoft PC Manager writes, 64-bit and 32-bit.</summary>
    public static bool IsUninstallKeyName(string? keyName) =>
        string.Equals(keyName, "MSPCManager", StringComparison.OrdinalIgnoreCase);

    /// <summary>An Uninstall entry named "Microsoft PC Manager" whatever the version suffix.</summary>
    public static bool IsDisplayName(string? displayName)
    {
        if (string.IsNullOrWhiteSpace(displayName))
        {
            return false;
        }

        return displayName.Contains("Microsoft", StringComparison.OrdinalIgnoreCase)
            && displayName.Contains("PC Manager", StringComparison.OrdinalIgnoreCase);
    }

    /// <summary>A running process whose name is one of Microsoft PC Manager's executables.</summary>
    public static bool IsProcessName(string? processName)
    {
        if (string.IsNullOrWhiteSpace(processName))
        {
            return false;
        }

        string name = processName.EndsWith(".exe", StringComparison.OrdinalIgnoreCase)
            ? processName[..^4]
            : processName;

        return ProcessNames.Any(n => string.Equals(n, name, StringComparison.OrdinalIgnoreCase));
    }
}
