// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using Microsoft.Win32;
using PCManager.Core.Processes;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Protection;

/// <summary>
/// HM-07: reads the three Uninstall locations Windows keeps (HKLM 64-bit, HKLM 32-bit, HKCU) and
/// matches a running process. Both checks are read-only and return false on any access failure.
/// </summary>
public sealed class CoexistenceProbe : ICoexistenceProbe
{
    private const string UninstallRoot = @"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

    public Task<bool> IsMicrosoftPcManagerPresentAsync(CancellationToken cancellationToken = default)
        => Task.Run(() => IsPresent(cancellationToken), cancellationToken);

    private static bool IsPresent(CancellationToken cancellationToken)
    {
        try
        {
            foreach (RegistryView view in new[] { RegistryView.Registry64, RegistryView.Registry32 })
            {
                cancellationToken.ThrowIfCancellationRequested();

                using RegistryKey baseKey = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, view);
                using RegistryKey? root = baseKey.OpenSubKey(UninstallRoot);
                if (IsInUninstallKey(root, cancellationToken))
                {
                    return true;
                }
            }

            using (RegistryKey? userRoot = Registry.CurrentUser.OpenSubKey(UninstallRoot))
            {
                if (IsInUninstallKey(userRoot, cancellationToken))
                {
                    return true;
                }
            }
        }
        catch (Exception ex) when (ex is System.Security.SecurityException or UnauthorizedAccessException or IOException)
        {
            // An unreadable registry is "not detected", never "detected".
        }

        try
        {
            return Process.GetProcesses()
                .Any(process =>
                {
                    using (process)
                    {
                        return CoexistenceMatch.IsProcessName(process.ProcessName);
                    }
                });
        }
        catch (Exception ex) when (ex is InvalidOperationException or System.ComponentModel.Win32Exception)
        {
            return false;
        }
    }

    private static bool IsInUninstallKey(RegistryKey? root, CancellationToken cancellationToken)
    {
        if (root is null)
        {
            return false;
        }

        foreach (string name in root.GetSubKeyNames())
        {
            cancellationToken.ThrowIfCancellationRequested();

            if (CoexistenceMatch.IsUninstallKeyName(name))
            {
                return true;
            }

            using RegistryKey? entry = root.OpenSubKey(name);
            if (CoexistenceMatch.IsDisplayName(entry?.GetValue("DisplayName") as string))
            {
                return true;
            }
        }

        return false;
    }
}
