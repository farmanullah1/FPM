// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;

namespace PCManager.ViewModels;

/// <summary>
/// The Downloads page (V9-82). It starts the engine through the supervisor, reads the queue with the
/// contract's `list`, and says why the queue is unavailable instead of showing an empty page — a
/// missing binary, a guessed pipe name or a silent engine are three different sentences.
/// </summary>
public sealed partial class DownloadsViewModel : ViewModelBase
{
    private readonly IDownloadsQueue _queue;

    public DownloadsViewModel(IDownloadsQueue queue)
    {
        _queue = queue;
        // Both commands are disabled while a pipe call is in flight, so a click during the engine's cold
        // start is either queued by the button state or shown, never dropped silently.
        RefreshCommand = new AsyncRelayCommand(RefreshAsync, () => !IsBusy);
        ToggleAddCommand = new RelayCommand(() => IsAddOpen = !IsAddOpen);
        AddCommand = new AsyncRelayCommand(AddAsync, () => !IsBusy);
    }

    /// <inheritdoc />
    protected override void OnBusyChanged()
    {
        RefreshCommand.NotifyCanExecuteChanged();
        AddCommand.NotifyCanExecuteChanged();
    }

    /// <summary>The rows, in the order the engine reports them (newest first).</summary>
    public ObservableCollection<DownloadRowViewModel> Items { get; } = new();

    /// <summary>The header's primary button.</summary>
    public IAsyncRelayCommand RefreshCommand { get; }

    /// <summary>Shows or hides the add panel; the header's secondary button runs it.</summary>
    public IRelayCommand ToggleAddCommand { get; }

    /// <summary>Sends the link to the engine. The folder is created first when it does not exist.</summary>
    public IAsyncRelayCommand AddCommand { get; }

    /// <summary>True while the add panel is open.</summary>
    [ObservableProperty]
    private bool _isAddOpen;

    /// <summary>What the user pasted. One link per add, as the contract's `add` command takes one.</summary>
    [ObservableProperty]
    private string _addUrl = string.Empty;

    /// <summary>Where the file is written; the spec's default is `Downloads\FPM`.</summary>
    [ObservableProperty]
    private string _addFolder = DefaultFolder;

    /// <summary>The add panel's own line: what happened, or why nothing did.</summary>
    [ObservableProperty]
    private string _addStatus = string.Empty;

