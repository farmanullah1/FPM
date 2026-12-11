// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Storage;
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
        var group = new DuplicateGroup
        {
            FileSize = 100,
            Paths = [@"C:\Old\a.png", @"C:\KeepHere\a.png", @"C:\New\a.png"],
            KeepPath = @"C:\Old\a.png"
        };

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
                new LargeFile { Path = @"C:\Temp\movie.mp4", Bytes = 500 },
                new LargeFile { Path = @"C:\Temp\setup.exe", Bytes = 300 },
                new LargeFile { Path = @"C:\Temp\protected.iso", Bytes = 200 }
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
        var group = new DuplicateGroup
        {
            FileSize = 250,
            Paths = [@"C:\A\pic.png", @"C:\KeepFolder\pic.png"],
            KeepPath = @"C:\A\pic.png"
        };
        var finder = new FakeDuplicateFinder([group]);
        var removal = new FakeDuplicateRemoval();
        var vm = CreateVm(duplicates: finder, removal: removal);

        vm.OpenTab(FilesTab.Duplicates);
        await vm.ScanDuplicatesAsync();

        Assert.Single(vm.DuplicateGroups);
        Assert.True(vm.DuplicateGroups[0].HasThumbnail);
        Assert.Contains("2 copies", vm.DuplicateGroups[0].GroupTotalText);
        Assert.Contains("each", vm.DuplicateGroups[0].GroupTotalText);

        vm.PreferredKeepFolder = @"C:\KeepFolder";
        vm.SelectedKeepRule = DuplicateKeepRule.InFolder;
        Assert.Equal(@"C:\KeepFolder\pic.png", vm.DuplicateGroups[0].KeepPath);

        vm.DuplicateGroups[0].IsSelected = true;
        vm.ReviewRecycleCommand.Execute(null);
        await vm.ConfirmRecycleCommand.ExecuteAsync(null);

        Assert.Single(removal.Calls);
        Assert.Equal(@"C:\KeepFolder\pic.png", removal.Calls[0].KeepPath);
    }

    [Fact]
    public async Task LargeFiles_RealScan_AppliesThresholdAndSortsByRealMetadata()
    {
        using var folder = new TempFolder();
        string alpha = folder.CreateFile("alpha.bin", 5_000, DateTime.UtcNow.AddHours(-3));
        string zulu = folder.CreateFile("zulu.bin", 9_000, DateTime.UtcNow.AddHours(-1));
        string middle = folder.CreateFile(Path.Combine("sub", "middle.bin"), 7_000, DateTime.UtcNow.AddHours(-2));
        folder.CreateFile("below-threshold.bin", 2_048, DateTime.UtcNow);

        var storage = new StorageService(new StorageAnalyzer(), new FakeStorageSense());
        var vm = CreateVm(storage: storage);
        vm.OpenTab(FilesTab.LargeFiles);
        vm.ScanPath = folder.Root;
        vm.LargeFileThresholdBytes = 4_096;

        await vm.ScanLargeFilesAsync();

        Assert.Equal(
            new[] { "zulu.bin", "middle.bin", "alpha.bin" },
            vm.VisibleLargeFiles.Select(file => file.Name));
        Assert.DoesNotContain(vm.VisibleLargeFiles, file => file.Name == "below-threshold.bin");
        Assert.Equal(new FileInfo(zulu).Length, vm.VisibleLargeFiles[0].SizeBytes);
        Assert.Equal(
            File.GetLastWriteTimeUtc(zulu).ToLocalTime().ToString("yyyy-MM-dd HH:mm"),
            vm.VisibleLargeFiles[0].ModifiedText);
        Assert.Contains(folder.Root, vm.VisibleLargeFiles[0].LocationText, StringComparison.OrdinalIgnoreCase);
        Assert.Contains("modified", vm.VisibleLargeFiles[0].DetailText, StringComparison.OrdinalIgnoreCase);

        vm.SelectedLargeSort = LargeFileSort.Name;
        Assert.Equal(
            new[] { "alpha.bin", "middle.bin", "zulu.bin" },
            vm.VisibleLargeFiles.Select(file => file.Name));

        vm.SelectedLargeSort = LargeFileSort.Modified;
        Assert.Equal(
            new[] { "zulu.bin", "middle.bin", "alpha.bin" },
            vm.VisibleLargeFiles.Select(file => file.Name));

        vm.SelectedLargeSort = LargeFileSort.Location;
        Assert.Equal(
            new[] { "zulu.bin", "alpha.bin", "middle.bin" },
            vm.VisibleLargeFiles.Select(file => file.Name));

        Assert.True(File.Exists(alpha));
        Assert.True(File.Exists(middle));
    }

    [Fact]
    public async Task Downloads_UsesRealSizeAndDateMetadata_NewestFirst()
    {
        using var folder = new TempFolder();
        folder.CreateFile("older.txt", 10, DateTime.UtcNow.AddHours(-2));
        string newer = folder.CreateFile("newer.bin", 30, DateTime.UtcNow.AddHours(-1));

        var vm = CreateVm();
        vm.SetDownloadsFolderForTest(folder.Root);
        vm.OpenTab(FilesTab.Downloads);

        await vm.ScanDownloadsAsync();

        Assert.Equal(2, vm.VisibleDownloads.Count);
        Assert.Equal("newer.bin", vm.VisibleDownloads[0].Name);
        Assert.Equal(30, vm.VisibleDownloads[0].SizeBytes);
        Assert.Equal(
            File.GetLastWriteTimeUtc(newer).ToLocalTime().ToString("yyyy-MM-dd HH:mm"),
            vm.VisibleDownloads[0].ModifiedText);
        Assert.Contains("Modified", vm.VisibleDownloads[0].DetailText);
    }

    [Fact]
    public async Task DuplicateFinder_GroupsRealIdenticalFiles_AndKeepsTheOldestCopy()
    {
        using var folder = new TempFolder();
        string same = new('x', 80);
        string keep = folder.CreateFile("a.txt", 80, DateTime.UtcNow.AddHours(-2), same);
        folder.CreateFile(Path.Combine("sub", "b.txt"), 80, DateTime.UtcNow.AddHours(-1), same);
        folder.CreateFile("same-size-different-bytes.txt", 80, DateTime.UtcNow, new string('y', 80));
        folder.CreateFile("different-size.txt", 81, DateTime.UtcNow, new string('x', 81));

        IReadOnlyList<DuplicateGroup> groups = await new DuplicateFinderService()
            .FindDuplicatesAsync(folder.Root, minimumFileSizeBytes: 1);

        DuplicateGroup group = Assert.Single(groups);
        Assert.Equal(2, group.Paths.Count);
        Assert.Equal(keep, group.KeepPath);
        Assert.Equal(80, group.WasteBytes);
        Assert.Equal(group.WasteBytes, group.FileSize * (group.Paths.Count - 1));
        Assert.Contains("2 copies", group.CountText);

        var row = new DuplicateGroupItemViewModel(group, () => { });
        Assert.Contains("2 copies", row.GroupTotalText);
        Assert.Contains("each", row.GroupTotalText);
    }

    private static FilesPageViewModel CreateVm(
        IStorageService? storage = null,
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

    private sealed class FakeStorageSense : IStorageSenseService
    {
        public bool GetEnabled() => false;
        public void SetEnabled(bool enabled) { }
    }

    private sealed class FakeDuplicateFinder(IReadOnlyList<DuplicateGroup> groups) : IDuplicateFinderService
    {
        public Task<IReadOnlyList<DuplicateGroup>> FindDuplicatesAsync(
            string root,
            long minimumFileSizeBytes = 1024 * 1024,
            CancellationToken cancellationToken = default) => Task.FromResult(groups);
    }

    private sealed class FakeDuplicateRemoval : IDuplicateRemovalService
    {
        public List<(DuplicateGroup Group, string KeepPath)> Calls { get; } = [];
        public Task<DuplicateRemovalResult> MoveExtrasToRecycleBinAsync(DuplicateGroup group, string keepPath, CancellationToken cancellationToken = default)
        {
            Calls.Add((group, keepPath));
            return Task.FromResult(new DuplicateRemovalResult(group.Paths.Count - 1, group.WasteBytes, 0, []));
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
        public string FilePath => string.Empty;
        public IReadOnlyList<string> GetEntries() => _paths.ToList();
        public bool IsWhitelisted(string path) => _paths.Contains(path);
        public void Reload() { }
        public void Add(string path) => _paths.Add(path);
        public bool Remove(string path) => _paths.Remove(path);
    }

    private sealed class FakeSettingsService : ISettingsService
    {
        public AppSettings Current { get; } = new();
        public bool IsFirstRun => false;
        public void Save() { }
    }

    private sealed class FakeToolLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null) { }
        public void OpenUri(string uri) { }
        public void OpenFolder(string path) { }
    }

    private sealed class TempFolder : IDisposable
    {
        public TempFolder()
        {
            Root = Path.Combine(Path.GetTempPath(), "fpm-files-real-" + Guid.NewGuid().ToString("N"));
            Directory.CreateDirectory(Root);
        }

        public string Root { get; }

        public string CreateFile(string relativePath, int bytes, DateTime? lastWriteUtc = null, string? content = null)
        {
            string path = Path.Combine(Root, relativePath);
            string? directory = Path.GetDirectoryName(path);
            if (!string.IsNullOrEmpty(directory))
            {
                Directory.CreateDirectory(directory);
            }

            if (content is null)
            {
                File.WriteAllBytes(path, new byte[bytes]);
            }
            else
            {
                File.WriteAllText(path, content);
            }

            if (lastWriteUtc is { } stamp)
            {
                File.SetLastWriteTimeUtc(path, stamp);
            }

            return path;
        }

        public void Dispose()
        {
            try
            {
                Directory.Delete(Root, recursive: true);
            }
            catch
            {
                // Best effort for a test folder.
            }
        }
    }
}
