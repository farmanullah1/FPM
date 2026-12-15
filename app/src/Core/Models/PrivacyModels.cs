// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;

namespace PCManager.Core.Models;

/// <summary>One place on disk FPM actually writes, with its real path and retention rule.</summary>
public sealed record DataLocation(
    string Key,
    string Label,
    string Path,
    bool IsFolder,
    string Retention,
    string Detail);

public sealed record DataLocationStatus(
    DataLocation Location,
    bool Exists,
    long Bytes,
    int Files,
    string? UnavailableReason)
{
    public string SizeText => UnavailableReason is not null
        ? "Unavailable"
        : !Exists
            ? "Not created yet"
            : Location.IsFolder
                ? $"{ByteFormatter.Format(Bytes)} in {Files:N0} file(s)"
                : ByteFormatter.Format(Bytes);

    public string ExistsText => UnavailableReason is not null
        ? "Unavailable"
        : Exists ? "On disk" : "Not created yet";
}

/// <summary>v7 §18 Privacy: exact local paths, their retention and what is never stored.</summary>
public sealed record PrivacyReport(
    string DataRoot,
    string ModeText,
    string ModeReason,
    IReadOnlyList<DataLocationStatus> Locations,
    string NetworkText,
    string NotStoredText)
{
    public string LocationCountText => $"{Locations.Count} location(s) listed.";
}
