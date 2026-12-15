// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.Json.Serialization;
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

/// <summary>The `add` answer: the id every later command uses.</summary>
public sealed record DownloadAddResult(string? Id, string? Error)
{
    /// <summary>True when the sidecar queued the download.</summary>
    public bool Succeeded => Error is null && Id is not null;

    /// <summary>A command that never reached the engine.</summary>
    public static DownloadAddResult Failed(string error) => new(null, error);
}

/// <summary>The `state` answer to pause, resume and cancel.</summary>
public sealed record DownloadStateResult(DownloadState? State, string? Error)
{
    /// <summary>True when the sidecar reported the download's new state.</summary>
    public bool Succeeded => Error is null && State is not null;

    /// <summary>A command that never reached the engine.</summary>
    public static DownloadStateResult Failed(string error) => new(null, error);
}

/// <summary>
/// Speaks the contract's commands over a handshaken session (`docs/dev/DOWNLOADS_IPC.md`): `list`,
/// `add`, `pause`, `resume` and `cancel`. The detail sheet's fields (`limits`) arrive with the card
/// that shows them, so nothing is written that nothing calls.
/// </summary>
public sealed class DownloadsClient
{
    /// <summary>The contract's command acknowledgement window.</summary>
    public static readonly TimeSpan CommandTimeout = TimeSpan.FromSeconds(10);

    private static readonly JsonSerializerOptions WriteOptions = new()
    {
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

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
        Answer answer = await AskAsync("{\"type\":\"list\"}", "items", cancellationToken)
            .ConfigureAwait(false);

        return answer.Error is not null
            ? DownloadsListResult.Failed(answer.Error)
            : new DownloadsListResult(ReadItems(answer.Line!), null);
    }

    /// <summary>
    /// Queues a download. The client checks the scheme allow-list and an absolute folder before the
    /// engine is asked; the sidecar re-checks both, which is the contract's rule 3.
    /// </summary>
    /// <param name="url">`http`, `https` or `magnet:`.</param>
    /// <param name="dir">An absolute folder that already exists.</param>
    /// <param name="kind">What is being downloaded.</param>
    /// <param name="name">The file name, when the user chose one.</param>
    /// <param name="checksum">`sha256:<hex>` or a bare 64-digit hex value.</param>
    /// <param name="connections">Connections for this download; the engine's limit when absent.</param>
    /// <param name="cancellationToken">Ends the wait.</param>
    public async Task<DownloadAddResult> AddAsync(
        string url,
        string dir,
        DownloadKind kind = DownloadKind.Http,
        string? name = null,
        string? checksum = null,
        int? connections = null,
        CancellationToken cancellationToken = default)
    {
        if (DownloadsRequest.Check(url, dir) is { } refusal)
        {
            return DownloadAddResult.Failed(refusal);
        }

        string command = JsonSerializer.Serialize(
            new
            {
                type = "add",
                url = url.Trim(),
                dir = dir.Trim(),
                kind = KindText(kind),
                name = string.IsNullOrWhiteSpace(name) ? null : name.Trim(),
                checksum = string.IsNullOrWhiteSpace(checksum) ? null : checksum.Trim(),
                connections,
            },
            WriteOptions);

        Answer answer = await AskAsync(command, "added", cancellationToken).ConfigureAwait(false);

        if (answer.Error is not null)
        {
            return DownloadAddResult.Failed(answer.Error);
        }

        string? id = OptionalString(answer.Line!, "id");

        return id is null
            ? DownloadAddResult.Failed("The download engine queued nothing it could name.")
            : new DownloadAddResult(id, null);
    }

    /// <summary>Stops a download, keeping its resume data.</summary>
    public Task<DownloadStateResult> PauseAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync("pause", id, cancellationToken);

    /// <summary>Restarts a paused download.</summary>
    public Task<DownloadStateResult> ResumeAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync("resume", id, cancellationToken);

    /// <summary>Removes a download and its partial data.</summary>
    public Task<DownloadStateResult> CancelAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync("cancel", id, cancellationToken);

