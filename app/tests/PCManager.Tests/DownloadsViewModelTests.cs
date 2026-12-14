// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The Downloads page must never confuse "the engine is not running" with "nothing is queued", and a
/// row's buttons must match its state. Both are checked here without a process or a pipe.
/// </summary>
public sealed class DownloadsViewModelTests
{
    private static readonly DownloadItem Running = new(
        "a1", "https://example.test/file.zip", @"C:\dl", "file.zip",
        DownloadKind.Http, DownloadState.Running, 1024, 4096);

    [Fact]
    public async Task AGoodReadFillsTheRowsAndCountsThem()
    {
        var queue = new FakeQueue { Items = [Running, Running with { Id = "a2" }] };
        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        Assert.False(page.IsUnavailable);
        Assert.False(page.IsEmpty);
        Assert.Equal(2, page.Items.Count);
        Assert.True(page.HasItems);
        Assert.Equal("2 downloads.", page.Summary);
        Assert.StartsWith("Queue read at", page.StatusMessage, StringComparison.Ordinal);
    }

    [Fact]
    public async Task AnEmptyQueueSaysSoAndIsNotAnError()
    {
        var page = new DownloadsViewModel(new FakeQueue());

        await page.RefreshAsync();

        Assert.False(page.IsUnavailable);
        Assert.True(page.IsEmpty);
        Assert.Equal("Nothing is queued.", page.Summary);
        Assert.False(page.HasItems);
        Assert.Empty(page.Items);
    }

    [Fact]
    public async Task AnEngineThatCannotStartShowsTheSupervisorsSentence()
    {
        var queue = new FakeQueue
        {
            Outcome = new SidecarOutcome(
                SidecarStatus.Unavailable,
                "The download engine is not in the application folder. Reinstall FPM to restore it."),
        };

        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        Assert.True(page.IsUnavailable);
        Assert.False(page.IsEmpty);
        Assert.Equal(queue.Outcome!.Message, page.UnavailableMessage);
        Assert.Equal("Queue unavailable.", page.Summary);
        Assert.Empty(page.Items);
    }

    [Fact]
    public async Task ARefusedListIsUnavailableRatherThanEmpty()
    {
        var queue = new FakeQueue { ListError = "The download engine did not answer within 10 seconds." };
        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        Assert.True(page.IsUnavailable);
        Assert.Equal(queue.ListError, page.UnavailableMessage);
        Assert.Equal(1, queue.ListCalls);
    }

    [Fact]
    public async Task AProtocolMismatchIsItsOwnSentence()
    {
        var queue = new FakeQueue
        {
            Outcome = new SidecarOutcome(
                SidecarStatus.ProtocolMismatch,
                "FPM and its download engine are different versions — update FPM."),
        };

        var page = new DownloadsViewModel(queue);
        await page.RefreshAsync();

        Assert.True(page.IsUnavailable);
        Assert.Contains("update FPM", page.UnavailableMessage, StringComparison.Ordinal);
    }

    [Theory]
    [InlineData(DownloadState.Running, true, false, true)]
    [InlineData(DownloadState.Queued, true, false, true)]
    [InlineData(DownloadState.Paused, false, true, true)]
    [InlineData(DownloadState.Done, false, false, false)]
    [InlineData(DownloadState.Cancelled, false, false, false)]
    public async Task AButtonsVisibilityMatchesTheState(
        DownloadState state,
        bool canPause,
        bool canResume,
        bool canCancel)
    {
        var queue = new FakeQueue { Items = [Running with { State = state }] };
        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        DownloadRowViewModel row = Assert.Single(page.Items);
        Assert.Equal(canPause, row.CanPause);
        Assert.Equal(canResume, row.CanResume);
        Assert.Equal(canCancel, row.CanCancel);
    }

    [Fact]
    public async Task ALengthTheServerNeverSentHidesTheBar()
    {
        var queue = new FakeQueue { Items = [Running with { Total = null }] };
        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        DownloadRowViewModel row = Assert.Single(page.Items);
        Assert.False(row.HasTotal);
        Assert.StartsWith("Unavailable", row.SizeText, StringComparison.Ordinal);
        Assert.Equal("Downloading", row.StateText);
    }

    [Fact]
    public async Task ALengthThatWasSentIsAPercentage()
    {
        var queue = new FakeQueue { Items = [Running] };
        var page = new DownloadsViewModel(queue);

        await page.RefreshAsync();

        DownloadRowViewModel row = Assert.Single(page.Items);
        Assert.True(row.HasTotal);
        Assert.Equal(25, row.Percent);
    }

    [Fact]
    public async Task PausingARowReachesTheEngineAndThenRereads()
    {
        var queue = new FakeQueue { Items = [Running] };
        var page = new DownloadsViewModel(queue);
        await page.RefreshAsync();

        await page.PauseAsync(Assert.Single(page.Items));

        Assert.Equal(["pause:a1"], queue.Calls);
        Assert.Equal(2, queue.ListCalls);
    }

    [Fact]
    public async Task ARefusedCommandIsShownAndTheQueueIsNotReread()
    {
        var queue = new FakeQueue
        {
            Items = [Running],
            StateError = "That download is no longer queued.",
        };
        var page = new DownloadsViewModel(queue);
        await page.RefreshAsync();

        await page.ResumeAsync(Assert.Single(page.Items));

        Assert.Equal("That download is no longer queued.", page.StatusMessage);
        Assert.Equal(1, queue.ListCalls);
    }