    /// <summary>`Downloads\FPM` under the signed-in profile, the folder the plan names.</summary>
    public static string DefaultFolder => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),
        "Downloads",
        "FPM");

    /// <summary>One line under the header: what was read, and when.</summary>
    [ObservableProperty]
    private string _summary = "The queue has not been read yet.";

    /// <summary>True when there is no usable engine; the card explains it.</summary>
    [ObservableProperty]
    private bool _isUnavailable;

    /// <summary>The supervisor's or the engine's own sentence, shown verbatim.</summary>
    [ObservableProperty]
    private string _unavailableMessage = string.Empty;

    /// <summary>True when the engine answered and has nothing queued.</summary>
    [ObservableProperty]
    private bool _isEmpty;

    /// <summary>
    /// True when there is a row to draw. The list is hidden rather than left empty: an empty
    /// <c>ListBox</c> paints its own background over the card that explains the empty state.
    /// </summary>
    public bool HasItems => !IsEmpty;

    partial void OnIsEmptyChanged(bool value) => OnPropertyChanged(nameof(HasItems));

    /// <summary>How often the page re-reads the queue while something is downloading.</summary>
    public TimeSpan LiveInterval { get; init; } = TimeSpan.FromSeconds(2);

    /// <summary>The clock the rate is measured against; a test replaces it.</summary>
    public Func<DateTime> Clock { get; init; } = () => DateTime.UtcNow;

    private readonly Dictionary<string, (long Received, DateTime At)> _lastReceived = new();
    private CancellationTokenSource? _watching;

    /// <summary>
    /// Re-reads the queue on a timer so a downloading row keeps moving. The engine sends its own
    /// `progress` events on a second pipe, which this page does not open; the rate below is therefore
    /// FPM's own measurement between two reads, never presented as the engine's figure.
    /// </summary>
    public void StartWatching()
    {
        if (_watching is not null)
        {
            return;
        }

        _watching = new CancellationTokenSource();
        _ = WatchAsync(_watching.Token);
    }

    /// <summary>Stops the timer; the page is no longer on screen.</summary>
    public void StopWatching()
    {
        if (_watching is null)
        {
            return;
        }

        _watching.Cancel();
        _watching.Dispose();
        _watching = null;
    }

    private async Task WatchAsync(CancellationToken cancellationToken)
    {
        using var timer = new PeriodicTimer(LiveInterval);

        try
        {
            while (await timer.WaitForNextTickAsync(cancellationToken).ConfigureAwait(true))
            {
                if (Items.Any(row => row.Item.State is DownloadState.Running or DownloadState.Queued))
                {
                    await RefreshAsync().ConfigureAwait(true);
                }
            }
        }
        catch (OperationCanceledException)
        {
            // Leaving the page is not an error.
        }
    }

    /// <inheritdoc />
    public override Task LoadAsync() => RefreshAsync();

    /// <summary>Starts the engine if needed, then replaces the rows with what it reports.</summary>
    public async Task RefreshAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;

        try
        {
            SidecarOutcome outcome = await _queue.EnsureRunningAsync().ConfigureAwait(true);

            if (!outcome.Running)
            {
                ShowUnavailable(outcome.Message);
                return;
            }

            DownloadsListResult list = await _queue.ListAsync().ConfigureAwait(true);

            if (!list.Succeeded)
            {
                ShowUnavailable(list.Error!);
                return;
            }

            IsUnavailable = false;
            UnavailableMessage = string.Empty;
            Items.Clear();

            DateTime now = Clock();

            foreach (DownloadItem item in list.Items)
            {
                var row = new DownloadRowViewModel(item, this);

                if (_lastReceived.TryGetValue(item.Id, out (long Received, DateTime At) before))
                {
                    double seconds = (now - before.At).TotalSeconds;
                    long delta = item.Received - before.Received;

                    if (seconds > 0 && delta > 0)
                    {
                        row.SetRate(delta / seconds);
                    }
                }

                Items.Add(row);
            }

            _lastReceived.Clear();

            foreach (DownloadItem item in list.Items)
            {
                _lastReceived[item.Id] = (item.Received, now);
            }

            IsEmpty = Items.Count == 0;
            Summary = Items.Count switch
            {
                0 => "Nothing is queued.",
                1 => "1 download.",
                _ => $"{Items.Count} downloads.",
            };
            StatusMessage = $"Queue read at {DateTime.Now:HH:mm}.";
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            // Reading the queue must never take the shell down.
            ShowUnavailable($"The queue could not be read: {ex.Message}");
        }
        finally
        {
            IsBusy = false;
        }
    }

    /// <summary>
    /// Creates the save folder when needed and asks the engine to queue the link. A refusal is shown
    /// in the panel and the queue is left alone, so a failed add never looks like a successful one.
    /// </summary>
    public async Task AddAsync()
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;

        try
        {
            string folder = AddFolder.Trim();
            Directory.CreateDirectory(folder);

            DownloadAddResult result = await _queue.AddAsync(AddUrl, folder).ConfigureAwait(true);

            if (!result.Succeeded)
            {
                AddStatus = result.Error ?? "The engine did not accept that link.";
                return;
            }

            AddStatus = "Queued.";
            AddUrl = string.Empty;
            IsAddOpen = false;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or ArgumentException)
        {
            AddStatus = $"That folder cannot be used: {ex.Message}";
            return;
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            AddStatus = $"The link could not be added: {ex.Message}";
            return;
        }
        finally
        {
            IsBusy = false;
        }

        await RefreshAsync().ConfigureAwait(true);
    }

    /// <summary>Stops one download, keeping its resume data, then re-reads the queue.</summary>
    public Task PauseAsync(DownloadRowViewModel row) => ChangeAsync(row.Id, _queue.PauseAsync);

    /// <summary>Restarts one paused download, then re-reads the queue.</summary>
    public Task ResumeAsync(DownloadRowViewModel row) => ChangeAsync(row.Id, _queue.ResumeAsync);

    /// <summary>Removes one download and its partial data, then re-reads the queue.</summary>
    public Task CancelAsync(DownloadRowViewModel row) => ChangeAsync(row.Id, _queue.CancelAsync);

    private async Task ChangeAsync(
        string id,
        Func<string, CancellationToken, Task<DownloadStateResult>> command)
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;

        try
        {
            DownloadStateResult result = await command(id, CancellationToken.None).ConfigureAwait(true);

            if (!result.Succeeded)
            {
                StatusMessage = result.Error ?? "The engine refused that command.";
                return;
            }
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            StatusMessage = $"The command failed: {ex.Message}";
        }
        finally
        {
            IsBusy = false;
        }

        await RefreshAsync().ConfigureAwait(true);
    }

    private void ShowUnavailable(string message)
    {
        Items.Clear();
        IsEmpty = false;
        IsUnavailable = true;
        UnavailableMessage = message;
        Summary = "Queue unavailable.";
        StatusMessage = message;
    }
}

