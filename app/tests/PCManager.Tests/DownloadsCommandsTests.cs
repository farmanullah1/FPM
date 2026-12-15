// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// `add`, `pause`, `resume` and `cancel` as the page's buttons will send them: the JSON is checked
/// as wire text against `fpm_dl_ipc::ClientMessage`, and a request the client can already refuse is
/// never put on the pipe.
/// </summary>
public sealed class DownloadsCommandsTests
{
    private const string Added = """{"type":"added","id":"d1"}""";

    [Fact]
    public async Task AnAddSendsOnlyTheFieldsItHas()
    {
        var session = new RecordingSession(Added);
        var client = new DownloadsClient(session);

        DownloadAddResult result = await client.AddAsync(
            "https://example.test/a.zip", @"C:\Users\me\Downloads");

        Assert.True(result.Succeeded);
        Assert.Equal("d1", result.Id);
        Assert.Equal(
            """{"type":"add","url":"https://example.test/a.zip","dir":"C:\\Users\\me\\Downloads","kind":"http"}""",
            session.Sent[0]);
    }

    [Fact]
    public async Task AnAddCarriesTheChosenNameChecksumAndConnections()
    {
        var session = new RecordingSession(Added);
        var client = new DownloadsClient(session);

        await client.AddAsync(
            "magnet:?xt=urn:btih:abc",
            @"C:\dl",
            DownloadKind.Torrent,
            name: "linux.iso",
            checksum: "sha256:" + new string('a', 64),
            connections: 4);

        string sent = session.Sent[0];

        Assert.Contains("\"kind\":\"torrent\"", sent, StringComparison.Ordinal);
        Assert.Contains("\"name\":\"linux.iso\"", sent, StringComparison.Ordinal);
        Assert.Contains("\"connections\":4", sent, StringComparison.Ordinal);
        Assert.Contains("\"checksum\":\"sha256:aaaa", sent, StringComparison.Ordinal);
    }

    [Theory]
    [InlineData("ftp://example.test/a.zip")]
    [InlineData("file:///C:/Windows/notepad.exe")]
    [InlineData("not a link")]
    [InlineData("")]
    public async Task AnAddressTheEngineWouldRefuseIsNeverSent(string url)
    {
        var session = new RecordingSession(Added);
        var client = new DownloadsClient(session);

        DownloadAddResult result = await client.AddAsync(url, @"C:\dl");

        Assert.False(result.Succeeded);
        Assert.Empty(session.Sent);
        Assert.False(string.IsNullOrWhiteSpace(result.Error));
    }

    [Fact]
    public async Task ARelativeFolderIsRefusedBeforeTheRoundTrip()
    {
        var session = new RecordingSession(Added);

        DownloadAddResult result = await new DownloadsClient(session)
            .AddAsync("https://example.test/a.zip", "Downloads\\FPM");

        Assert.False(result.Succeeded);
        Assert.Empty(session.Sent);
    }

    [Fact]
    public async Task AnAddAnsweredWithAnErrorIsASentence()
    {
        var session = new RecordingSession(
            """{"type":"error","code":"duplicate","message":"That link is already queued."}""");

        DownloadAddResult result = await new DownloadsClient(session)
            .AddAsync("https://example.test/a.zip", @"C:\dl");

        Assert.False(result.Succeeded);
        Assert.Equal("That link is already queued.", result.Error);
        Assert.Null(result.Id);
    }

    [Theory]
    [InlineData("pause", "paused")]
    [InlineData("resume", "running")]
    [InlineData("cancel", "cancelled")]
    public async Task AStateCommandIsAnsweredWithTheNewState(string command, string state)
    {
        var session = new RecordingSession(
            $$"""{"type":"state","id":"d1","state":"{{state}}"}""");
        var client = new DownloadsClient(session);

        DownloadStateResult result = command switch
        {
            "pause" => await client.PauseAsync("d1"),
            "resume" => await client.ResumeAsync("d1"),
            _ => await client.CancelAsync("d1"),
        };

        Assert.True(result.Succeeded);
        Assert.Equal($$"""{"type":"{{command}}","id":"d1"}""", session.Sent[0]);
    }

    [Fact]
    public async Task AStateAnswerMapsToTheModelState()
    {
        var session = new RecordingSession("""{"type":"state","id":"d1","state":"paused"}""");

        DownloadStateResult result = await new DownloadsClient(session).PauseAsync("d1");

        Assert.Equal(DownloadState.Paused, result.State);
    }

    [Fact]
    public async Task AnEmptyIdIsNotSent()
    {
        var session = new RecordingSession("""{"type":"state","id":"d1","state":"paused"}""");

        DownloadStateResult result = await new DownloadsClient(session).PauseAsync("  ");

        Assert.False(result.Succeeded);
        Assert.Empty(session.Sent);
    }

    [Fact]
    public async Task ProgressForAnotherDownloadDoesNotAnswerAStateCommand()
    {
        var session = new RecordingSession(
            """{"type":"progress","id":"d2","received":5,"bytesPerSecond":1,"connections":2,"state":"running"}""",
            """{"type":"state","id":"d1","state":"paused"}""");

        DownloadStateResult result = await new DownloadsClient(session).PauseAsync("d1");

        Assert.True(result.Succeeded);
        Assert.Equal(DownloadState.Paused, result.State);
    }

    private sealed class RecordingSession(params string[] lines) : ISidecarSession
    {
        private readonly Queue<string> _lines = new(lines);

        public List<string> Sent { get; } = new();

        public Task SendLineAsync(string line, CancellationToken cancellationToken = default)
        {
            Sent.Add(line);
            return Task.CompletedTask;
        }

        public Task<string?> ReadLineAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(_lines.Count > 0 ? _lines.Dequeue() : null);

        public void Dispose()
        {
        }
    }
}
