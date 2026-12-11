// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Formatting;

namespace PCManager.Core.Models;

/// <summary>Tabs of the shared Files page (§M3).</summary>
public enum FilesTab
{
    Downloads,
    LargeFiles,
    Duplicates
}

/// <summary>Type filter chips for Large files (ST-04).</summary>
public enum LargeFileCategory
{
    All,
    Video,
    Archive,
    Installer,
    DiskImage,
    Other
}

/// <summary>Ordering choices for the large-file list (ST-04).</summary>
public enum LargeFileSort
{
    Size,
    Name,
    Modified,
    Location
}

/// <summary>Age and type filter chips for Downloads (ST-06).</summary>
public enum DownloadsFilter
{
    All,
    OlderThan30Days,
    OlderThan90Days,
    OlderThan180Days,
    Installers,
    ExtractedArchives
}

/// <summary>Keep-copy strategy for Duplicate groups (ST-05).</summary>
public enum DuplicateKeepRule
{
    Oldest,
    Newest,
    InFolder
}

/// <summary>
/// Pure classification and selection rules for the Files page (Core, no WPF).
/// </summary>
public static class FilesClassifier
{
    private static readonly HashSet<string> VideoExtensions = new(StringComparer.OrdinalIgnoreCase)
    {
        ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".webm", ".flv", ".m4v"
    };

    private static readonly HashSet<string> ArchiveExtensions = new(StringComparer.OrdinalIgnoreCase)
    {
        ".zip", ".7z", ".rar", ".tar", ".gz", ".bz2", ".xz", ".zst"
    };

    private static readonly HashSet<string> InstallerExtensions = new(StringComparer.OrdinalIgnoreCase)
    {
        ".exe", ".msi", ".msix", ".msixbundle", ".appx", ".appxbundle"
    };

    private static readonly HashSet<string> DiskImageExtensions = new(StringComparer.OrdinalIgnoreCase)
    {
        ".iso", ".img", ".vhd", ".vhdx", ".wim", ".esd"
    };

    private static readonly HashSet<string> ImageExtensions = new(StringComparer.OrdinalIgnoreCase)
    {
        ".png", ".jpg", ".jpeg", ".bmp", ".gif", ".webp"
    };

    public static LargeFileCategory ClassifyLargeFile(string path)
    {
        string ext = Path.GetExtension(path);
        if (VideoExtensions.Contains(ext)) return LargeFileCategory.Video;
        if (ArchiveExtensions.Contains(ext)) return LargeFileCategory.Archive;
        if (InstallerExtensions.Contains(ext)) return LargeFileCategory.Installer;
        if (DiskImageExtensions.Contains(ext)) return LargeFileCategory.DiskImage;
        return LargeFileCategory.Other;
    }

    public static string CategoryLabel(LargeFileCategory category) => category switch
    {
        LargeFileCategory.Video => "Video",
        LargeFileCategory.Archive => "Archive",
        LargeFileCategory.Installer => "Installer",
        LargeFileCategory.DiskImage => "Disk image",
        LargeFileCategory.Other => "Other",
        _ => "All"
    };

    public static bool IsInstaller(string path) =>
        InstallerExtensions.Contains(Path.GetExtension(path));

    public static bool IsArchive(string path) =>
        ArchiveExtensions.Contains(Path.GetExtension(path));

    public static bool IsImageFile(string path) =>
        ImageExtensions.Contains(Path.GetExtension(path));

    public static bool HasExtractedSibling(string archivePath, Func<string, bool> directoryExists)
    {
        if (!IsArchive(archivePath))
        {
            return false;
        }

        string? dir = Path.GetDirectoryName(archivePath);
        string name = Path.GetFileNameWithoutExtension(archivePath);
        if (string.IsNullOrWhiteSpace(dir) || string.IsNullOrWhiteSpace(name))
        {
            return false;
        }

        return directoryExists(Path.Combine(dir, name));
    }

    /// <summary>
    /// Chooses which copy of a duplicate group to keep. Never returns a path outside <paramref name="group"/>.
    /// </summary>
    public static string SelectKeepPath(
        DuplicateGroup group,
        DuplicateKeepRule rule,
        string? preferredFolder = null,
        Func<string, DateTime>? lastWriteUtc = null)
    {
        if (group.Paths.Count == 0)
        {
            return group.KeepPath;
        }

        if (rule == DuplicateKeepRule.InFolder && !string.IsNullOrWhiteSpace(preferredFolder))
        {
            string normalizedFolder = preferredFolder.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar)
                + Path.DirectorySeparatorChar;
            string? inFolder = group.Paths.FirstOrDefault(p =>
                p.StartsWith(normalizedFolder, StringComparison.OrdinalIgnoreCase));
            if (!string.IsNullOrWhiteSpace(inFolder))
            {
                return inFolder;
            }
        }

        if (lastWriteUtc is not null && (rule == DuplicateKeepRule.Newest || rule == DuplicateKeepRule.Oldest))
        {
            IOrderedEnumerable<string> ordered = rule == DuplicateKeepRule.Newest
                ? group.Paths.OrderByDescending(lastWriteUtc).ThenBy(p => p, StringComparer.OrdinalIgnoreCase)
                : group.Paths.OrderBy(lastWriteUtc).ThenBy(p => p, StringComparer.OrdinalIgnoreCase);
            return ordered.First();
        }

        return group.KeepPath;
    }

    public static string FormatSelectionSummary(int count, long bytes) =>
        count == 0
            ? "Nothing selected"
            : $"{count} selected · {ByteFormatter.Format(bytes)}";
}
