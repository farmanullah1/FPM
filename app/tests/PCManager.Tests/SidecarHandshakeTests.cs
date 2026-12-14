// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The three lines of `docs/dev/DOWNLOADS_IPC.md` are the only way FPM and the Rust engine agree on
/// a session. Every refusal must come back as a sentence the page can show, and the token must never
/// appear in one.
/// </summary>
public sealed class SidecarHandshakeTests
{
    private const string Hello =
        """{"type":"hello","protocol":1,"version":"0.1.0"}""";

    private const string Ready =
        """{"type":"ready","protocol":1}""";

    private const string Token = "9f2c7a1b";

    private static async Task<(SidecarHandshakeResult Result, string Written)> RunAsync(
        string first,
        string second,
        string token = Token,
        int protocol = 1)
    {
        using var reader = new StringReader(first + "\n" + second + "\n");
        using var writer = new StringWriter();

        SidecarHandshakeResult result =
            await SidecarHandshake.RunAsync(token, protocol, reader, writer, CancellationToken.None);

        return (result, writer.ToString());
    }

    [Fact]
    public async Task AGreetingAndAReadyLineMakeASession()
    {
        (SidecarHandshakeResult result, string written) = await RunAsync(Hello, Ready);

        Assert.True(result.Succeeded);
        Assert.Contains("\"type\":\"init\"", written, StringComparison.Ordinal);
        Assert.Contains("\"protocol\":1", written, StringComparison.Ordinal);
        Assert.Contains(Token, written, StringComparison.Ordinal);
    }

    [Fact]
    public async Task AnotherProtocolIsRefusedBeforeTheTokenIsSent()
    {
        const string other =
            """{"type":"hello","protocol":2,"version":"0.1.0"}""";

        (SidecarHandshakeResult result, string written) = await RunAsync(other, Ready);

        Assert.Equal(SidecarHandshakeState.ProtocolMismatch, result.State);
        Assert.Contains("protocol 1", result.Message, StringComparison.Ordinal);
        Assert.Contains("protocol 2", result.Message, StringComparison.Ordinal);
        Assert.Contains("update FPM", result.Message, StringComparison.Ordinal);
        Assert.Empty(written);
    }

    [Theory]
    [InlineData("""{"type":"error","code":"unauthorized","message":"no"}""")]
    [InlineData("""{"type":"error","code":"protocol","message":"no"}""")]
    [InlineData("""{"type":"error","code":"bad-json","message":"no"}""")]
    public async Task AnErrorAnswerIsNamed(string answer)
    {
        (SidecarHandshakeResult result, _) = await RunAsync(Hello, answer);

        Assert.False(result.Succeeded);

        SidecarHandshakeState expected = answer.Contains("unauthorized", StringComparison.Ordinal)
            ? SidecarHandshakeState.Unauthorized
            : answer.Contains("protocol", StringComparison.Ordinal)
                ? SidecarHandshakeState.ProtocolMismatch
                : SidecarHandshakeState.Unexpected;

        Assert.Equal(expected, result.State);
    }

    [Fact]
    public async Task AReadyLineWithAnotherNumberIsStillAMismatch()
    {
        (SidecarHandshakeResult result, _) = await RunAsync(
            Hello,
            """{"type":"ready","protocol":7}""");

        Assert.Equal(SidecarHandshakeState.ProtocolMismatch, result.State);
        Assert.Contains("protocol 7", result.Message, StringComparison.Ordinal);
    }

    [Theory]
    [InlineData("not json")]
    [InlineData("[]")]
    [InlineData("\"text\"")]
    [InlineData("""{"type":"bye"}""")]
    [InlineData("""{"type":5,"protocol":1}""")]
    public async Task SomethingElseIsNotAHandshake(string first)
    {
        (SidecarHandshakeResult result, string written) = await RunAsync(first, Ready);

        Assert.Equal(SidecarHandshakeState.Unexpected, result.State);
        Assert.Empty(written);
    }

    [Fact]
    public async Task AnEngineThatSaysNothingIsNotRunning()
    {
        (SidecarHandshakeResult result, _) = await RunAsync(string.Empty, string.Empty);

        Assert.Equal(SidecarHandshakeState.NotRunning, result.State);
    }

    [Fact]
    public async Task AnEngineThatHangsUpIsNotRunning()
    {
        using var reader = new StringReader(Hello + "\n");
        using var writer = new StringWriter();

        SidecarHandshakeResult result =
            await SidecarHandshake.RunAsync(Token, 1, reader, writer, CancellationToken.None);

        Assert.Equal(SidecarHandshakeState.NotRunning, result.State);
    }

    [Fact]
    public async Task AnEmptyTokenIsANoWithoutSendingAnything()
    {
        (SidecarHandshakeResult result, string written) = await RunAsync(Hello, Ready, token: string.Empty);

        Assert.Equal(SidecarHandshakeState.Unauthorized, result.State);
        Assert.Empty(written);
    }

    [Theory]
    [InlineData("""{"type":"error","code":"protocol","message":"no"}""")]
    [InlineData("""{"type":"ready","protocol":9}""")]
    [InlineData("not json")]
    public async Task NoOutcomeCarriesTheToken(string answer)
    {
        (SidecarHandshakeResult result, _) = await RunAsync(Hello, answer);

        Assert.DoesNotContain(Token, result.Message, StringComparison.Ordinal);
    }
}
