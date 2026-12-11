// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using Microsoft.Win32;
using PCManager.Core.Agents;

namespace PCManager.Services.Agents;

/// <summary>
/// File, folder-size and edition probes. The only file metadata read is the Win32 version resource;
/// no agent configuration is opened.
/// </summary>
public static class AgentInstallProbe
{
    private const int MaxFilesPerRoot = 250_000;

    public static string? ResolveExecutable(AiAgentDefinition definition)
    {
        foreach (string candidate in definition.ExecutablePaths)
        {
            if (File.Exists(candidate))
            {
                return candidate;
            }
        }

        // Some installers use a different product folder name. Search one level under the two
        // documented install roots for the exact executable name, never the whole drive.
        string executable = Path.GetFileName(definition.ExecutablePaths.FirstOrDefault() ?? string.Empty);

        if (string.IsNullOrWhiteSpace(executable))
        {
            return null;
        }

        string[] roots =
        {
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs"),
            Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),
        };

        foreach (string root in roots)
        {
            try
            {
                if (!Directory.Exists(root))
                {
                    continue;
                }

                foreach (string folder in Directory.EnumerateDirectories(root))
                {
                    string candidate = Path.Combine(folder, executable);

                    if (File.Exists(candidate))
                    {
                        return candidate;
                    }
                }
            }
            catch
            {
                // An unreadable install root is not evidence that the app is absent.
            }
        }

        return null;
    }

    public static string ReadVersion(string executablePath)
    {
        try
        {
            FileVersionInfo info = FileVersionInfo.GetVersionInfo(executablePath);
            string? version = info.ProductVersion ?? info.FileVersion;

            return string.IsNullOrWhiteSpace(version) ? "Unavailable" : version.Trim();
        }
        catch
        {
            return "Unavailable";
        }
    }

    public static long MeasureFolder(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !Directory.Exists(path))
        {
            return 0;
        }

        long bytes = 0;
        int files = 0;

        try
        {
            var options = new EnumerationOptions
            {
                IgnoreInaccessible = true,
                RecurseSubdirectories = true,
                AttributesToSkip = FileAttributes.ReparsePoint,
            };

            foreach (string file in Directory.EnumerateFiles(path, "*", options))
            {
                try
                {
                    bytes += new FileInfo(file).Length;
                }
                catch
                {
                    // A file may disappear between enumeration and measurement.
                }

                if (++files >= MaxFilesPerRoot)
                {
                    break;
                }
            }
        }
        catch
        {
            // Locked or permission-denied roots contribute nothing measurable.
        }

        return bytes;
    }

    public static string ReadEdition()
    {
        try
        {
            using RegistryKey? key = Registry.LocalMachine.OpenSubKey(
                @"SOFTWARE\Microsoft\Windows NT\CurrentVersion");

            if (key is null)
            {
                return "Unavailable";
            }

            string? edition = key.GetValue("EditionID") as string
                              ?? key.GetValue("ProductName") as string;

            return string.IsNullOrWhiteSpace(edition) ? "Unavailable" : edition.Trim();
        }
        catch
        {
            return "Unavailable";
        }
    }

    public static bool SandboxExecutableExists()
    {
        string system = Environment.GetFolderPath(Environment.SpecialFolder.System);
        return File.Exists(Path.Combine(system, "WindowsSandbox.exe"));
    }
}
