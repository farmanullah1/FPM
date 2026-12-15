// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class StorageMapTests
{
    private const string Root = @"C:\demo";

    [Fact]
    public async Task Scan_lists_measured_folders_largest_first()
    {
        var harness = Create(new[]
        {
            (Root, new[]
            {
                Folder("Windows", Root + @"\Windows", 2048),
                Folder("Users", Root + @"\Users", 9192),
            }),
        });

        await harness.Vm.ScanAsync();

        Assert.Equal(Root, harness.Vm.CurrentPath);
        Assert.True(harness.Vm.HasFolders);
        Assert.Equal(new[] { "Users", "Windows" }, harness.Vm.VisibleFolders.Select(item => item.Name));
        Assert.Contains("2 folder(s) measured", harness.Vm.SummaryText);
        Assert.Contains("Nothing was changed", harness.Vm.StatusMessage);
    }

    [Fact]
    public async Task Drill_down_measures_the_selected_folder_and_allows_going_up()
    {
        var harness = Create(new[]
        {
            (Root, new[] { Folder("Users", Root + @"\Users", 9192) }),
            (Root + @"\Users", new[] { Folder("Public", Root + @"\Users\Public", 64) }),
        });

        await harness.Vm.ScanAsync();
        await harness.Vm.DrillDownAsync(harness.Vm.Folders[0]);

        Assert.Equal(Root + @"\Users", harness.Vm.CurrentPath);
        Assert.Equal("Public", Assert.Single(harness.Vm.VisibleFolders).Name);
        Assert.Equal(Root, harness.Vm.ParentPath);
        Assert.True(harness.Vm.CanGoUp);
        Assert.Equal(new[] { Root, Root + @"\Users" }, harness.Storage.Requests);
    }

    [Fact]
    public async Task Drive_root_has_no_parent_and_going_up_keeps_it_in_place()
    {
        var harness = Create(Array.Empty<(string Root, StorageFolderItem[] Items)>(), startPath: @"C:\");

        Assert.False(harness.Vm.CanGoUp);
        Assert.False(harness.Vm.GoUpCommand.CanExecute(null));

        await harness.Vm.GoUpAsync();

        Assert.Equal(@"C:\", harness.Vm.CurrentPath);
        Assert.Empty(harness.Storage.Requests);
    }

    [Fact]
    public async Task Search_filters_by_name_without_case_sensitivity_and_clears_back()
    {
        var harness = Create(new[]
        {
            (Root, new[]
            {
                Folder("Windows", Root + @"\Windows", 2048),
                Folder("Users", Root + @"\Users", 9192),
            }),
        });

        await harness.Vm.ScanAsync();
        harness.Vm.SearchQuery = "WIN";

        Assert.Equal("Windows", Assert.Single(harness.Vm.VisibleFolders).Name);

        harness.Vm.SearchQuery = string.Empty;

        Assert.Equal(2, harness.Vm.VisibleFolders.Count);
    }

    [Fact]
    public async Task Search_without_a_match_explains_the_query()
    {
        var harness = Create(new[]
        {
            (Root, new[] { Folder("Windows", Root + @"\Windows", 2048) }),
        });

        await harness.Vm.ScanAsync();
        harness.Vm.SearchQuery = "nothing-here";

        Assert.False(harness.Vm.HasFolders);
        Assert.Contains("nothing-here", harness.Vm.EmptyText);
    }

    [Fact]
    public async Task An_empty_measurement_reports_an_honest_empty_state()
    {
        var harness = Create(Array.Empty<(string Root, StorageFolderItem[] Items)>());

        Assert.Contains("Choose Scan folders", harness.Vm.EmptyText);

        await harness.Vm.ScanAsync();

        Assert.False(harness.Vm.HasFolders);
        Assert.Empty(harness.Vm.Folders);
        Assert.Contains("No folder with a measurable size", harness.Vm.EmptyText);
        Assert.Contains("Nothing was measured", harness.Vm.StatusMessage);
    }

    [Fact]
    public async Task A_failed_measurement_is_logged_and_reported_without_throwing()
    {
        var harness = Create(Array.Empty<(string Root, StorageFolderItem[] Items)>());
        harness.Storage.Failure = new UnauthorizedAccessException("denied");

        await harness.Vm.ScanAsync();

        Assert.False(harness.Vm.HasFolders);
        Assert.Contains("could not be measured: denied", harness.Vm.EmptyText);
        Assert.Equal("Storage map measurement failed.", harness.Vm.StatusMessage);
        Assert.Single(harness.Logger.Errors);
    }

    [Fact]
    public void Open_in_explorer_passes_the_full_folder_path()
    {
        var harness = Create(Array.Empty<(string Root, StorageFolderItem[] Items)>());

        harness.Vm.OpenInExplorerCommand.Execute(Folder("Users", Root + @"\Users", 9192));

        Assert.Equal(new[] { Root + @"\Users" }, harness.Launcher.OpenedFolders);
    }

    private static Harness Create(
        (string Root, StorageFolderItem[] Items)[] responses,
        string startPath = Root)
    {
        var storage = new FakeStorage(responses);
        var launcher = new FakeLauncher();
        var logger = new FakeLogger();

        return new Harness(
            new StorageMapViewModel(storage, launcher, logger, startPath),
            storage,
            launcher,
            logger);
    }

    private static StorageFolderItem Folder(string name, string path, long bytes) =>
        new(name, path, bytes, $"{bytes} B", "Other", 1.5);

    private sealed record Harness(
        StorageMapViewModel Vm,
        FakeStorage Storage,
        FakeLauncher Launcher,
        FakeLogger Logger);

    private sealed class FakeStorage((string Root, StorageFolderItem[] Items)[] responses)
        : IStorageIntelligenceService
    {
        public Exception? Failure { get; set; }

        public List<string> Requests { get; } = new();

        public Task<IReadOnlyList<DriveHealthInfo>> GetDrivesHealthAsync(
            CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<DriveHealthInfo>>(Array.Empty<DriveHealthInfo>());

        public Task<DismAnalysisResult> AnalyzeComponentStoreAsync(
            CancellationToken cancellationToken = default) =>
            Task.FromResult(DismAnalysisResult.Failed("not used by the storage map"));

        public Task<IReadOnlyList<StorageFolderItem>> AnalyzeStorageMapAsync(
            string driveRoot,
            int topCount = 10,
            CancellationToken cancellationToken = default)
        {
            Requests.Add(driveRoot);

            if (Failure is not null)
            {
                return Task.FromException<IReadOnlyList<StorageFolderItem>>(Failure);
            }

            foreach ((string root, StorageFolderItem[] items) in responses)
            {
                if (string.Equals(root, driveRoot, StringComparison.OrdinalIgnoreCase))
                {
                    return Task.FromResult<IReadOnlyList<StorageFolderItem>>(items);
                }
            }

            return Task.FromResult<IReadOnlyList<StorageFolderItem>>(Array.Empty<StorageFolderItem>());
        }
    }

    private sealed class FakeLauncher : IToolLauncher
    {
        public List<string> OpenedFolders { get; } = new();

        public void Start(string fileName, string? arguments = null)
        {
        }

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path) => OpenedFolders.Add(path);
    }

    private sealed class FakeLogger : IAppLogger
    {
        public List<string> Errors { get; } = new();

        public string LogFilePath => "test.log";

        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null) => Errors.Add(message);
    }
}
