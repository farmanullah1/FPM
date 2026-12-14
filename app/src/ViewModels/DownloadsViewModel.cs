// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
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
        RefreshCommand = new AsyncRelayCommand(RefreshAsync);
    }

    /// <summary>The rows, in the order the engine reports them (newest first).</summary>
    public ObservableCollection<DownloadRowViewModel> Items { get; } = new();

    /// <summary>The header's primary button.</summary>
    public IAsyncRelayCommand RefreshCommand { get; }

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

            foreach (DownloadItem item in list.Items)
            {
                Items.Add(new DownloadRowViewModel(item, this));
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