    private async Task<DownloadStateResult> ChangeStateAsync(
        string command,
        string id,
        CancellationToken cancellationToken)
    {
        if (string.IsNullOrWhiteSpace(id))
        {
            return DownloadStateResult.Failed("That download has no id.");
        }

        string line = JsonSerializer.Serialize(new { type = command, id = id.Trim() }, WriteOptions);
        Answer answer = await AskAsync(line, "state", cancellationToken).ConfigureAwait(false);

        return answer.Error is not null
            ? DownloadStateResult.Failed(answer.Error)
            : new DownloadStateResult(ReadState(OptionalString(answer.Line!, "state")), null);
    }

    /// <summary>Writes a command and reads until the line it answers with, or the sentence why not.</summary>
    private async Task<Answer> AskAsync(
        string command,
        string expectedType,
        CancellationToken cancellationToken)
    {
        try
        {
            await _session.SendLineAsync(command, cancellationToken).ConfigureAwait(false);
        }
        catch (Exception ex) when (ex is IOException or ObjectDisposedException or InvalidOperationException)
        {
            return Answer.Failed("The download engine closed the connection.");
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
                return Answer.Failed(
                    $"The download engine did not answer within {_timeout.TotalSeconds:0} seconds.");
            }
            catch (Exception ex) when (ex is IOException or ObjectDisposedException)
            {
                return Answer.Failed("The download engine closed the connection.");
            }

            if (line is null)
            {
                return Answer.Failed("The download engine closed the connection.");
            }

            string? type = OptionalString(line, "type");

            if (string.Equals(type, expectedType, StringComparison.Ordinal))
            {
                return new Answer(line, null);
            }

            if (string.Equals(type, "error", StringComparison.Ordinal))
            {
                return Answer.Failed(ReadError(line));
            }

            // An event about some other download; the answer is still ahead.
            if (type is "progress" or "state" or "completed" or "failed" or "added" or "items"
                or "limits" or "bye")
            {
                continue;
            }

            return Answer.Failed("The download engine answered outside the protocol.");
        }
    }

    private sealed record Answer(string? Line, string? Error)
    {
        public static Answer Failed(string error) => new(null, error);
    }

    private static string ReadError(string line) =>
        OptionalString(line, "message") is { Length: > 0 } text
            ? text
            : "The download engine refused the request.";

    /// <summary>
    /// Reads the `items` array. An item the contract requires but that is missing a field is
    /// dropped rather than given an invented value.
    /// </summary>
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
                if (element.ValueKind != JsonValueKind.Object
                    || OptionalString(element, "id") is not { Length: > 0 } id
                    || OptionalString(element, "url") is not { Length: > 0 } url
                    || OptionalString(element, "dir") is not { Length: > 0 } dir)
                {
                    continue;
                }

                string? name = OptionalString(element, "name");

                list.Add(new DownloadItem(
                    id,
                    url,
                    dir,
                    string.IsNullOrWhiteSpace(name) ? null : name,
                    ReadKind(OptionalString(element, "kind")),
                    ReadState(OptionalString(element, "state")),
                    TryGetNumber(element, "received") ?? 0,
                    TryGetNumber(element, "total")));
            }

            return list;
        }
        catch (JsonException)
        {
            return [];
        }
    }

    private static string? OptionalString(string line, string name)
    {
        try
        {
            using JsonDocument document = JsonDocument.Parse(line);
            return OptionalString(document.RootElement, name);
        }
        catch (JsonException)
        {
            return null;
        }
    }

    private static string? OptionalString(JsonElement element, string name) =>
        element.TryGetProperty(name, out JsonElement property)
        && property.ValueKind == JsonValueKind.String
        && property.GetString() is { Length: > 0 } value
            ? value
            : null;

    private static long? TryGetNumber(JsonElement element, string name) =>
        element.TryGetProperty(name, out JsonElement property)
        && property.ValueKind == JsonValueKind.Number
        && property.TryGetInt64(out long number)
            ? number
            : null;

    private static string KindText(DownloadKind kind) => kind switch
    {
        DownloadKind.Torrent => "torrent",
        DownloadKind.Video => "video",
        DownloadKind.Gallery => "gallery",
        _ => "http",
    };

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
