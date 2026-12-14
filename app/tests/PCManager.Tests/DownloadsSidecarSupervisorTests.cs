// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The supervisor is the only thing between FPM and a Rust process it does not control: it must say
/// why the engine is unavailable, restart a crash on the schedule, and stop after five in a row.
/// </summary>
public sealed class DownloadsSidecarSupervisorTests
{
    private const string Token = "9f2c7a1b";

    [Fact]
    public async Task WithoutTheBinaryTheAnswerNamesTheMissingFile()
    {
        using var folder = new SidecarTempFolder();
        folder.DeleteExecutable();
        var launcher = new SidecarFakeLauncher(null);
        var supervisor = CreateSupervisor(folder, launcher, new SidecarFakeConnector());

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.Equal(SidecarStatus.Unavailable, outcome.Status);
        Assert.Contains("Reinstall FPM", outcome.Message, StringComparison.Ordinal);
        Assert.Empty(launcher.Started);
    }

    [Fact]
    public async Task AStartedEngineIsHandshakenAndReported()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder));
        var connector = new SidecarFakeConnector();
        var supervisor = CreateSupervisor(folder, launcher, connector);

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.True(outcome.Running);
        Assert.True(supervisor.IsRunning);
        Assert.Single(launcher.Started);
        Assert.Equal(Environment.ProcessId, outcome.Discovery!.ProcessId);
        Assert.Equal(folder.DataFolder, supervisor.DataFolder);
    }

    [Fact]
    public async Task AnEngineFromAnotherProtocolIsRefusedAndStopped()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder, protocol: 2));
        var supervisor = CreateSupervisor(folder, launcher, new SidecarFakeConnector());

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.Equal(SidecarStatus.ProtocolMismatch, outcome.Status);
        Assert.Contains("update FPM", outcome.Message, StringComparison.Ordinal);
        Assert.True(launcher.Started[0].WaitCalled, "the refused engine is asked to stop");
        Assert.False(supervisor.IsRunning);
    }

    [Fact]
    public async Task ARefusedHandshakeIsASentenceNotAnException()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder));
        var connector = new SidecarFakeConnector(SidecarHandshakeResult.Unauthorized);
        var supervisor = CreateSupervisor(folder, launcher, connector);

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.Equal(SidecarStatus.Failed, outcome.Status);
        Assert.Equal(SidecarHandshakeResult.Unauthorized.Message, outcome.Message);
        Assert.True(launcher.Started[0].WaitCalled);
    }

    [Fact]
    public async Task AnEngineThatPublishesNothingInTimeIsUnavailable()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => { });
        var supervisor = CreateSupervisor(folder, launcher, new SidecarFakeConnector(), startupTimeout: TimeSpan.FromMilliseconds(200));

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.Equal(SidecarStatus.Unavailable, outcome.Status);
        Assert.Contains("did not start", outcome.Message, StringComparison.Ordinal);
    }

    [Fact]
    public async Task ACrashedEngineIsRestartedAfterTheFirstDelay()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder));
        var connector = new SidecarFakeConnector();
        var supervisor = CreateSupervisor(folder, launcher, connector);

        Assert.True((await supervisor.EnsureRunningAsync()).Running);

        launcher.Started[0].HasExited = true;

        DateTime before = DateTime.UtcNow;
        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();
        TimeSpan waited = DateTime.UtcNow - before;

        Assert.True(outcome.Running);
        Assert.Equal(2, launcher.Started.Count);
        Assert.True(waited >= SidecarRestartPolicy.InitialDelay, $"waited {waited}");
        Assert.Equal(2, connector.Connects);
    }

    [Fact]
    public async Task FiveCrashesInARowStopTheRestartLoop()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder));
        var supervisor = CreateSupervisor(folder, launcher, new SidecarFakeConnector(), policy: SpentPolicy());

        Assert.True((await supervisor.EnsureRunningAsync()).Running);

        launcher.Started[0].HasExited = true;

        SidecarOutcome outcome = await supervisor.EnsureRunningAsync();

        Assert.Equal(SidecarStatus.Failed, outcome.Status);
        Assert.Contains(SidecarRestartPolicy.MaximumAttempts.ToString(), outcome.Message, StringComparison.Ordinal);
        Assert.Single(launcher.Started);
    }

    [Fact]
    public async Task StopAsksTheEngineToShutDownAndForgetsTheCrashes()
    {
        using var folder = new SidecarTempFolder();
        var launcher = new SidecarFakeLauncher(_ => WriteDiscovery(folder));
        var connector = new SidecarFakeConnector();
        var supervisor = CreateSupervisor(folder, launcher, connector);

        Assert.True((await supervisor.EnsureRunningAsync()).Running);

        await supervisor.StopAsync();

        Assert.False(supervisor.IsRunning);
        Assert.NotNull(connector.Session);
        Assert.Contains(
            connector.Session!.Lines,
            line => line.Contains("shutdown", StringComparison.Ordinal));
        Assert.True(connector.Session.Disposed);
        Assert.True(launcher.Started[0].WaitCalled);
    }

    private static DownloadsSidecarSupervisor CreateSupervisor(
        SidecarTempFolder folder,
        ISidecarProcessLauncher launcher,
        ISidecarConnector connector,
        SidecarRestartPolicy? policy = null,
        TimeSpan? startupTimeout = null) =>
        new(
            new SidecarRecordingLogger(),
            connector,
            launcher,
            executablePath: folder.ExecutablePath,
            dataFolder: folder.DataFolder,
            policy: policy,
            startupTimeout: startupTimeout ?? TimeSpan.FromSeconds(5));

    private static SidecarRestartPolicy SpentPolicy()
    {
        var policy = new SidecarRestartPolicy();

        for (int attempt = 1; attempt <= SidecarRestartPolicy.MaximumAttempts; attempt++)
        {
            policy.NextDelay();
        }

        return policy;
    }

    /// <summary>
    /// Writes the discovery file the sidecar would write. The pid is the test process's own, so the
    /// supervisor's liveness check accepts it exactly as it would accept a real engine.
    /// </summary>
    private static void WriteDiscovery(SidecarTempFolder folder, int protocol = 1)
    {
        Directory.CreateDirectory(folder.DataFolder);
        File.WriteAllText(
            folder.DiscoveryPath,
            $$"""{"pipe":"\\\\.\\pipe\\fpm-test","token":"{{Token}}","pid":{{Environment.ProcessId}},"protocol":{{protocol}}}""");
    }

    private sealed class SidecarTempFolder : IDisposable
    {
        private readonly string _root = Path.Combine(
            Path.GetTempPath(), "fpm-sidecar-test-" + Guid.NewGuid().ToString("N"));

        public SidecarTempFolder()
        {
            Directory.CreateDirectory(_root);
            CreateExecutable();
        }

        public string ExecutablePath => Path.Combine(_root, DownloadsSidecarSupervisor.ExecutableName);

        public string DataFolder => Path.Combine(_root, "downloads");

        public string DiscoveryPath => Path.Combine(DataFolder, "ipc.json");

        public void CreateExecutable() => File.WriteAllText(ExecutablePath, "fake");

        public void DeleteExecutable() => File.Delete(ExecutablePath);

        public void Dispose()
        {
            try
            {
                if (Directory.Exists(_root))
                {
                    Directory.Delete(_root, recursive: true);
                }
            }
            catch (IOException)
            {
                // Test cleanup is best effort.
            }
        }
    }

    private sealed class SidecarFakeLauncher(Action<SidecarFakeProcess>? onStart) : ISidecarProcessLauncher
    {
        public List<SidecarFakeProcess> Started { get; } = new();

        public ISidecarProcess Start(string executablePath, string workingDirectory)
        {
            var process = new SidecarFakeProcess();
            Started.Add(process);
            onStart?.Invoke(process);
            return process;
        }
    }

    private sealed class SidecarFakeProcess : ISidecarProcess
    {
        public int Id => Environment.ProcessId;

        public bool HasExited { get; set; }

        public int ExitCode => HasExited ? 0 : -1;

        public bool WaitCalled { get; private set; }

        public bool WaitForExit(TimeSpan timeout)
        {
            WaitCalled = true;
            HasExited = true;
            return true;
        }

        public void Kill() => HasExited = true;

        public void Dispose()
        {
        }
    }

    private sealed class SidecarFakeConnector(SidecarHandshakeResult? result = null) : ISidecarConnector
    {
        private readonly SidecarHandshakeResult _result = result ?? SidecarHandshakeResult.Ready;

        public int Connects { get; private set; }

        public SidecarFakeSession? Session { get; private set; }

        public Task<SidecarConnectResult> ConnectAsync(
            DownloadsDiscovery discovery,
            CancellationToken cancellationToken = default)
        {
            Connects++;
            Session = _result.Succeeded ? new SidecarFakeSession() : null;
            return Task.FromResult(new SidecarConnectResult(_result, Session));
        }
    }

    private sealed class SidecarFakeSession : ISidecarSession
    {
        public List<string> Lines { get; } = new();

        public bool Disposed { get; private set; }

        public Task SendLineAsync(string line, CancellationToken cancellationToken = default)
        {
            Lines.Add(line);
            return Task.CompletedTask;
        }

        public Task<string?> ReadLineAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<string?>(null);

        public void Dispose() => Disposed = true;
    }
}
