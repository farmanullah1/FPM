// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;

namespace PCManager.Services.Downloads;

/// <summary>
/// What a page needs from the downloads engine: a running session and the five commands, with the
/// supervisor's start, handshake and restart behind it. An interface so the page's view model can be
/// tested without a process, a pipe or a Rust binary.
/// </summary>
public interface IDownloadsQueue
{
    /// <summary>Starts the engine when it is not running and says why when it cannot.</summary>
    Task<SidecarOutcome> EnsureRunningAsync(CancellationToken cancellationToken = default);

    /// <summary>The queue, or the sentence explaining why it could not be read.</summary>
    Task<DownloadsListResult> ListAsync(CancellationToken cancellationToken = default);

    /// <summary>Queues a download; the client's own checks run before anything is sent.</summary>
    Task<DownloadAddResult> AddAsync(
        string url,
        string dir,
        DownloadKind kind = DownloadKind.Http,
        string? name = null,
        string? checksum = null,
        int? connections = null,
        CancellationToken cancellationToken = default);

    /// <summary>Stops a download, keeping its resume data.</summary>
    Task<DownloadStateResult> PauseAsync(string id, CancellationToken cancellationToken = default);

    /// <summary>Restarts a paused download.</summary>
    Task<DownloadStateResult> ResumeAsync(string id, CancellationToken cancellationToken = default);

    /// <summary>Removes a download and its partial data.</summary>
    Task<DownloadStateResult> CancelAsync(string id, CancellationToken cancellationToken = default);
}

/// <summary>
/// The supervisor and the protocol client behind one small surface. Every command first makes sure
/// the engine is up, so a page never has to know whether the sidecar had to be started, restarted or
/// was already running.
/// </summary>
public sealed class DownloadsQueueService : IDownloadsQueue
{
    private readonly DownloadsSidecarSupervisor _supervisor;

    public DownloadsQueueService(DownloadsSidecarSupervisor supervisor) => _supervisor = supervisor;

    /// <inheritdoc />
    public Task<SidecarOutcome> EnsureRunningAsync(CancellationToken cancellationToken = default) =>
        _supervisor.EnsureRunningAsync(cancellationToken);

    /// <inheritdoc />
    public async Task<DownloadsListResult> ListAsync(CancellationToken cancellationToken = default)
    {
        SidecarOutcome outcome = await _supervisor.EnsureRunningAsync(cancellationToken)
            .ConfigureAwait(false);

        return outcome.Running && _supervisor.Session is { } session
            ? await new DownloadsClient(session).ListAsync(cancellationToken).ConfigureAwait(false)
            : DownloadsListResult.Failed(outcome.Message);
    }

    /// <inheritdoc />
    public async Task<DownloadAddResult> AddAsync(
        string url,
        string dir,
        DownloadKind kind = DownloadKind.Http,
        string? name = null,
        string? checksum = null,
        int? connections = null,
        CancellationToken cancellationToken = default)
    {
        // The client can refuse a bad address without an engine, so it is asked first.
        SidecarOutcome outcome = await _supervisor.EnsureRunningAsync(cancellationToken)
            .ConfigureAwait(false);

        return outcome.Running && _supervisor.Session is { } session
            ? await new DownloadsClient(session)
                .AddAsync(url, dir, kind, name, checksum, connections, cancellationToken)
                .ConfigureAwait(false)
            : DownloadAddResult.Failed(outcome.Message);
    }

    /// <inheritdoc />
    public Task<DownloadStateResult> PauseAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync(id, (client, token) => client.PauseAsync(id, token), cancellationToken);

    /// <inheritdoc />
    public Task<DownloadStateResult> ResumeAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync(id, (client, token) => client.ResumeAsync(id, token), cancellationToken);

    /// <inheritdoc />
    public Task<DownloadStateResult> CancelAsync(string id, CancellationToken cancellationToken = default) =>
        ChangeStateAsync(id, (client, token) => client.CancelAsync(id, token), cancellationToken);

    private async Task<DownloadStateResult> ChangeStateAsync(
        string id,
        Func<DownloadsClient, CancellationToken, Task<DownloadStateResult>> command,
        CancellationToken cancellationToken)
    {
        SidecarOutcome outcome = await _supervisor.EnsureRunningAsync(cancellationToken)
            .ConfigureAwait(false);

        return outcome.Running && _supervisor.Session is { } session
            ? await command(new DownloadsClient(session), cancellationToken).ConfigureAwait(false)
            : DownloadStateResult.Failed(outcome.Message);
    }
}
