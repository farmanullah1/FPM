// SPDX-License-Identifier: GPL-3.0-or-later
using System.Reflection;

namespace PCManager.Core;

/// <summary>
/// Product identity in one place.
///
/// Everything here is deliberately distinct from Microsoft PC Manager so the two
/// utilities can be installed side by side: different executable name, different
/// single-instance mutex, different settings folder, different registry root and a
/// different Run value name.
/// </summary>
public static class AppInfo
{
    private static bool _isDev;

    /// <summary>True only for <c>FPM.exe --dev</c>; everything below follows it.</summary>
    public static bool IsDevInstance => _isDev;

    /// <summary>Applies the dev identity. Called once at startup from the parsed command line.</summary>
    public static void UseDevIdentity(bool isDev) => _isDev = isDev;

    /// <summary>Name shown in the window title, tray tooltip and About card.</summary>
    public static string ProductName => _isDev ? "FPM DEV" : "FPM";

    /// <summary>Product subtitle / short description.</summary>
    public const string ProductSubtitle = "Windows PC Manager";

    /// <summary>Per-user AppUserModelID used for taskbar grouping and notifications.</summary>
    public static string AppUserModelId =>
        _isDev ? "FPM.Dev.Desktop.8A4F2C1E" : "FPM.Desktop.8A4F2C1E";

    /// <summary>
    /// Global\... mutex: "Global\" makes it machine-wide so a second launch in another
    /// session cannot start a duplicate copy either.
    /// </summary>
    public static string SingleInstanceMutexName =>
        _isDev ? "FPM_SingleInstance_DEV_8A4F2C1E" : @"Global\FPM_SingleInstance_8A4F2C1E";

    /// <summary>Folder name under %LOCALAPPDATA%.</summary>
    public const string DataFolderName = "FPM";

    /// <summary>Value name used under the per-user Run key (never "PCManager").</summary>
    public const string RunValueName = "FPM";

    /// <summary>HKCU Run key path.</summary>
    public const string RunKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Run";

    /// <summary>Registry root path for FPM in HKCU.</summary>
    public const string RegistryRootKey = @"Software\FPM";

    /// <summary>
    /// FPM's own version, read from the assembly (single source: <c>app/Directory.Build.props</c>
    /// sets <c>&lt;Version&gt;</c>). The installer reads the same property, so the binary, the
    /// setup and the docs can never disagree.
    /// </summary>
    public static string Version { get; } = ReadVersion();

    /// <summary>
    /// V8-18: the source commit the SDK wrote into the assembly's informational version
    /// ("1.0.0+&lt;sha&gt;"). "Unavailable" when a build has no source metadata.
    /// </summary>
    public static string Commit { get; } = ReadCommit();

    public static string CommitShort => Commit == "Unavailable"
        ? Commit
        : Commit[..Math.Min(7, Commit.Length)];

    private static string ReadVersion()
    {
        string value = ReadInformationalVersion();

        // "1.0.0+<commit>" is a build-metadata suffix, not part of the product version.
        int metadata = value.IndexOf('+', StringComparison.Ordinal);
        return metadata >= 0 ? value[..metadata] : value;
    }

    private static string ReadCommit()
    {
        string value = ReadInformationalVersion();
        int metadata = value.IndexOf('+', StringComparison.Ordinal);

        return metadata >= 0 && metadata + 1 < value.Length
            ? value[(metadata + 1)..]
            : "Unavailable";
    }

    private static string ReadInformationalVersion()
    {
        System.Reflection.Assembly assembly = typeof(AppInfo).Assembly;
        return assembly
                   .GetCustomAttribute<System.Reflection.AssemblyInformationalVersionAttribute>()?
                   .InformationalVersion
               ?? assembly.GetName().Version?.ToString(3)
               ?? "0.0.0";
    }

    /// <summary>%LOCALAPPDATA%\FPM — settings, logs and caches unless portable mode chose another root.</summary>
    public static string DataFolder => _dataFolderOverride ?? DefaultDataFolder;

    /// <summary>The installed per-user data folder; portable mode never rewrites this value.</summary>
    public static string DefaultDataFolder => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        DataFolderName);

    /// <summary>
    /// Applied once at startup (v7 §19) so services built afterwards resolve their files under the
    /// chosen root. Passing null restores the installed path, which tests and tooling rely on.
    /// </summary>
    public static void UseDataFolder(string? root)
        => _dataFolderOverride = string.IsNullOrWhiteSpace(root) ? null : root;

    private static string? _dataFolderOverride;

    /// <summary>%LOCALAPPDATA%\FPM\settings.json</summary>
    public static string SettingsFile => Path.Combine(DataFolder, "settings.json");

    /// <summary>%LOCALAPPDATA%\FPM\logs</summary>
    public static string LogFolder => Path.Combine(DataFolder, "logs");

    /// <summary>Legacy folder name under %LOCALAPPDATA% for migration.</summary>
    public const string LegacyDataFolderName = "FarmanullahPCManager";

    /// <summary>Legacy single instance mutex name.</summary>
    public const string LegacySingleInstanceMutexName = @"Global\FarmanullahPCManager_SingleInstance_8A4F2C1E";

    /// <summary>Process names that must never be trimmed or terminated by this app.</summary>
    public static readonly string[] ProtectedProcessNames =
    {
        "MSPCManager",              // Microsoft PC Manager shell
        "MSPCManagerService",       // Microsoft PC Manager service
        "MPCMDRUN",                 // Microsoft PC Manager helper
        "FarmanullahPCManager",      // legacy identity
        "FarmanullahPCManager.Helper",
        "FPM",                      // us
        "FPM.Helper",
        "System",
        "Idle",
        "Registry",
        "smss",
        "csrss",
        "wininit",
        "winlogon",
        "services",
        "lsass",
        "svchost",
        "dwm",
        "explorer",
        "fontdrvhost",
        "MsMpEng",
        "SecurityHealthService",
        "audiodg"
    };

    /// <summary>
    /// True for our own process, Windows critical processes, and Microsoft PC Manager processes.
    /// </summary>
    public static bool IsProtectedProcessName(string? processName)
    {
        if (string.IsNullOrWhiteSpace(processName))
        {
            return false;
        }

        return ProtectedProcessNames.Any(name =>
            processName.Equals(name, StringComparison.OrdinalIgnoreCase) ||
            (name.StartsWith("MSPCManager", StringComparison.OrdinalIgnoreCase) &&
             processName.StartsWith("MSPCManager", StringComparison.OrdinalIgnoreCase)) ||
            (name.StartsWith("FPM", StringComparison.OrdinalIgnoreCase) &&
             processName.StartsWith("FPM", StringComparison.OrdinalIgnoreCase)));
    }
}
