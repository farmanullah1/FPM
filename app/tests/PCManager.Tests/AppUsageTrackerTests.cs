// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Services;
using PCManager.Services.Abstractions;
using PCManager.Services.Startup;
using PCManager.Services.Toolbox;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class AppUsageTrackerTests : IDisposable
{
    private readonly string _tempDir;

    public AppUsageTrackerTests()
    {
        _tempDir = Path.Combine(Path.GetTempPath(), "fpm-usage-test-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(_tempDir);
    }

    public void Dispose()
    {
        try
        {
            if (Directory.Exists(_tempDir))
            {
                Directory.Delete(_tempDir, recursive: true);
            }
        }
        catch
        {
            // Best-effort cleanup.
        }
    }

    [Fact]
    public void LocalAppUsageTracker_PersistsObservedApps_AndNeverInventsUnseenDates()
    {
        string filePath = Path.Combine(_tempDir, "app-usage.json");
        var codeApp = new InstalledApp
        {
            Name = "Visual Studio Code",
            InstallLocation = @"C:\Apps\VSCode",
            DisplayIcon = @"C:\Apps\VSCode\Code.exe,0"
        };
        var unusedApp = new InstalledApp
        {
            Name = "RarelyOpenedTool",
            InstallLocation = @"C:\Apps\Rare",
            DisplayIcon = @"C:\Apps\Rare\rare.exe"
        };

        DateTime now = new(2026, 12, 9, 12, 0, 0, DateTimeKind.Utc);
        var tracker = new LocalAppUsageTracker(filePath);
        tracker.RecordObservedRunning([codeApp, unusedApp], ["Code"], now);

        var reloaded = new LocalAppUsageTracker(filePath);
        Assert.Equal(now, reloaded.GetLastUsed(codeApp));
        Assert.Null(reloaded.GetLastUsed(unusedApp));

        Assert.False(reloaded.IsRarelyUsed(codeApp, now.AddDays(5), out _));
        Assert.False(reloaded.IsRarelyUsed(unusedApp, now.AddDays(5), out string earlyReason));
        Assert.Contains("Not observed yet", earlyReason);

        Assert.True(reloaded.IsRarelyUsed(codeApp, now.AddDays(31), out string staleReason));
        Assert.Contains("31 day(s) ago", staleReason);
    }

    [Fact]
    public async Task DeepUninstallViewModel_UsesTracker_ForLastUsedSortAndRarelyUsedFilter()
    {
        string filePath = Path.Combine(_tempDir, "vm-usage.json");
        var tracker = new LocalAppUsageTracker(filePath);

        var activeApp = new InstalledApp
        {
            Name = "ActiveEditor",
            InstallLocation = @"C:\Apps\Active",
            DisplayIcon = @"C:\Apps\Active\editor.exe",
            SizeBytes = 100
        };
        var staleApp = new InstalledApp
        {
            Name = "OldTool",
            InstallLocation = @"C:\Apps\Old",
            DisplayIcon = @"C:\Apps\Old\oldtool.exe",
            SizeBytes = 500
        };

        // Record OldTool 40 days ago, then ActiveEditor will be observed now via IProcessService.
        tracker.RecordObservedRunning([staleApp], ["oldtool"], DateTime.UtcNow.AddDays(-40));

        var vm = new DeepUninstallViewModel(
            new FakeInstalledAppService([staleApp, activeApp]),
            new FakeAppxPackageService(),
            new FakeProcessService([new ProcessInfo { ProcessId = 10, Name = "editor", IsSystem = false }]),
            new FakeAppSignatureService(),
            new FakeConfirmationService(),
            new FakeToolLauncher(),
            new FakeAppLogger(),
            usageTracker: tracker);

        Assert.True(vm.HasUsageData);
        await vm.LoadAsync();

        vm.SelectedSort = "Last used";
        Assert.Equal(2, vm.VisibleApps.Count);
        Assert.Equal("ActiveEditor", vm.VisibleApps[0].Name);
        Assert.False(vm.VisibleApps[0].IsRarelyUsed);
        Assert.True(vm.VisibleApps[1].IsRarelyUsed);

        vm.RarelyUsedOnly = true;
        Assert.Single(vm.VisibleApps);
        Assert.Equal("OldTool", vm.VisibleApps[0].Name);
    }

    private sealed class FakeInstalledAppService(IReadOnlyList<InstalledApp> apps) : IInstalledAppService
    {
        public Task<IReadOnlyList<InstalledApp>> GetInstalledAppsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(apps);

        public Task<OperationResult> UninstallAsync(InstalledApp app, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("OK"));
    }

    private sealed class FakeAppxPackageService : IAppxPackageService
    {
        public Task<IReadOnlyList<AppxPackage>> GetPackagesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<AppxPackage>>(Array.Empty<AppxPackage>());

        public Task<OperationResult> UninstallAsync(AppxPackage package, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("OK"));
    }

    private sealed class FakeProcessService(IReadOnlyList<ProcessInfo> processes) : IProcessService
    {
        public Task<IReadOnlyList<ProcessInfo>> GetProcessesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(processes);

        public Task<OperationResult> EndProcessAsync(int processId, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("OK"));

        public Task<IReadOnlyList<StartupApp>> GetStartupAppsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<StartupApp>>(Array.Empty<StartupApp>());

        public Task<OperationResult> SetStartupAppEnabledAsync(StartupApp app, bool enabled, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("OK"));
    }

    private sealed class FakeAppSignatureService : IAppSignatureService
    {
        public string Inspect(string? executableOrIconPath) => "Unsigned";
    }

    private sealed class FakeConfirmationService : IUserConfirmationService
    {
        public bool Confirm(string title, string message) => true;
        public bool Confirm(string title, string message, bool isDestructive) => true;
    }

    private sealed class FakeToolLauncher : IToolLauncher
    {
        public void OpenFolder(string path) { }
        public void OpenUri(string uri) { }
        public void Start(string fileName, string? arguments = null) { }
    }

    private sealed class FakeAppLogger : IAppLogger
    {
        public string LogFilePath => string.Empty;
        public void Info(string message) { }
        public void Warn(string message) { }
        public void Error(string message, Exception? ex = null) { }
    }
}
