// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;

namespace PCManager.Core.Organizer;

/// <summary>
/// One organizer rule. OR1 (Downloads organizer) sorts finished downloads by type/date/source into
/// sub-folders (Documents, Images, Archives, Installers, Video, Audio); preview table (file → destination)
/// with per-row skip; runs on demand (V9-85, V9-05 §23.1).
/// </summary>
public sealed record OrganizerRule(
    string Id,
    string Name,
    string Description,
    IReadOnlyList<OrganizerCategory> Categories,
    bool DryRunByDefault = true);

/// <summary>
/// One destination category with its file extension patterns and folder name.</summary>
public sealed record OrganizerCategory(
    string Name,
    string FolderName,
    IReadOnlyList<string> Extensions);

/// <summary>
/// One row in the organizer preview: a source file and its proposed destination.</summary>
public sealed record OrganizerPreviewRow(
    string SourcePath,
    string DestinationPath,
    string Category,
    bool CanSkip = true);

/// <summary>
/// Result of running an organizer rule (dry-run or actual).</summary>
public sealed record OrganizerResult(
    bool Succeeded,
    IReadOnlyList<OrganizerPreviewRow> Preview,
    IReadOnlyList<string> MovedFiles,
    string? Error);

/// <summary>
/// The built-in organizer rules. Currently only OR1 (Downloads organizer).</summary>
public static class OrganizerRules
{
    /// <summary>OR1: Downloads organizer - sorts finished downloads by type into sub-folders.</summary>
    public static readonly OrganizerRule DownloadsOrganizer = new(
        Id: "OR1",
        Name: "Downloads organizer",
        Description: "Rule-based sort by type/date/source into sub-folders (Documents, Images, Archives, Installers, Video, Audio); preview table (file → destination) with per-row skip; runs on demand.",
        Categories: new[]
        {
            new OrganizerCategory("Documents", "Documents", new[] { ".pdf", ".doc", ".docx", ".txt", ".rtf", ".odt", ".xls", ".xlsx", ".ppt", ".pptx" }),
            new OrganizerCategory("Images", "Images", new[] { ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".tiff", ".webp", ".heic", ".svg" }),
            new OrganizerCategory("Archives", "Archives", new[] { ".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz", ".iso" }),
            new OrganizerCategory("Installers", "Installers", new[] { ".exe", ".msi", ".appx", ".msix" }),
            new OrganizerCategory("Video", "Video", new[] { ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v" }),
            new OrganizerCategory("Audio", "Audio", new[] { ".mp3", ".flac", ".wav", ".ogg", ".m4a", ".aac", ".wma" }),
        },
        DryRunByDefault: true);
}