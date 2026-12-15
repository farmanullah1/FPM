// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO.Pipes;
using System.Text;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Downloads;

/// <summary>
/// A live conversation with the sidecar that passed its handshake. The supervisor keeps it for the
/// lifetime of the session; card V9-82 sends the real commands through
/// <see cref="SendLineAsync"/>.
/// </summary>
public interface ISidecarSession : IDisposable
{
    /// <summary>Writes one JSON object and its newline, the contract's only frame.</summary>
    Task SendLineAsync(string line, CancellationToken cancellationToken = default);

    /// <summary>The next line from the engine, or <c>null</c> when it closed the pipe.</summary>
    Task<string?> ReadLineAsync(CancellationToken cancellationToken = default);
}

/// <summary>The pipe-backed session <see cref="NamedPipeSidecarConnector"/> hands back.</summary>
public sealed class SidecarConnection : ISidecarSession
{
    private readonly NamedPipeClientStream _client;
    private readonly StreamReader _reader;
    private readonly StreamWriter _writer;
    private bool _disposed;

    internal SidecarConnection(NamedPipeClientStream client)
    {
        _client = client;
        _reader = new StreamReader(
            client,
            new UTF8Encoding(encoderShouldEmitUTF8Identifier: false),
            detectEncodingFromByteOrderMarks: false,
            bufferSize: 4096,
            leaveOpen: true);
        _writer = new StreamWriter(
            client,
            new UTF8Encoding(encoderShouldEmitUTF8Identifier: false),
            bufferSize: 4096,
            leaveOpen: true)
        {
            AutoFlush = true,
            NewLine = "\n",
        };
    }

    internal TextReader Reader => _reader;

    internal TextWriter Writer => _writer;

    /// <summary>Writes one JSON object and its newline, the contract's only frame.</summary>
    public async Task SendLineAsync(string line, CancellationToken cancellationToken = default)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        await _writer.WriteLineAsync(line.AsMemory(), cancellationToken).ConfigureAwait(false);
    }

    /// <summary>The next line from the engine, or <c>null</c> when it closed the pipe.</summary>
    public Task<string?> ReadLineAsync(CancellationToken cancellationToken = default)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        return _reader.ReadLineAsync(cancellationToken).AsTask();
    }

    /// <inheritdoc />
    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        _writer.Dispose();
        _reader.Dispose();
        _client.Dispose();
    }
}

/// <summary>The handshake's result plus, when it succeeded, the session it left open.</summary>
public sealed record SidecarConnectResult(SidecarHandshakeResult Handshake, ISidecarSession? Session);

/// <summary>
/// Opens the engine's pipe. An interface so the supervisor's start and restart rules can be tested
/// without a sidecar process (<c>DownloadsSidecarSupervisorTests</c>), with
/// <see cref="NamedPipeSidecarConnector"/> as the one real implementation.
/// </summary>
public interface ISidecarConnector
{
    /// <summary>Connects and runs the handshake; never throws for an engine that is not there.</summary>
    Task<SidecarConnectResult> ConnectAsync(
        DownloadsDiscovery discovery,
        CancellationToken cancellationToken = default);
}

/// <summary>
/// Connects to the pipe <c>ipc.json</c> names and runs the handshake inside the contract's 5 s.
/// </summary>
public sealed class NamedPipeSidecarConnector : ISidecarConnector
{
    /// <summary>The contract's <c>INIT_TIMEOUT</c>.</summary>
    public static readonly TimeSpan HandshakeTimeout = TimeSpan.FromSeconds(5);

    private readonly IAppLogger _logger;

    public NamedPipeSidecarConnector(IAppLogger logger) => _logger = logger;

    /// <summary>
    /// Reduces <c>ipc.json</c>'s full path form (<c>\\.\pipe\name</c>) to the name
    /// <see cref="NamedPipeClientStream"/> takes. A name without the prefix is accepted as written,
    /// so a hand-written file is not the reason a session fails.
    /// </summary>
    public static bool TryGetPipeName(string pipe, out string name)
    {
        name = string.Empty;

        if (string.IsNullOrWhiteSpace(pipe))
        {
            return false;
        }

        string candidate = pipe.Trim();

        const string prefix = @"\\.\pipe\";
        if (candidate.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
        {
            candidate = candidate[prefix.Length..];
        }

        // A server path or another namespace would make NamedPipeClientStream fail with a message
        // that names nothing useful, so it is refused here with the name that was wrong.
        if (candidate.Length == 0
            || candidate.Contains('\\', StringComparison.Ordinal)
            || candidate.Contains('/', StringComparison.Ordinal))
        {
            return false;
        }

        name = candidate;
        return true;
    }

    /// <inheritdoc />
    public async Task<SidecarConnectResult> ConnectAsync(
        DownloadsDiscovery discovery,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(discovery);

        if (!TryGetPipeName(discovery.Pipe, out string pipeName))
        {
            _logger.Info("The download engine's discovery file names no usable pipe.");
            return new SidecarConnectResult(SidecarHandshakeResult.NotRunning, null);
        }

        var client = new NamedPipeClientStream(".", pipeName, PipeDirection.InOut, PipeOptions.Asynchronous);
        SidecarConnection? connection = null;
        bool handedOff = false;

        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        timeout.CancelAfter(HandshakeTimeout);

        try
        {
            await client.ConnectAsync(timeout.Token).ConfigureAwait(false);

            connection = new SidecarConnection(client);

            SidecarHandshakeResult handshake = await SidecarHandshake.RunAsync(
                discovery.Token,
                DownloadsDiscovery.SupportedProtocol,
                connection.Reader,
                connection.Writer,
                timeout.Token).ConfigureAwait(false);

            if (!handshake.Succeeded)
            {
                return new SidecarConnectResult(handshake, null);
            }

            handedOff = true;
            return new SidecarConnectResult(handshake, connection);
        }
        catch (OperationCanceledException) when (!cancellationToken.IsCancellationRequested)
        {
            return new SidecarConnectResult(SidecarHandshakeResult.NotRunning, null);
        }
        catch (TimeoutException)
        {
            return new SidecarConnectResult(SidecarHandshakeResult.NotRunning, null);
        }
        catch (IOException ex)
        {
            // A pipe name that exists in the file but has no server behind it is the normal case
            // after a crash: the file outlived the process.
            _logger.Info($"The download engine's pipe could not be opened: {ex.Message}");
            return new SidecarConnectResult(SidecarHandshakeResult.NotRunning, null);
        }
        catch (UnauthorizedAccessException ex)
        {
            _logger.Info($"The download engine's pipe refused this process: {ex.Message}");
            return new SidecarConnectResult(SidecarHandshakeResult.Unauthorized, null);
        }
        finally
        {
            // The connection owns the pipe only once it is handed back to the caller; every other
            // path closes it here, including an exception in the middle of the handshake.
            if (!handedOff)
            {
                connection?.Dispose();
                client.Dispose();
            }
        }
    }
}
