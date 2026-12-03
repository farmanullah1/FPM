using System.IO;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class FilesPageViewModelTests
{
    [Fact]
    public void Classifier_IdentifiesLargeFileCategories_AndInstallers()
    {
        Assert.Equal(LargeFileCategory.Video, FilesClassifier.ClassifyLargeFile(@"C:\v\clip.mp4"));
        Assert.Equal(LargeFileCategory.Archive, FilesClassifier.ClassifyLargeFile(@"C:\a\pack.7z"));
        Assert.Equal(LargeFileCategory.Installer, FilesClassifier.ClassifyLargeFile(@"C:\i\setup.msi"));
        Assert.Equal(LargeFileCategory.DiskImage, FilesClassifier.ClassifyLargeFile(@"C:\d\win.iso"));
        Assert.Equal(LargeFileCategory.Other, FilesClassifier.ClassifyLargeFile(@"C:\o\data.bin"));

        Assert.True(FilesClassifier.IsInstaller(@"C:\Downloads\app.exe"));
        Assert.False(FilesClassifier.IsInstaller(@"C:\Downloads\notes.txt"));
        Assert.True(FilesClassifier.IsImageFile(@"C:\Pics\photo.png"));
    }

    [Fact]
    public void Classifier_DetectsExtractedSiblingDirectory()
    {
        bool Exists(string dir) => string.Equals(dir, @"C:\Downloads\bundle", StringComparison.OrdinalIgnoreCase);
        Assert.True(FilesClassifier.HasExtractedSibling(@"C:\Downloads\bundle.zip", Exists));
        Assert.False(FilesClassifier.HasExtractedSibling(@"C:\Downloads\other.zip", Exists));
        Assert.False(FilesClassifier.HasExtractedSibling(@"C:\Downloads\bundle.exe", Exists));
    }

    [Fact]
    public void SelectKeepPath_SupportsOldest_Newest_AndInFolder()
    {
        var group = new DuplicateGroup(
            "abc",
            100,
            new[] { @"C:\Old\a.png", @"C:\KeepHere\a.png", @"C:\New\a.png" },
            @"C:\Old\a.png");

        DateTime Stamp(string path) => path switch
        {
            @"C:\Old\a.png" => new DateTime(2024, 1, 1, 0, 0, 0, DateTimeKind.Utc),
            @"C:\KeepHere\a.png" => new DateTime(2025, 1, 1, 0, 0, 0, DateTimeKind.Utc),
            _ => new DateTime(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc)
        };

        Assert.Equal(@"C:\Old\a.png", FilesClassifier.SelectKeepPath(group, DuplicateKeepRule.Oldest, null, Stamp));
        Assert.Equal(@"C:\New\a.png", FilesClassifier.SelectKeepPath(group, DuplicateKeepRule.Newest, null, Stamp));
        Assert.Equal(@"C:\KeepHere\a.png", FilesClassifier.SelectKeepPath(group, DuplicateKeepRule.InFolder, @"C:\KeepHere", Stamp));
        Assert.Equal(@"C:\Old\a.png", FilesClassifier.SelectKeepPath(group, DuplicateKeepRule.InFolder, @"C:\Missing", Stamp));
    }

    [Fact]
    public async Task LargeFiles_FiltersByCategory_SumsSelection_AndRecyclesNonWhitelistedOnly()
    {
        var storage = new FakeStorageService
        {
            LargeFiles =
            [
                new LargeFile(@"C:\Temp\movie.mp4", 500),
                new LargeFile(@"C:\Temp\setup.exe", 300),
                new LargeFile(@"C:\Temp\protected.iso", 200)
            ]
        };
        var recycler = new FakeFileRecycler();
        var whitelist = new FakeWhitelist(@"C:\Temp\protected.iso");
        var vm = CreateVm(storage: storage, recycler: recycler, whitelist: whitelist);

        vm.OpenTab(FilesTab.LargeFiles);
        await vm.ScanLargeFilesAsync();

        Assert.Equal(3, vm.VisibleLargeFiles.Count);

        vm.SelectedLargeCategory = LargeFileCategory.Video;
        Assert.Single(vm.VisibleLargeFiles);
        Assert.Equal("movie.mp4", vm.VisibleLargeFiles[0].Name);

        vm.SelectedLargeCategory = LargeFileCategory.All;
        vm.VisibleLargeFiles[0].IsSelected = true;
        vm.VisibleLargeFiles[2].IsSelected = true;
        Assert.Equal(2, vm.SelectedCount);
        Assert.Equal(700, vm.SelectedBytes);

        vm.ReviewRecycleCommand.Execute(null);
        Assert.True(vm.IsReviewOpen);
        await vm.ConfirmRecycleCommand.ExecuteAsync(null);

        Assert.Single(recycler.RecycledPaths);
        Assert.Equal(@"C:\Temp\movie.mp4", recycler.RecycledPaths[0]);
        Assert.Equal(0, vm.SelectedCount);
    }

    [Fact]
    public async Task Downloads_FiltersByAgeInstallerAndExtractedSibling()
    {
        string tempDir = Path.Combine(Path.GetTempPath(), "fpm-files-test-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(tempDir);
        try
        {
            string installer = Path.Combine(tempDir, "tool.exe");
            string archive = Path.Combine(tempDir, "pack.zip");
            string extractedDir = Path.Combine(tempDir, "pack");
            string oldNote = Path.Combine(tempDir, "old.txt");

            File.WriteAllBytes(installer, new byte[10]);
            File.WriteAllBytes(archive, new byte[20]);
            Directory.CreateDirectory(extractedDir);
            File.WriteAllBytes(oldNote, new byte[30]);
            File.SetLastWriteTimeUtc(oldNote, DateTime.UtcNow.AddDays(-120));

            var vm = CreateVm();
            vm.SetDownloadsFolderForTest(tempDir);
            vm.OpenTab(FilesTab.Downloads);
            await vm.ScanDownloadsAsync();

            Assert.Equal(3, vm.VisibleDownloads.Count);

            vm.SelectedDownloadsFilter = DownloadsFilter.Installers;
            Assert.Single(vm.VisibleDownloads);
            Assert.Equal("tool.exe", vm.VisibleDownloads[0].Name);

            vm.SelectedDownloadsFilter = DownloadsFilter.ExtractedArchives;
            Assert.Single(vm.VisibleDownloads);
            Assert.Equal("pack.zip", vm.VisibleDownloads[0].Name);

            vm.SelectedDownloadsFilter = DownloadsFilter.OlderThan90Days;
            Assert.Single(vm.VisibleDownloads);
            Assert.Equal("old.txt", vm.VisibleDownloads[0].Name);
        }
        finally
        {
            if (Directory.Exists(tempDir))
            {
                Directory.Delete(tempDir, recursive: true);
            }
        }
    }

    [Fact]
    public async Task Duplicates_UsesSelectedKeepRule_AndPassesKeepPathToRemovalService()
    {
        var group = new DuplicateGroup(
            "hash1",
            250,
            new[] { @"C:\A\pic.png", @"C:\KeepFolder\pic.png" },
            @"C:\A\pic.png");
        var finder = new FakeDuplicateFinder([group]);
        var removal = new FakeDuplicateRemoval();
        var vm = CreateVm(duplicates: finder, removal: removal);

        vm.OpenTab(FilesTab.Duplicates);
        await vm.ScanDuplicatesAsync();

        Assert.Single(vm.DuplicateGroups);
        Assert.True(vm.DuplicateGroups[0].HasThumbnail);

        vm.PreferredKeepFolder = @"C:\KeepFolder";
        vm.SelectedKeepRule = DuplicateKeepRule.InFolder;
        Assert.Equal(@"C:\KeepFolder\pic.png", vm.DuplicateGroups[0].KeepPath);

        vm.DuplicateGroups[0].IsSelected = true;
        vm.ReviewRecycleCommand.Execute(null);
        await vm.ConfirmRecycleCommand.ExecuteAsync(null);

        Assert.Single(removal.Calls);
        Assert.Equal(@"C:\KeepFolder\pic.png", removal.Calls[0].KeepPath);
    }

    private static FilesPageViewModel CreateVm(
        FakeStorageService? storage = null,
        FakeDuplicateFinder? duplicates = null,
        FakeDuplicateRemoval? removal = null,
        FakeFileRecycler? recycler = null,
        FakeWhitelist? whitelist = null)
    {
        return new FilesPageViewModel(
            storage ?? new FakeStorageService(),
            duplicates ?? new FakeDuplicateFinder([]),
            removal ?? new FakeDuplicateRemoval(),
            recycler ?? new FakeFileRecycler(),
            whitelist ?? new FakeWhitelist(),
            new FakeSettingsService(),
            new FakeToolLauncher(),
            new TestLogger());
    }

    private sealed class FakeStorageService : IStorageService
    {
        public IReadOnlyList<LargeFile> LargeFiles { get; init; } = [];
        public Task<IReadOnlyList<DriveSpace>> GetDrivesAsync(CancellationToken cancellationToken = default) => Task.FromResult<IReadOnlyList<DriveSpace>>([]);
        public Task<IReadOnlyList<LargeFile>> FindLargeFilesAsync(string path, long minSizeBytes, CancellationToken cancellationToken = default) => Task.FromResult(LargeFiles);
        public bool GetStorageSenseEnabled() => false;
        public OperationResult SetStorageSenseEnabled(bool enabled) => OperationResult.Ok("ok");
    }

    private sealed class FakeDuplicateFinder(IReadOnlyList<DuplicateGroup> groups) : IDuplicateFinderService
    {
        public Task<IReadOnlyList<DuplicateGroup>> FindDuplicatesAsync(string rootPath, CancellationToken cancellationToken = default) => Task.FromResult(groups);
    }

    private sealed class FakeDuplicateRemoval : IDuplicateRemovalService
    {
        public List<(DuplicateGroup Group, string KeepPath)> Calls { get; } = [];
        public Task<DuplicateRemovalResult> MoveExtrasToRecycleBinAsync(DuplicateGroup group, string keepPath, CancellationToken cancellationToken = default)
        {
            Calls.Add((group, keepPath));
            return Task.FromResult(new DuplicateRemovalResult(group.Paths.Count - 1, 0, group.WasteBytes, []));
        }
    }

    private sealed class FakeFileRecycler : IFileRecycler
    {
        public List<string> RecycledPaths { get; } = [];
        public OperationResult Recycle(string path)
        {
            RecycledPaths.Add(path);
            return OperationResult.Ok("Recycled");
        }
    }

    private sealed class FakeWhitelist(params string[] paths) : IWhitelistService
    {
        private readonly HashSet<string> _paths = new(paths, StringComparer.OrdinalIgnoreCase);
        public IReadOnlyList<string> Paths => _paths.ToList();
        public bool IsWhitelisted(string path) => _paths.Contains(path);
        public void Add(string path) => _paths.Add(path);
        public void Remove(string path) => _paths.Remove(path);
    }

    private sealed class FakeSettingsService : ISettingsService
    {
        public AppSettings Current { get; } = new();
        public string SettingsFilePath => string.Empty;
        public void Save() { }
        public OperationResult ExportTo(string destinationPath) => OperationResult.Ok("ok");
        public OperationResult ImportFrom(string sourcePath) => OperationResult.Ok("ok");
        public void ResetToDefaults() { }
    }

    private sealed class FakeToolLauncher : IToolLauncher
    {
        public OperationResult Launch(string command, string? arguments = null) => OperationResult.Ok("ok");
        public OperationResult OpenFolder(string path) => OperationResult.Ok("ok");
    }
}
