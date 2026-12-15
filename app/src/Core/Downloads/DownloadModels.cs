// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;

namespace PCManager.Core.Downloads;

/// <summary>What kind of download a sidecar item is (`fpm_dl_ipc::DownloadKind`).</summary>
public enum DownloadKind
{
    /// <summary>A plain `http`/`https` file.</summary>
    Http,

    /// <summary>A torrent.</summary>
    Torrent,

    /// <summary>A video taken out of a page by the user's own `yt-dlp`.</summary>
    Video,

    /// <summary>A gallery taken out of a page by the user's own `gallery-dl`.</summary>
    Gallery,

    /// <summary>A kind this build does not know; shown as written rather than guessed at.</summary>
    Other,
}

/// <summary>Where a download is in its life (`fpm_dl_ipc::DownloadState`).</summary>
public enum DownloadState
{
    /// <summary>Accepted, waiting for a worker.</summary>
    Queued,

    /// <summary>Transferring.</summary>
    Running,

    /// <summary>Stopped by the user, resume data kept.</summary>
    Paused,

    /// <summary>Finished and written.</summary>
    Done,

    /// <summary>Gave up; the failure event carries the code.</summary>
    Failed,

    /// <summary>Removed by the user.</summary>
    Cancelled,

    /// <summary>A state this build does not know.</summary>
    Unknown,
}

/// <summary>
/// One download as the sidecar's `list` reports it (`fpm_dl_ipc::DownloadItem`, camelCase fields).
/// </summary>
public sealed record DownloadItem(
    string Id,
    string Url,
    string Dir,
    string? Name,
    DownloadKind Kind,
    DownloadState State,
    long Received,
    long? Total)
{
    /// <summary>
    /// What the row shows: the requested name, else the URL's last path segment, else the URL. The
    /// sidecar sends no name until the server supplies one, so a row is never blank.
    /// </summary>
    public string DisplayName
    {
        get
        {
            if (!string.IsNullOrWhiteSpace(Name))
            {
                return Name;
            }

            if (Uri.TryCreate(Url, UriKind.Absolute, out Uri? uri) && uri.Segments.Length > 0)
            {
                string last = Uri.UnescapeDataString(uri.Segments[^1]).Trim('/');

                if (last.Length > 0)
                {
                    return last;
                }
            }

            return Url;
        }
    }

    /// <summary>
    /// The share of the file already written, or <c>null</c> when the server sent no length — the
    /// page says "size unknown" rather than drawing 0 % for a download that is nearly finished.
    /// </summary>
    public double? Fraction => Total is > 0 ? (double)Received / Total.Value : null;

    /// <summary>
    /// The size as the page prints it. While a download is unfinished and the server sent a length
    /// it reads "received of total", so a row at 17 % cannot look like a finished 2.0 MB file; a
    /// finished one prints the file's size, and a server that sent no length says "Unavailable" with
    /// the bytes received so far.
    /// </summary>
    public string SizeText => Total switch
    {
        { } total when State is DownloadState.Done || Received >= total => FormatBytes(total),
        { } total => $"{FormatBytes(Received)} of {FormatBytes(total)}",
        null => $"Unavailable ({FormatBytes(Received)} so far)",
    };

    /// <summary>Formats a byte count the way the rest of FPM does: one decimal, IEC units.</summary>
    public static string FormatBytes(long bytes)
    {
        if (bytes < 0)
        {
            return "Unavailable";
        }

        string[] units = ["B", "KB", "MB", "GB", "TB"];
        double value = bytes;
        int unit = 0;

        while (value >= 1024 && unit < units.Length - 1)
        {
            value /= 1024;
            unit++;
        }

        return unit == 0
            ? string.Create(CultureInfo.InvariantCulture, $"{bytes} B")
            : string.Create(CultureInfo.InvariantCulture, $"{value:0.0} {units[unit]}");
    }
}
