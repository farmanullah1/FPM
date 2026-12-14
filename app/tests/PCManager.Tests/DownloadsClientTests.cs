// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The page's only source of downloads is the sidecar's `list` answer. These tests feed the client
/// the shapes `fpm-dl-ipc` really writes (camelCase fields, `total` omitted when the server sent no
/// length) so a wrong read shows up here rather than as an empty page.
/// </summary>
public sealed class DownloadsClientTests
{
    private const string OneItem =
        """
        {"type":"items","items":[{"id":"a1","url":"https://example.test/file.zip","dir":"C:\\Users\\me\\Downloads","name":"file.zip","kind":"http","state":"running","received":1024,"total":4096}]}
        """;

    [Fact]
    public async Task AnItemsAnswerIsRead()
    {
        var session = new ScriptedSession(OneItem);
        var client = new DownloadsClient(session);

        DownloadsListResult result = await client.ListAsync();

        Assert.True(result.Succeeded);
        DownloadItem item = Assert.Single(result.Items);
        Assert.Equal("a1", item.Id);
        Assert.Equal("file.zip", item.Name);
        Assert.Equal(DownloadKind.Http, item.Kind);
        Assert.Equal(DownloadState.Running, item.State);
        Assert.Equal(1024, item.Received);
        Assert.Equal(4096, item.Total);
        Assert.Equal(0.25, item.Fraction);
        Assert.Contains("\"type\":\"list\"", session.Sent[0], StringComparison.Ordinal);
    }

    [Fact]
    public async Task EventsBeforeTheAnswerAreSkipped()
    {
        var session = new ScriptedSession(
            """{"type":"progress","id":"a1","received":10,"bytesPerSecond":1,"connections":4,"state":"running"}""",
            """{"type":"state","id":"a1","state":"running"}""",
            OneItem);

        DownloadsListResult result = await new DownloadsClient(session).ListAsync();

        Assert.True(result.Succeeded);
        Assert.Single(result.Items);
    }

    [Fact]
    public async Task AnItemWithoutALengthSaysSizeUnknownInsteadOfZero()
    {
        const string text =
            """
            {"type":"items","items":[{"id":"b2","url":"https://example.test/movie.bin","dir":"C:\\dl","kind":"video","state":"queued","received":2048}]}
            """;

        DownloadsListResult result = await new DownloadsClient(new ScriptedSession(text)).ListAsync();

        DownloadItem item = Assert.Single(result.Items);
        Assert.Null(item.Total);
        Assert.Null(item.Fraction);
        Assert.StartsWith("Unavailable", item.SizeText, StringComparison.Ordinal);
        Assert.Equal("movie.bin", item.DisplayName);
        Assert.Equal(DownloadKind.Video, item.Kind);
    }

    [Fact]
    public async Task ARunningItemShowsWhatItHasAndWhatItNeeds()
    {
        const string text =
            """
            {"type":"items","items":[{"id":"c3","url":"https://example.test/a.bin","dir":"C:\\dl","name":"a.bin","kind":"http","state":"running","received":1048576,"total":2097152}]}
            """;

        DownloadItem item = Assert.Single(
            (await new DownloadsClient(new ScriptedSession(text)).ListAsync()).Items);

        Assert.Equal("1.0 MB of 2.0 MB", item.SizeText);
        Assert.Equal(0.5, item.Fraction);
    }

    [Fact]
    public async Task AFinishedItemShowsOnlyItsSize()
    {
        const string text =
            """
            {"type":"items","items":[{"id":"c4","url":"https://example.test/a.bin","dir":"C:\\dl","name":"a.bin","kind":"http","state":"done","received":2097152,"total":2097152}]}
            """;

        DownloadItem item = Assert.Single(
            (await new DownloadsClient(new ScriptedSession(text)).ListAsync()).Items);

        Assert.Equal("2.0 MB", item.SizeText);
    }

    [Fact]
    public async Task AnErrorAnswerIsTheSenteceShown()
    {
        var session = new ScriptedSession(
            """{"type":"error","code":"internal","message":"The engine is busy."}""");

        DownloadsListResult result = await new DownloadsClient(session).ListAsync();

        Assert.False(result.Succeeded);
        Assert.Empty(result.Items);
        Assert.Equal("The engine is busy.", result.Error);
    }

    [Fact]
    public async Task AClosedPipeIsNotAnEmptyList()
    {
        DownloadsListResult result = await new DownloadsClient(new ScriptedSession()).ListAsync();

        Assert.False(result.Succeeded);
        Assert.Contains("closed the connection", result.Error, StringComparison.Ordinal);
    }

    [Fact]
    public async Task SomethingOutsideTheProtocolIsReported()
    {
        DownloadsListResult result =
            await new DownloadsClient(new ScriptedSession("not json")).ListAsync();

        Assert.False(result.Succeeded);
        Assert.Contains("outside the protocol", result.Error, StringComparison.Ordinal);
    }

    [Fact]
    public async Task ASilentEngineTimesOutWithTheNumberItWaited()
    {
        var session = new ScriptedSession { NeverAnswers = true };
        var client = new DownloadsClient(session, TimeSpan.FromMilliseconds(100));

        DownloadsListResult result = await client.ListAsync();

        Assert.False(result.Succeeded);
        Assert.Contains("did not answer", result.Error, StringComparison.Ordinal);
    }

    [Theory]
    [InlineData("""{"type":"items","items":[{"id":"c3","url":"magnet:?xt=urn:x","dir":"C:\\dl","kind":"torrent","state":"paused","received":0}]}""", DownloadKind.Torrent, DownloadState.Paused)]
    [InlineData("""{"type":"items","items":[{"id":"c4","url":"https://x.test/a","dir":"C:\\dl","kind":"future","state":"melting","received":0}]}""", DownloadKind.Other, DownloadState.Unknown)]
    public async Task KnownAndUnknownKindsAreNamed(string text, DownloadKind kind, DownloadState state)
    {
        DownloadsListResult result = await new DownloadsClient(new ScriptedSession(text)).ListAsync();

        DownloadItem item = Assert.Single(result.Items);
        Assert.Equal(kind, item.Kind);
        Assert.Equal(state, item.State);
    }

    [Fact]
    public async Task AnItemMissingItsIdIsDroppedRatherThanGuessedAt()
    {
        const string text =
            """
            {"type":"items","items":[{"url":"https://x.test/a","dir":"C:\\dl","kind":"http","state":"queued","received":0}]}
            """;

        DownloadsListResult result = await new DownloadsClient(new ScriptedSession(text)).ListAsync();

        Assert.True(result.Succeeded);
        Assert.Empty(result.Items);
    }

    private sealed class ScriptedSession(params string[] lines) : ISidecarSession
    {
        private readonly Queue<string> _lines = new(lines);

        public List<string> Sent { get; } = new();

        public bool NeverAnswers { get; init; }

        public Task SendLineAsync(string line, CancellationToken cancellationToken = default)
        {
            Sent.Add(line);
            return Task.CompletedTask;
        }

        public async Task<string?> ReadLineAsync(CancellationToken cancellationToken = default)
        {
            if (NeverAnswers)
            {
                await Task.Delay(Timeout.Infinite, cancellationToken);
            }

            return _lines.Count > 0 ? _lines.Dequeue() : null;
        }

        public void Dispose()
        {
        }
    }
}
