// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Downloads;

namespace PCManager.Services.Downloads;

/// <summary>The `list` answer, or the sentence explaining why there is none.</summary>
public sealed record DownloadsListResult(IReadOnlyList<DownloadItem> Items, string? Error)
{
    /// <summary>True when the sidecar answered; an empty list is still an answer.</summary>
    public bool Succeeded => Error is null;

    /// <summary>A refused command, with nothing invented to fill the list.</summary>
    public static DownloadsListResult Failed(string error) => new([], error);
}

/// <summary>
/// Speaks the contract's commands over a handshaken session (`docs/dev/DOWNLOADS_IPC.md`). Only the
/// commands the page needs today are here: `add`, `pause`, `resume`, `cancel` and the detail sheet's
/// fields arrive with their own card, so nothing is written that nothing calls.
/// </summary>
public sealed class DownloadsClient
{
    /// <summary>The contract's command acknowledgement window.</summary>
    public static readonly TimeSpan CommandTimeout = TimeSpan.FromSeconds(10);

    private readonly ISidecarSession _session;
    private readonly TimeSpan _timeout;

    /// <param name="session">A session the supervisor already handshook.</param>
    /// <param name="timeout">Defaults to the contract's 10 s; shortened in tests.</param>
    public DownloadsClient(ISidecarSession session, TimeSpan? timeout = null)
    {
        _session = session;
        _timeout = timeout ?? CommandTimeout;
    }

    /// <summary>
    /// Asks for every known download. Events the sidecar sends in between (`progress`, `state`,
    /// `completed`, `failed`) are skipped: the answer is the `items` line or an `error`.
    /// </summary>
    public async Task<DownloadsListResult> ListAsync(CancellationToken cancellationToken = default)
    {
        try
        {
            await _session.SendLineAsync("{\"type\":\"list\"}", cancellationToken)
                .ConfigureAwait(false);
        }
        catch (Exception ex) when (ex is IOException or ObjectDisposedException or InvalidOperationException)
        {
            return DownloadsListResult.Failed("The download engine closed the connection.");
        }

        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        timeout.CancelAfter(_timeout);

        while (true)
        {
            string? line;

            try
            {
                line = await _session.ReadLineAsync(timeout.Token).ConfigureAwait(false);
            }
            catch (OperationCanceledException) when (!cancellationToken.IsCancellationRequested)
            {
                return DownloadsListResult.Failed(
                    $"The download engine did not answer within {_timeout.TotalSeconds:0} seconds.");
            }
            catch (Exception ex) when (ex is IOException or ObjectDisposedException)
            {
                return DownloadsListResult.Failed("The download engine closed the connection.");
            }

            if (line is null)
            {
                return DownloadsListResult.Failed("The download engine closed the connection.");
            }

            switch (Read(line))
            {
                case MessageRead.Items:
                    return new DownloadsListResult(ReadItems(line), null);

                case MessageRead.Error:
                    return DownloadsListResult.Failed(ReadError(line));

                case MessageRead.Event:
                    // Progress for a download the page has not listed yet; the answer is still ahead.
                    continue;

                default:
                    return DownloadsListResult.Failed(
                        "The download engine answered outside the protocol.");
            }
        }
    }

    private enum MessageRead
    {
        Items,
        Error,
        Event,
        Unknown,
    }

    private static MessageRead Read(string line)
    {
        string? type = ReadType(line);

        return type switch
        {
            "items" => MessageRead.Items,
            "error" => MessageRead.Error,
            "progress" or "state" or "completed" or "failed" or "added" or "limits" or "bye"
                => MessageRead.Event,
            _ => MessageRead.Unknown,
        };
    }

    private static string? ReadType(string line)
    {
        try
        {
            using JsonDocument document = JsonDocument.Parse(line);

            return document.RootElement.ValueKind == JsonValueKind.Object
                && document.RootElement.TryGetProperty("type", out JsonElement type)
                && type.ValueKind == JsonValueKind.String
                    ? type.GetString()
                    : null;
        }
        catch (JsonException)
        {
            return null;
        }
    }

    private static string ReadError(string line)
    {
        try
        {
            using JsonDocument document = JsonDocument.Parse(line);

            return document.RootElement.TryGetProperty("message", out JsonElement message)
                && message.ValueKind == JsonValueKind.String
                && message.GetString() is { Length: > 0 } text
                    ? text
                    : "The download engine refused the request.";
        }
        catch (JsonException)
        {
            return "The download engine answered outside the protocol.";
        }
    }

    private static IReadOnlyList<DownloadItem> ReadItems(string line)
    {
        try
        {
            using JsonDocument document = JsonDocument.Parse(line);

            if (!document.RootElement.TryGetProperty("items", out JsonElement items)
                || items.ValueKind != JsonValueKind.Array)
            {
                return [];
            }

            var list = new List<DownloadItem>();

            foreach (JsonElement element in items.EnumerateArray())
            {
                if (ReadItem(element) is { } item)
                {
                    list.Add(item);
                }
            }

            return list;
        }
        catch (JsonException)
        {
            return [];
        }
    }

    private static DownloadItem? ReadItem(JsonElement element)
    {
        if (element.ValueKind != JsonValueKind.Object
            || !TryGetString(element, "id", out string id)
            || !TryGetString(element, "url", out string url)
            || !TryGetString(element, "dir", out string dir))
        {
            return null;
        }

        string? name = OptionalString(element, "name");

        return new DownloadItem(
            id,
            url,
            dir,
            string.IsNullOrWhiteSpace(name) ? null : name,
            ReadKind(OptionalString(element, "kind")),
            ReadState(OptionalString(element, "state")),
            TryGetNumber(element, "received") ?? 0,
            TryGetNumber(element, "total"));
    }

    private static bool TryGetString(JsonElement element, string name, out string value)
    {
        value = string.Empty;

        if (!element.TryGetProperty(name, out JsonElement property)
            || property.ValueKind != JsonValueKind.String)
        {
            return false;
        }

        value = property.GetString() ?? string.Empty;
        return true;
    }

    private static string? OptionalString(JsonElement element, string name) =>
        TryGetString(element, name, out string text) ? text : null;

    private static long? TryGetNumber(JsonElement element, string name) =>
        element.TryGetProperty(name, out JsonElement property)
        && property.ValueKind == JsonValueKind.Number
        && property.TryGetInt64(out long number)
            ? number
            : null;

    private static DownloadKind ReadKind(string? kind) => kind switch
    {
        "http" => DownloadKind.Http,
        "torrent" => DownloadKind.Torrent,
        "video" => DownloadKind.Video,
        "gallery" => DownloadKind.Gallery,
        _ => DownloadKind.Other,
    };

    private static DownloadState ReadState(string? state) => state switch
    {
        "queued" => DownloadState.Queued,
        "running" => DownloadState.Running,
        "paused" => DownloadState.Paused,
        "done" => DownloadState.Done,
        "failed" => DownloadState.Failed,
        "cancelled" => DownloadState.Cancelled,
        _ => DownloadState.Unknown,
    };
}