    [Fact]
    public async Task AddingALinkSendsItWithTheFolderAndThenRereads()
    {
        string folder = Path.Combine(Path.GetTempPath(), $"fpm-add-{Guid.NewGuid():N}", "FPM");
        var queue = new FakeQueue { Items = [Running] };
        var page = new DownloadsViewModel(queue)
        {
            AddUrl = " https://example.test/a.zip ",
            AddFolder = folder,
            IsAddOpen = true,
        };

        await page.AddAsync();

        Assert.Equal(["add:https://example.test/a.zip"], queue.Calls);
        Assert.Equal(1, queue.ListCalls);
        Assert.Equal("Queued.", page.AddStatus);
        Assert.Equal(string.Empty, page.AddUrl);
        Assert.False(page.IsAddOpen);
        Assert.True(Directory.Exists(folder), "the default save folder is created before the add");

        Directory.Delete(Path.GetDirectoryName(folder)!, recursive: true);
    }

    [Fact]
    public async Task ARefusedAddShowsTheSentenceAndLeavesTheQueueAlone()
    {
        string folder = Path.Combine(Path.GetTempPath(), $"fpm-add-{Guid.NewGuid():N}");
        var queue = new FakeQueue { AddError = "That link is already queued.", Items = [Running] };
        var page = new DownloadsViewModel(queue)
        {
            AddUrl = "https://example.test/a.zip",
            AddFolder = folder,
        };

        await page.AddAsync();

        Assert.Equal("That link is already queued.", page.AddStatus);
        Assert.Equal(0, queue.ListCalls);
        Assert.Equal("https://example.test/a.zip", page.AddUrl);

        Directory.Delete(folder, recursive: true);
    }

    [Fact]
    public async Task AFolderThatCannotBeCreatedIsItsOwnSentence()
    {
        var queue = new FakeQueue();
        var page = new DownloadsViewModel(queue)
        {
            AddUrl = "https://example.test/a.zip",
            // A file cannot be a directory, so creating the folder fails the way a protected path does.
            AddFolder = Path.Combine(Path.GetTempPath(), $"fpm-add-file-{Guid.NewGuid():N}"),
        };
        File.WriteAllText(page.AddFolder, "not a folder");

        await page.AddAsync();

        Assert.StartsWith("That folder cannot be used", page.AddStatus, StringComparison.Ordinal);
        Assert.Empty(queue.Calls);

        File.Delete(page.AddFolder);
    }

    [Fact]
    public async Task ARunningRowShowsTheRateBetweenTwoReads()
    {
        var queue = new FakeQueue { Items = [Running with { Received = 1_000 }] };
        DateTime now = new(2026, 12, 14, 12, 0, 0, DateTimeKind.Utc);
        var page = new DownloadsViewModel(queue) { Clock = () => now };

        await page.RefreshAsync();

        Assert.Equal(string.Empty, page.Items[0].SpeedText);

        // One more read two seconds later, 2 MB further on: the page's own measurement.
        queue.Items = [Running with { Received = 1_000 + 2_000_000 }];
        now = now.AddSeconds(2);
        await page.RefreshAsync();

        Assert.Equal("976.6 KB/s", page.Items[0].SpeedText);
        Assert.Equal("Downloading · 976.6 KB/s", page.Items[0].StatusText);
    }

    [Fact]
    public async Task ARowThatDidNotMoveGetsNoRate()
    {
        var queue = new FakeQueue { Items = [Running with { Received = 1_000 }] };
        DateTime now = new(2026, 12, 14, 12, 0, 0, DateTimeKind.Utc);
        var page = new DownloadsViewModel(queue) { Clock = () => now };

        await page.RefreshAsync();
        now = now.AddSeconds(2);
        await page.RefreshAsync();

        Assert.Equal(string.Empty, page.Items[0].SpeedText);
        Assert.Equal("Downloading", page.Items[0].StatusText);
    }

    private sealed class FakeQueue : IDownloadsQueue
    {
        public SidecarOutcome? Outcome { get; init; }

        public string? AddError { get; init; }

        public IReadOnlyList<DownloadItem> Items { get; set; } = [];

        public string? ListError { get; init; }

        public string? StateError { get; init; }

        public List<string> Calls { get; } = new();

        public int ListCalls { get; private set; }

        public bool ListCalled => ListCalls > 0;

        public Task<SidecarOutcome> EnsureRunningAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(Outcome ?? new SidecarOutcome(SidecarStatus.Running, "running"));

        public Task<DownloadsListResult> ListAsync(CancellationToken cancellationToken = default)
        {
            ListCalls++;
            return Task.FromResult(ListError is null
                ? new DownloadsListResult(Items, null)
                : DownloadsListResult.Failed(ListError));
        }

        public Task<DownloadAddResult> AddAsync(
            string url,
            string dir,
            DownloadKind kind = DownloadKind.Http,
            string? name = null,
            string? checksum = null,
            int? connections = null,
            CancellationToken cancellationToken = default)
        {
            Calls.Add($"add:{url.Trim()}");
            return Task.FromResult(AddError is null
                ? new DownloadAddResult("d1", null)
                : DownloadAddResult.Failed(AddError));
        }

        public Task<DownloadStateResult> PauseAsync(string id, CancellationToken cancellationToken = default) =>
            State("pause", id);

        public Task<DownloadStateResult> ResumeAsync(string id, CancellationToken cancellationToken = default) =>
            State("resume", id);

        public Task<DownloadStateResult> CancelAsync(string id, CancellationToken cancellationToken = default) =>
            State("cancel", id);

        private Task<DownloadStateResult> State(string command, string id)
        {
            Calls.Add($"{command}:{id}");
            return Task.FromResult(StateError is null
                ? new DownloadStateResult(DownloadState.Paused, null)
                : DownloadStateResult.Failed(StateError));
        }
    }
}
