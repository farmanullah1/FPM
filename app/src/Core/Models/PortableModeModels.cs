// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>
/// v7 §19: portable mode keeps every write under .\Data and leaves the registry alone.
/// The status records which flag asked for it and, when it was refused, why — never a silent
/// switch of data location.
/// </summary>
public sealed record PortableModeStatus(bool IsPortable, string DataRoot, string Reason, string FlagSource)
{
    public const string NoFlag = "none";
    public const string FileFlag = "portable.flag";
    public const string ArgumentFlag = "--portable";

    public string ModeText => IsPortable ? "Portable mode" : "Installed mode";
}

/// <summary>
/// Decides the data root once at startup. It never moves or deletes existing data: portable mode
/// only chooses where new writes go, and falls back to the per-user folder when the portable
/// folder cannot be written.
/// </summary>
public static class PortableModeResolver
{
    public const string DataFolderName = "Data";
    public const string FlagFileName = "portable.flag";
    public const string FlagArgument = "--portable";

    public static PortableModeStatus Resolve(
        string? appDirectory,
        string defaultDataRoot,
        IReadOnlyList<string>? arguments,
        Func<string, bool>? canWriteDataFolder)
    {
        bool argumentFlag = arguments?.Any(argument =>
            string.Equals(argument, FlagArgument, StringComparison.OrdinalIgnoreCase)) == true;
        string? directory = string.IsNullOrWhiteSpace(appDirectory) ? null : appDirectory;

        bool fileFlag = false;
        if (directory is not null)
        {
            try
            {
                fileFlag = File.Exists(Path.Combine(directory, FlagFileName));
            }
            catch (Exception)
            {
                fileFlag = false;
            }
        }

        string source = argumentFlag
            ? PortableModeStatus.ArgumentFlag
            : fileFlag
                ? PortableModeStatus.FileFlag
                : PortableModeStatus.NoFlag;

        if (source == PortableModeStatus.NoFlag)
        {
            return new PortableModeStatus(
                IsPortable: false,
                defaultDataRoot,
                "No portable.flag or --portable was found, so FPM keeps its per-user data folder.",
                source);
        }

        if (directory is null)
        {
            return new PortableModeStatus(
                IsPortable: false,
                defaultDataRoot,
                "Portable mode was requested but the application folder could not be determined.",
                source);
        }

        string dataRoot;
        try
        {
            dataRoot = Path.Combine(Path.GetFullPath(directory), DataFolderName);
        }
        catch (Exception)
        {
            return new PortableModeStatus(
                IsPortable: false,
                defaultDataRoot,
                "Portable mode was requested but the application folder is not a valid path.",
                source);
        }

        if (canWriteDataFolder is null || !canWriteDataFolder(dataRoot))
        {
            return new PortableModeStatus(
                IsPortable: false,
                defaultDataRoot,
                $"Portable data folder {dataRoot} is not writable, so FPM stays on its per-user data folder.",
                source);
        }

        return new PortableModeStatus(
            IsPortable: true,
            dataRoot,
            $"Portable data stays in {dataRoot}; FPM writes no Run value or scheduled task.",
            source);
    }

    /// <summary>Creates the folder if needed and removes its probe file again; any failure means no.</summary>
    public static bool ProbeWritable(string directory)
    {
        try
        {
            Directory.CreateDirectory(directory);
            string probe = Path.Combine(directory, $".fpm-write-probe-{Guid.NewGuid():N}");
            File.WriteAllText(probe, "probe");
            File.Delete(probe);
            return true;
        }
        catch (Exception)
        {
            return false;
        }
    }
}
