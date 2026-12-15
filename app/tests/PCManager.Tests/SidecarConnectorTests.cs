// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO.Pipes;
using System.Text;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The connector turns `ipc.json` into a session. These tests run a real Windows pipe on a random
/// name, so the client's JSON is checked against a server that speaks the contract, not a stub.
/// </summary>
public sealed class SidecarConnectorTests
{
    private const string Hello =
        """{"type":"hello","protocol":1,"version":"0.1.0"}""";

    private const string Ready =
        """{"type":"ready","protocol":1}""";

    [Theory]
    [InlineData(@"\\.\pipe\fpm-downloads-abc", "fpm-downloads-abc")]
    [InlineData(@"\\.\PIPE\fpm-downloads-abc", "fpm-downloads-abc")]
    [InlineData("fpm-downloads-abc", "fpm-downloads-abc")]
    [InlineData(@"\\.\pipe\fpm-downloads-abc-123_456", "fpm-downloads-abc-123_456")]
    public void TheFullPathFormBecomesAPipeName(string pipe, string expected)
    {
        Assert.True(NamedPipeSidecarConnector.TryGetPipeName(pipe, out string name));
        Assert.Equal(expected, name);
    }

    [Theory]
    [InlineData("")]
    [InlineData("   ")]
    [InlineData(@"\\.\pipe\")]
    [InlineData(@"\\server\share\pipe\name")]
    [InlineData("folder/name")]
    public void AnythingThatIsNotAPipeNameIsRefused(string pipe)
    {
        Assert.False(NamedPipeSidecarConnector.TryGetPipeName(pipe, out string name));
        Assert.Empty(name);
    }

    [Fact]
    public async Task AContractServerProducesASession()
    {
        string name = $"fpm-test-{Guid.NewGuid():N}";
        string? initSeen = null;

        using var server = new NamedPipeServerStream(
            name, PipeDirection.InOut, 1, PipeTransmissionMode.Byte, PipeOptions.Asynchronous);

        Task serverTask = Task.Run(async () =>
        {
            using var accept = new CancellationTokenSource(TimeSpan.FromSeconds(10));
            await server.WaitForConnectionAsync(accept.Token);
            using var writer = new StreamWriter(server, new UTF8Encoding(false), 4096, leaveOpen: true)
            {
                AutoFlush = true,
                NewLine = "\n",
            };
            using var reader = new StreamReader(server, Encoding.UTF8, false, 4096, leaveOpen: true);

            await writer.WriteLineAsync(Hello);
            initSeen = await reader.ReadLineAsync(accept.Token);
            await writer.WriteLineAsync(Ready);
        });

        var connector = new NamedPipeSidecarConnector(new SidecarRecordingLogger());
        var discovery = new DownloadsDiscovery($@"\\.\pipe\{name}", "9f2c", 4321, 1);

        SidecarConnectResult result = await connector.ConnectAsync(discovery);

        Assert.True(result.Handshake.Succeeded);
        Assert.NotNull(result.Session);

        await serverTask;
        result.Session!.Dispose();

        Assert.NotNull(initSeen);
        Assert.Contains("\"type\":\"init\"", initSeen!, StringComparison.Ordinal);
        Assert.Contains("\"token\":\"9f2c\"", initSeen!, StringComparison.Ordinal);
    }

    [Fact]
    public async Task AWrongTokenEndsTheSessionAndKeepsThePipeClosed()
    {
        string name = $"fpm-test-{Guid.NewGuid():N}";

        using var server = new NamedPipeServerStream(
            name, PipeDirection.InOut, 1, PipeTransmissionMode.Byte, PipeOptions.Asynchronous);

        Task serverTask = Task.Run(async () =>
        {
            using var accept = new CancellationTokenSource(TimeSpan.FromSeconds(10));
            await server.WaitForConnectionAsync(accept.Token);
            using var writer = new StreamWriter(server, new UTF8Encoding(false), 4096, leaveOpen: true)
            {
                AutoFlush = true,
                NewLine = "\n",
            };
            using var reader = new StreamReader(server, Encoding.UTF8, false, 4096, leaveOpen: true);

            await writer.WriteLineAsync(Hello);
            _ = await reader.ReadLineAsync(accept.Token);
            await writer.WriteLineAsync("""{"type":"error","code":"unauthorized","message":"no"}""");
        });

        var connector = new NamedPipeSidecarConnector(new SidecarRecordingLogger());
        var discovery = new DownloadsDiscovery($@"\\.\pipe\{name}", "wrong", 4321, 1);

        SidecarConnectResult result = await connector.ConnectAsync(discovery);

        Assert.Equal(SidecarHandshakeState.Unauthorized, result.Handshake.State);
        Assert.Null(result.Session);

        await serverTask;
    }

    [Fact]
    public async Task APipeNameWithNoServerIsNotRunning()
    {
        var connector = new NamedPipeSidecarConnector(new SidecarRecordingLogger());
        var discovery = new DownloadsDiscovery(@"\\.\pipe\not-a-name\with\slashes", "t", 1, 1);

        SidecarConnectResult result = await connector.ConnectAsync(discovery);

        Assert.Equal(SidecarHandshakeState.NotRunning, result.Handshake.State);
        Assert.Null(result.Session);
    }
}

/// <summary>Keeps the sentences the connector logged, so a test can check them.</summary>
internal sealed class SidecarRecordingLogger : PCManager.Services.Abstractions.IAppLogger
{
    public List<string> Lines { get; } = new();

    public string LogFilePath => "test";

    public void Info(string message) => Lines.Add(message);

    public void Error(string message, Exception? exception = null) => Lines.Add(message);
}
