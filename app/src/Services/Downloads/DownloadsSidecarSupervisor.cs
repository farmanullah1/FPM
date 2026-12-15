// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Downloads;

/// <summary>
/// Keeps the Downloads sidecar alive under FPM's rules: start it on demand, wait for its
/// <c>ipc.json</c>, insist on the handshake, and restart it on the backoff schedule of
/// <see cref="SidecarRestartPolicy"/> — never in a silent respawn loop (card V9-81).
/// </summary>
public sealed class DownloadsSidecarSupervisor : IDisposable
{
    /// <summary>The binary `cargo build` produces for `rust/crates/sidecar`.</summary>
    public const string ExecutableName = "fpm-downloads.exe";

    /// <summary>How long a fresh sidecar has to publish <c>ipc.json</c>.</summary>
    public static readonly TimeSpan DefaultStartupTimeout = TimeSpan.FromSeconds(10);

    /// <summary>How long a `shutdown` may take before the process is ended.</summary>
    public static readonly TimeSpan ShutdownGrace = TimeSpan.FromSeconds(3);

    private readonly IAppLogger _logger;
    private readonly ISidecarConnector _connector;
    private readonly ISidecarProcessLauncher _launcher;
    private readonly SidecarRestartPolicy _policy;
    private readonly TimeSpan _startupTimeout;
    private readonly object _gate = new();

    private ISidecarProcess? _process;
    private ISidecarSession? _connection;
    private DownloadsDiscovery? _discovery;
    private DateTime _startedUtc;
    private bool _exitCounted = true;
    private bool _crashed;
    private bool _disposed;