/// <summary>
/// One row: the engine's item plus the two facts the page derives from it (a percentage only when a
/// total was sent) and the three commands that apply to its state.
/// </summary>
public sealed partial class DownloadRowViewModel : ObservableObject
{
    private readonly DownloadsViewModel _owner;

    public DownloadRowViewModel(DownloadItem item, DownloadsViewModel owner)
    {
        Item = item;
        _owner = owner;
        PauseCommand = new AsyncRelayCommand(() => _owner.PauseAsync(this), () => CanPause);
        ResumeCommand = new AsyncRelayCommand(() => _owner.ResumeAsync(this), () => CanResume);
        CancelCommand = new AsyncRelayCommand(() => _owner.CancelAsync(this), () => CanCancel);
    }

    /// <summary>The item exactly as the engine reported it.</summary>
    public DownloadItem Item { get; }

    /// <summary>The id the commands carry.</summary>
    public string Id => Item.Id;

    /// <summary>The requested name, else the URL's file name.</summary>
    public string Name => Item.DisplayName;

    /// <summary>Where it is being written; shown as the row's second line.</summary>
    public string Folder => Item.Dir;

    /// <summary>The size, or "Unavailable (N so far)" when the server sent no length.</summary>
    public string SizeText => Item.SizeText;

    /// <summary>The rate FPM measured between two reads, or 0 when it has only one reading.</summary>
    public double BytesPerSecond { get; private set; }

    /// <summary>"1.4 MB/s", or empty when there is no measurement.</summary>
    public string SpeedText => BytesPerSecond > 0
        ? $"{DownloadItem.FormatBytes((long)BytesPerSecond)}/s"
        : string.Empty;

    /// <summary>The state, with the rate beside it while one is known.</summary>
    public string StatusText => SpeedText.Length == 0 ? StateText : $"{StateText} · {SpeedText}";

    /// <summary>Records the measured rate and refreshes the two strings that show it.</summary>
    public void SetRate(double bytesPerSecond)
    {
        BytesPerSecond = bytesPerSecond;
        OnPropertyChanged(nameof(SpeedText));
        OnPropertyChanged(nameof(StatusText));
    }

    /// <summary>The state in words, never a raw enum name.</summary>
    public string StateText => Item.State switch
    {
        DownloadState.Queued => "Queued",
        DownloadState.Running => "Downloading",
        DownloadState.Paused => "Paused",
        DownloadState.Done => "Done",
        DownloadState.Failed => "Failed",
        DownloadState.Cancelled => "Cancelled",
        _ => "Unknown",
    };

    /// <summary>0–100, drawn only when <see cref="HasTotal"/> is true.</summary>
    public double Percent => Item.Fraction is { } fraction ? fraction * 100 : 0;

    /// <summary>False when the server sent no length, so the bar is hidden instead of showing 0 %.</summary>
    public bool HasTotal => Item.Total is > 0;

    /// <summary>The engine accepts a pause for a queued or running download.</summary>
    public bool CanPause => Item.State is DownloadState.Queued or DownloadState.Running;

    /// <summary>Only a paused download can be resumed.</summary>
    public bool CanResume => Item.State == DownloadState.Paused;

    /// <summary>Done and cancelled downloads have nothing left to cancel.</summary>
    public bool CanCancel => Item.State is not (DownloadState.Done or DownloadState.Cancelled);

    public IAsyncRelayCommand PauseCommand { get; }

    public IAsyncRelayCommand ResumeCommand { get; }

    public IAsyncRelayCommand CancelCommand { get; }
}
