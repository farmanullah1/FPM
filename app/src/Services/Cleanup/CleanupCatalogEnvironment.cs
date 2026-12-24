// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Elevation;

namespace PCManager.Services.Cleanup;

/// <summary>
/// The folder roots, existence probes and elevated-target lookup used by
/// <see cref="CleanupRuleCatalog"/>. The production constructor reads the process environment,
/// the real disk and <see cref="ElevatedCleanTargets"/>; the internal constructor lets the
/// golden-vector tests run the exact catalog logic against synthetic folders without depending
/// on what happens to be installed on the test machine.
/// </summary>
internal sealed record CleanupCatalogEnvironment(
    string LocalAppData,
    string RoamingAppData,
    string UserProfile,
    string ProgramData,
    string WindowsFolder,
    string TempPath,
    Func<string, bool> DirectoryExists,
    Func<string, bool> FileExists,
    Func<string, string[]> GetDirectories,
    Func<string, ElevatedCleanTarget> ElevatedTarget,
    bool DebugAttached)
{
    public static CleanupCatalogEnvironment FromProcess() => new(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),
        Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData),
        Environment.GetFolderPath(Environment.SpecialFolder.Windows),
        Path.GetTempPath(),
        Directory.Exists,
        File.Exists,
        Directory.GetDirectories,
        ElevatedCleanTargets.Get,
        Debugger.IsAttached);
}
