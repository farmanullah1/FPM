// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;

namespace PCManager.ViewModels;

/// <summary>
/// The add panel (V9-82) and the command-line hand-off into it (V9-83). Both run the same command
/// and report through the same line, so a link from a browser cannot take a quieter path.
/// </summary>
public sealed partial class DownloadsViewModel
{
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


    /// <summary>
    /// Creates the save folder when needed and asks the engine to queue the link. A refusal is shown
    /// in the panel and the queue is left alone, so a failed add never looks like a successful one.
    /// </summary>
    public async Task AddAsync()
    {
        await AddCoreAsync(name: null).ConfigureAwait(true);
    }

    /// <summary>
    /// V9-83: a link that arrived on the command line or through the single-instance hand-off. It
    /// fills the same panel the user would type into and runs the same path, so the page — not a
    /// second, quieter code path — reports what happened.
    /// </summary>
    public async Task AddFromCommandLineAsync(string url, string? folder, string? name)
    {
        AddUrl = url;
        IsAddOpen = true;
        AddStatus = string.Empty;

        if (!string.IsNullOrWhiteSpace(folder))
        {
            AddFolder = folder;
        }

        await AddCoreAsync(name).ConfigureAwait(true);
    }

    private async Task AddCoreAsync(string? name)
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

            DownloadAddResult result = await _queue
                .AddAsync(AddUrl, folder, DownloadKind.Http, name)
                .ConfigureAwait(true);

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
}
