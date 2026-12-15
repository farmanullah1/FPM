// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class ProtectionViewModelPopupTests
{
    private sealed class FakePopupMonitor : IPopupMonitorService
    {
        public PopupSourceInfo Source { get; set; } =
            new("notepad", "Untitled - Notepad", 42, 1, IsAllowed: true, SeenCount: 2);

        public List<(string ProcessName, bool Allowed)> Calls { get; } = new();

        public List<string> Allowed { get; } = new();

        public int HistoryClears { get; private set; }

        public Task<IReadOnlyList<PopupSourceInfo>> ScanAsync(CancellationToken cancellationToken = default)
            => Task.FromResult<IReadOnlyList<PopupSourceInfo>>(new[] { Source });

        public Task<bool> IsAllowedAsync(string processName)
            => Task.FromResult(Source.IsAllowed);

        public Task SetAllowedAsync(string processName, bool allowed)
        {
            Calls.Add((processName, allowed));
            Source = Source with { IsAllowed = allowed };

            if (allowed)
            {
                if (!Allowed.Contains(processName, StringComparer.OrdinalIgnoreCase))
                {
                    Allowed.Add(processName);
                }
            }
            else
            {
                Allowed.RemoveAll(name => string.Equals(name, processName, StringComparison.OrdinalIgnoreCase));
            }

            return Task.CompletedTask;
        }

        public Task<IReadOnlyList<string>> GetAllowedAsync()
            => Task.FromResult<IReadOnlyList<string>>(
                Allowed.OrderBy(name => name, StringComparer.OrdinalIgnoreCase).ToList());

        public Task ClearHistoryAsync()
        {
            HistoryClears++;
            return Task.CompletedTask;
        }
    }

    private sealed class FakeProtectionService : IProtectionService
    {
        public bool DefenderOk { get; init; } = true;
        public bool UpdatesOk { get; init; } = true;

        public DefenderStatus GetDefenderStatus() => new()
        {
            RealTimeEnabled = DefenderOk,
            AntivirusEnabled = DefenderOk,
            StatusText = DefenderOk ? "Real-time protection on" : "Real-time protection off",
        };

        public UpdateStatus GetUpdateStatus() => new()
        {
            UpdateServiceRunning = UpdatesOk,
            PendingReboot = false,
            StatusText = UpdatesOk ? "Windows Update healthy" : "Update service stopped",
        };
    }

    private sealed class FakeRepairService : ISystemRepairService
    {
        public OperationResult OpenNotificationSettings() => OperationResult.Ok("opened");

        public OperationResult OpenDefaultAppsSettings() => OperationResult.Ok("opened");

        public OperationResult OpenWindowsUpdateSettings() => OperationResult.Ok("opened");

        public OperationResult OpenAppsFeatures() => OperationResult.Ok("opened");

        public OperationResult RestartExplorer() => OperationResult.Ok("restarted");
    }

    private sealed class FakeBrowserService : IDefaultBrowserService
    {
        public DefaultBrowserSetting GetDefaultBrowser() => new();

        public OperationResult OpenDefaultAppsSettings() => OperationResult.Ok("opened");
    }

    private sealed class FakeSettingsService : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public int SaveCount { get; private set; }

        public void Save() => SaveCount++;
    }

    private sealed class FakeNetworkDiagnostics : INetworkDiagnosticsService
    {
        public int StartCalls { get; private set; }
        public int CancelCalls { get; private set; }

        public Task<NetworkDiagnosticsSummary> RunDiagnosticsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(new NetworkDiagnosticsSummary(
                new NetworkAdapterDetails("Ethernet", "Test adapter", "192.0.2.10", "192.0.2.1", "192.0.2.53", "1 Gbps", true),
                Array.Empty<PingResultItem>(),
                true,
                "Test network"));

        public Task<OperationResult> FlushDnsCacheAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("DNS flushed"));

        public Task<OperationResult> StartQuickVirusScanAsync(CancellationToken cancellationToken = default)
        {
            StartCalls++;
            return Task.FromResult(OperationResult.Ok("Quick scan initiated"));
        }

        public Task<OperationResult> CancelQuickVirusScanAsync(CancellationToken cancellationToken = default)
        {
            CancelCalls++;
            return Task.FromResult(OperationResult.Ok("Quick scan cancelled"));
        }
    }

    [Fact]
    public void SpeedTestEndpoint_persists_edits_and_reloads_them()
    {
        var settings = new FakeSettingsService();
        settings.Current.SpeedTestEndpoint = "https://example.com/custom.bin";

        var vm = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            settings: settings);

        Assert.Equal("https://example.com/custom.bin", vm.SpeedTestEndpoint);

        vm.SpeedTestEndpoint = "https://example.org/other.bin";

        Assert.Equal("https://example.org/other.bin", settings.Current.SpeedTestEndpoint);
        Assert.Equal(1, settings.SaveCount);

        var relaunched = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            settings: settings);

        Assert.Equal("https://example.org/other.bin", relaunched.SpeedTestEndpoint);
    }

    [Fact]
    public async Task TogglePopupAllowCommand_revokes_an_allowed_app()
    {
        var popups = new FakePopupMonitor();
        var vm = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            popups: popups);

        await vm.TogglePopupAllowCommand.ExecuteAsync(popups.Source);

        (string ProcessName, bool Allowed) call = Assert.Single(popups.Calls);
        Assert.Equal("notepad", call.ProcessName);
        Assert.False(call.Allowed);
        Assert.False(popups.Source.IsAllowed);
    }

    [Fact]
    public async Task Allowed_apps_are_listed_separately_and_can_be_revoked_separately()
    {
        var popups = new FakePopupMonitor();
        popups.Allowed.Add("notepad");
        popups.Allowed.Add("acrobat");

        var vm = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            popups: popups);

        await vm.LoadAsync();

        Assert.True(vm.HasAllowedPopups);
        Assert.Equal(new[] { "acrobat", "notepad" }, vm.AllowedPopups);
        Assert.Empty(vm.PopupSources);

        await vm.RevokePopupAllowCommand.ExecuteAsync("notepad");

        Assert.Equal(new[] { "acrobat" }, popups.Allowed);
        Assert.Equal(new[] { "acrobat" }, vm.AllowedPopups);
        Assert.True(vm.HasAllowedPopups);
        Assert.Contains("removed from the allow list", vm.PopupSummary);

        await vm.RevokePopupAllowCommand.ExecuteAsync("acrobat");

        Assert.Empty(vm.AllowedPopups);
        Assert.False(vm.HasAllowedPopups);
    }

    [Fact]
    public async Task ClearPopupHistoryCommand_clears_local_counts_and_scan_results()
    {
        var popups = new FakePopupMonitor();
        var vm = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            popups: popups);

        await vm.ScanPopupsCommand.ExecuteAsync(null);
        Assert.True(vm.HasPopupResults);
        Assert.Single(vm.PopupSources);

        await vm.ClearPopupHistoryCommand.ExecuteAsync(null);

        Assert.Equal(1, popups.HistoryClears);
        Assert.False(vm.HasPopupResults);
        Assert.Empty(vm.PopupSources);
        Assert.Contains("sighting history cleared", vm.PopupSummary, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public async Task Protection_banner_names_the_real_attention_item()
    {
        var vm = new ProtectionViewModel(
            new FakeProtectionService { DefenderOk = true, UpdatesOk = false },
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger());

        await vm.LoadAsync();

        Assert.False(vm.BannerHealthy);
        Assert.Equal("1 item needs attention", vm.BannerTitle);
        Assert.Contains("Windows Update", vm.BannerDetail);
        Assert.Equal("Fix Windows Update", vm.BannerActionText);
    }

    [Fact]
    public async Task Quick_scan_dispatch_and_cancel_are_reported_in_history()
    {
        var network = new FakeNetworkDiagnostics();
        var vm = new ProtectionViewModel(
            new FakeProtectionService(),
            new FakeRepairService(),
            new FakeBrowserService(),
            new TestLogger(),
            networkDiag: network);

        await vm.StartQuickScanCommand.ExecuteAsync(null);
        Assert.Equal(1, network.StartCalls);
        Assert.False(vm.IsQuickScanRunning);
        Assert.Single(vm.QuickScanHistory);

        vm.IsQuickScanRunning = true;
        await vm.CancelQuickScanCommand.ExecuteAsync(null);
        Assert.Equal(1, network.CancelCalls);
        Assert.False(vm.IsQuickScanRunning);
        Assert.Equal(2, vm.QuickScanHistory.Count);
    }
}