    /// <param name="logger">Where starts, stops and refusals are written.</param>
    /// <param name="connector">The pipe conversation; <see cref="NamedPipeSidecarConnector"/> in the app.</param>
    /// <param name="launcher">Starts the binary; <see cref="WindowsSidecarLauncher"/> in the app.</param>
    /// <param name="executablePath">Defaults to <c>fpm-downloads.exe</c> beside FPM.</param>
    /// <param name="dataFolder">Defaults to <c>%LOCALAPPDATA%\FPM\downloads</c>, the contract's folder.</param>
    /// <param name="policy">Defaults to a fresh schedule; a test passes one it has already advanced.</param>
    /// <param name="startupTimeout">Defaults to <see cref="DefaultStartupTimeout"/>; shortened in tests.</param>
    public DownloadsSidecarSupervisor(
        IAppLogger logger,
        ISidecarConnector connector,
        ISidecarProcessLauncher launcher,
        string? executablePath = null,
        string? dataFolder = null,
        SidecarRestartPolicy? policy = null,
        TimeSpan? startupTimeout = null)
    {
        _logger = logger;
        _connector = connector;
        _launcher = launcher;
        _policy = policy ?? new SidecarRestartPolicy();
        _startupTimeout = startupTimeout ?? DefaultStartupTimeout;

        ExecutablePath = executablePath ?? Path.Combine(AppContext.BaseDirectory, ExecutableName);
        DataFolder = dataFolder ?? Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "FPM",
            "downloads");
        DiscoveryPath = Path.Combine(DataFolder, "ipc.json");
    }

    /// <summary>Where the sidecar binary is looked for.</summary>
    public string ExecutablePath { get; }

    /// <summary>The folder <c>ipc.json</c> and <c>state.json</c> live in.</summary>
    public string DataFolder { get; }

    /// <summary>The discovery file that says the engine is up.</summary>
    public string DiscoveryPath { get; }

    /// <summary>False when the sidecar binary is not beside FPM, e.g. a portable copy without Rust.</summary>
    public bool IsAvailable => File.Exists(ExecutablePath);

    /// <summary>
    /// The live session, or <c>null</c> while the engine is stopped. Commands are written through
    /// it; it is replaced on every start and closed on every stop.
    /// </summary>
    public ISidecarSession? Session
    {
        get
        {
            lock (_gate)
            {
                return _connection;
            }
        }
    }

    /// <summary>True while a handshaken connection is held and the process has not exited.</summary>
    public bool IsRunning
    {
        get
        {
            lock (_gate)
            {
                return _connection is not null && _process is { HasExited: false };
            }
        }
    }

    /// <summary>
    /// Returns a running engine, starting one when needed. A previous run that died goes through
    /// the backoff schedule; a fifth consecutive death ends in a sentence rather than a sixth try.
    /// </summary>
    public async Task<SidecarOutcome> EnsureRunningAsync(CancellationToken cancellationToken = default)
    {
        if (TryUseRunning(out SidecarOutcome? running))
        {
            return running!;
        }

        if (!IsAvailable)
        {
            _logger.Info($"The download engine is missing: {ExecutablePath}");
            return new SidecarOutcome(
                SidecarStatus.Unavailable,
                "The download engine is not in the application folder. Reinstall FPM to restore it.");
        }

        ObserveExit();

        if (_crashed)
        {
            return await RestartAsync(cancellationToken).ConfigureAwait(false);
        }

        return await StartAsync(cancellationToken).ConfigureAwait(false);
    }

    /// <summary>
    /// Starts the engine again after it stopped on its own, waiting the policy's delay first.
    /// </summary>
    public async Task<SidecarOutcome> RestartAsync(CancellationToken cancellationToken = default)
    {
        TimeSpan? delay = _policy.NextDelay();

        if (delay is not { } wait)
        {
            _logger.Info(
                $"The download engine stopped {_policy.Attempts} times in a row; leaving it stopped.");

            return new SidecarOutcome(
                SidecarStatus.Failed,
                $"The download engine stopped {_policy.Attempts} times in a row. Restart FPM to try again.");
        }

        _logger.Info(
            $"The download engine stopped; restarting in {wait.TotalSeconds:0.#} s " +
            $"(attempt {_policy.Attempts} of {SidecarRestartPolicy.MaximumAttempts}).");

        await Task.Delay(wait, cancellationToken).ConfigureAwait(false);

        return await StartAsync(cancellationToken).ConfigureAwait(false);
    }

    /// <summary>
    /// Asks the engine to stop with the contract's <c>shutdown</c>, waits
    /// <see cref="ShutdownGrace"/>, and ends the process only if it stayed. Resets the crash count,
    /// because a stop the user asked for is not a crash.
    /// </summary>
    public async Task StopAsync(CancellationToken cancellationToken = default)
    {
        ISidecarSession? connection;
        ISidecarProcess? process;

        lock (_gate)
        {
            connection = _connection;
            process = _process;
            _connection = null;
            _discovery = null;
        }

        if (connection is not null)
        {
            try
            {
                await connection.SendLineAsync("{\"type\":\"shutdown\"}", cancellationToken)
                    .ConfigureAwait(false);
            }
            catch (Exception ex) when (ex is IOException or ObjectDisposedException)
            {
                // The engine was already gone; ending the process below is then a no-op.
            }
            finally
            {
                connection.Dispose();
            }
        }

        if (process is not null)
        {
            if (!await Task.Run(() => process.WaitForExit(ShutdownGrace), cancellationToken)
                    .ConfigureAwait(false))
            {
                SidecarStartup.DeleteDiscoveryFile(DiscoveryPath);
                process.Kill();
            }

            process.Dispose();
        }

        lock (_gate)
        {
            _process = null;
            _exitCounted = true;
            _crashed = false;
        }

        _policy.Reset();
        _logger.Info("The download engine stopped.");
    }

    /// <inheritdoc />
    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;

        lock (_gate)
        {
            _connection?.Dispose();
            _connection = null;
            _discovery = null;

            if (_process is not null)
            {
                try
                {
                    _process.Kill();
                }
                catch (InvalidOperationException)
                {
                    // It had already exited.
                }

                _process.Dispose();
                _process = null;
            }
        }
    }

    private bool TryUseRunning(out SidecarOutcome? outcome)
    {
        lock (_gate)
        {
            if (_connection is not null && _discovery is not null && _process is { HasExited: false })
            {
                outcome = new SidecarOutcome(
                    SidecarStatus.Running, "The download engine is running.", _discovery);
                return true;
            }
        }

        outcome = null;
        return false;
    }

    /// <summary>
    /// Records one exit of the process we started: a run that stayed up a minute is forgiven, and
    /// a crash is remembered so the next start waits the policy's delay.
    /// </summary>
    private void ObserveExit()
    {
        lock (_gate)
        {
            if (_process is null || _exitCounted || !_process.HasExited)
            {
                return;
            }

            _exitCounted = true;
            _crashed = true;
            TimeSpan uptime = DateTime.UtcNow - _startedUtc;

            if (SidecarRestartPolicy.IsHealthy(uptime))
            {
                _policy.Reset();
            }

            _logger.Info(
                $"The download engine exited after {uptime.TotalSeconds:0} s (code {_process.ExitCode}).");

            _connection?.Dispose();
            _connection = null;
            _discovery = null;
            _process.Dispose();
            _process = null;
        }
    }

    private async Task<SidecarOutcome> StartAsync(CancellationToken cancellationToken)
    {
        CloseConnection();

        ISidecarProcess process;

        try
        {
            process = _launcher.Start(
                ExecutablePath,
                Path.GetDirectoryName(ExecutablePath) ?? AppContext.BaseDirectory);
        }
        catch (Exception ex) when (ex is IOException or InvalidOperationException or Win32Exception)
        {
            _logger.Error("Windows could not start the download engine.", ex);
            return new SidecarOutcome(
                SidecarStatus.Failed,
                $"Windows could not start the download engine: {ex.Message}");
        }

        lock (_gate)
        {
            _process = process;
            _startedUtc = DateTime.UtcNow;
            _exitCounted = false;
            _crashed = false;
        }

        DownloadsDiscovery? discovery = await SidecarStartup.WaitForDiscoveryAsync(
            DiscoveryPath, process, _startupTimeout, cancellationToken).ConfigureAwait(false);

        if (discovery is null)
        {
            EndProcess(process);
            _logger.Info("The download engine did not publish its discovery file in time.");
            return new SidecarOutcome(
                SidecarStatus.Unavailable,
                "The download engine did not start. Restart FPM to try again.");
        }

        if (!discovery.SpeaksSupportedProtocol)
        {
            EndProcess(process);
            SidecarHandshakeResult mismatch =
                SidecarHandshakeResult.Mismatch(DownloadsDiscovery.SupportedProtocol, discovery.Protocol);
            _logger.Info($"The download engine speaks protocol {discovery.Protocol}.");
            return new SidecarOutcome(SidecarStatus.ProtocolMismatch, mismatch.Message, discovery);
        }

        SidecarConnectResult connect = await _connector.ConnectAsync(discovery, cancellationToken)
            .ConfigureAwait(false);

        if (!connect.Handshake.Succeeded || connect.Session is null)
        {
            // Nothing can be driven through a connection that never became a session.
            EndProcess(process);
            _logger.Info($"The download engine's handshake failed: {connect.Handshake.State}.");
            return SidecarOutcome.FromHandshake(connect.Handshake, discovery);
        }

        lock (_gate)
        {
            _discovery = discovery;
            _connection = connect.Session;
        }

        _logger.Info(
            $"The download engine is ready: pid {discovery.ProcessId}, protocol {discovery.Protocol}.");

        return new SidecarOutcome(SidecarStatus.Running, "The download engine is running.", discovery);
    }

    private void CloseConnection()
    {
        lock (_gate)
        {
            _connection?.Dispose();
            _connection = null;
            _discovery = null;
        }
    }

    private void EndProcess(ISidecarProcess process)
    {
        lock (_gate)
        {
            _exitCounted = true;

            if (ReferenceEquals(_process, process))
            {
                _process = null;
            }
        }

        try
        {
            if (!process.WaitForExit(ShutdownGrace))
            {
                process.Kill();
            }
        }
        catch (InvalidOperationException)
        {
            // It had already exited.
        }
        finally
        {
            process.Dispose();
        }
    }
}
