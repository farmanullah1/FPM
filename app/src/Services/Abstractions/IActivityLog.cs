// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;

namespace PCManager.Services.Abstractions;

/// <summary>
/// Appends a structured activity record. The URL is only included when <see cref="IncludeUrls"/> is true
/// (owner opt-in), so the default log is safe to share and does not leak browsing history.
/// </summary>
public interface IActivityLog
{
    /// <summary>When true, the URL field is written to the log. Off by default (V9-85).</summary>
    bool IncludeUrls { get; set; }

    /// <summary>Records one activity. Called from the downloads engine, the queue service, or the page.</summary>
    void Write(ActivityEntry entry);

    /// <summary>Reads the last <paramref name="count"/> entries, newest first.</summary>
    IReadOnlyList<ActivityEntry> Read(int count = 100);
}

/// <summary>One activity line: what happened, when, and (optionally) which URL.</summary>
public sealed record ActivityEntry(
    DateTimeOffset Timestamp,
    ActivityKind Kind,
    string ItemId,
    string? Name,
    string? Url,
    long? Bytes,
    string? Detail);

/// <summary>What kind of activity occurred.</summary>
public enum ActivityKind
{
    /// <summary>A download was added to the queue.</summary>
    Added,

    /// <summary>A download started transferring.</summary>
    Started,

    /// <summary>A download finished and the file was written.</summary>
    Finished,

    /// <summary>A download failed.</summary>
    Failed,

    /// <summary>A download was paused by the user.</summary>
    Paused,

    /// <summary>A paused download was resumed.</summary>
    Resumed,

    /// <summary>A download was cancelled and its partial data removed.</summary>
    Cancelled,

    /// <summary>A download was organized (moved to a type folder).</summary>
    Organized,

    /// <summary>A finished download was opened (Protected View for documents).</summary>
    Opened,
}