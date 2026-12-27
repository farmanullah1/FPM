// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Network;
using PCManager.Services.Protection;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-06: emits the Protection page pure logic vectors from the C# oracle
/// (`HostsBlockService.TryParseDomains`, `NetworkSpeedTestService.TryValidateEndpoint`,
/// `ProtectionViewModel` banner, quick scan and popup monitor presentation) and fails on a
/// mismatch.
/// </summary>
public sealed class ProtectionGoldenVectorExporterTests
{
    private sealed class FakeProtectionService(DefenderStatus defender, UpdateStatus update)
        : IProtectionService
    {
        public DefenderStatus GetDefenderStatus() => defender;
        public UpdateStatus GetUpdateStatus() => update;
    }

    private sealed class FakeRepairService : ISystemRepairService
    {
        public OperationResult OpenNotificationSettings() => OperationResult.Ok("notifications");
        public OperationResult OpenDefaultAppsSettings() => OperationResult.Ok("default apps");
        public OperationResult OpenWindowsUpdateSettings() => OperationResult.Ok("windows update");
        public OperationResult OpenAppsFeatures() => OperationResult.Ok("apps features");
        public OperationResult RestartExplorer() => OperationResult.Ok("restarted");
    }

    private sealed class FakeBrowserService : IDefaultBrowserService
    {
        public string Name { get; init; } = "Microsoft Edge";
        public DefaultBrowserSetting GetDefaultBrowser() => new() { Name = Name };
        public OperationResult OpenDefaultAppsSettings() => OperationResult.Ok("opened");
    }

    private sealed class FakeNetwork : INetworkDiagnosticsService
    {
        public int StartCalls { get; private set; }
        public int CancelCalls { get; private set; }
        public string StartMessage { get; init; } =
            "Windows Defender Quick Scan has been initiated in the background.";
        public string CancelMessage { get; init; } =
            "Windows Defender scan cancellation was requested.";

        public Task<NetworkDiagnosticsSummary> RunDiagnosticsAsync(CancellationToken cancellationToken = default)
            => Task.FromResult(new NetworkDiagnosticsSummary(null, Array.Empty<PingResultItem>(), false, "Test network"));

        public Task<OperationResult> FlushDnsCacheAsync(CancellationToken cancellationToken = default)
            => Task.FromResult(OperationResult.Ok("DNS flushed"));

        public Task<OperationResult> StartQuickVirusScanAsync(CancellationToken cancellationToken = default)
        {
            StartCalls++;
            return Task.FromResult(OperationResult.Ok(StartMessage));
        }

        public Task<OperationResult> CancelQuickVirusScanAsync(CancellationToken cancellationToken = default)
        {
            CancelCalls++;
            return Task.FromResult(OperationResult.Ok(CancelMessage));
        }
    }

    private sealed class FakePopups : IPopupMonitorService
    {
        public List<PopupSourceInfo> Sources { get; set; } = new()
        {
            new("notepad", "Untitled - Notepad", 42, 2, IsAllowed: false, SeenCount: 1),
            new("chrome", "Example - Chrome", 43, 1, IsAllowed: false, SeenCount: 2)
        };

        public List<string> Allowed { get; } = new() { "acrobat" };
        public int HistoryClears { get; private set; }

        public Task<IReadOnlyList<PopupSourceInfo>> ScanAsync(CancellationToken cancellationToken = default)
            => Task.FromResult<IReadOnlyList<PopupSourceInfo>>(Sources
                .Select(source => source with
                {
                    IsAllowed = Allowed.Contains(source.ProcessName, StringComparer.OrdinalIgnoreCase)
                })
                .ToList());

        public Task<bool> IsAllowedAsync(string processName)
            => Task.FromResult(Allowed.Contains(processName, StringComparer.OrdinalIgnoreCase));

        public Task SetAllowedAsync(string processName, bool allowed)
        {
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

    private static ProtectionViewModel Vm(
        DefenderStatus defender,
        UpdateStatus update,
        INetworkDiagnosticsService? network = null,
        IPopupMonitorService? popups = null,
        string browserName = "Microsoft Edge")
        => new(
            new FakeProtectionService(defender, update),
            new FakeRepairService(),
            new FakeBrowserService { Name = browserName },
            new TestLogger(),
            networkDiag: network,
            popups: popups);

    private static readonly DefenderStatus DefenderHealthy = new()
    {
        RealTimeEnabled = true,
        AntivirusEnabled = true,
        SignatureVersion = "1.415.232.0",
        StatusText = "Real-time protection is on and definitions are current."
    };

    private static readonly DefenderStatus DefenderOff = new()
    {
        RealTimeEnabled = false,
        AntivirusEnabled = true,
        SignatureVersion = "Up to date",
        StatusText = "Real-time protection is turned off."
    };

    private static readonly DefenderStatus DefenderUnavailable = new()
    {
        StatusText = "Defender status is not available. Another antivirus may be managing protection."
    };

    private static readonly UpdateStatus UpdateHealthy = new()
    {
        UpdateServiceRunning = true,
        PendingReboot = false,
        StatusText = "Windows Update is running normally."
    };

    private static readonly UpdateStatus UpdateStopped = new()
    {
        UpdateServiceRunning = false,
        PendingReboot = false,
        StatusText = "The Windows Update service (wuauserv) is stopped."
    };

    private static readonly UpdateStatus UpdatePending = new()
    {
        UpdateServiceRunning = true,
        PendingReboot = true,
        StatusText = "A restart is required to finish installing updates."
    };

    [Fact]
    public async Task Protection_vector_matches_committed_golden_file()
    {
        string[] hostsInputs =
        {
            " Ads.Example.com, example.org\nads.example.com ",
            "",
            "   , ; \t ",
            "not a domain",
            "localhost",
            "-bad.example.com",
            "bad_.example.com",
            "ads.example.com.",
            string.Join(", ", Enumerable.Range(0, 101).Select(index => $"d{index}.example.com"))
        };
        var hostsCases = new JsonArray();
        foreach (string input in hostsInputs)
        {
            bool ok = HostsBlockService.TryParseDomains(input, out IReadOnlyList<string> domains, out string error);
            hostsCases.Add(new JsonObject
            {
                ["ok"] = ok,
                ["domains"] = new JsonArray(domains.Select(domain => (JsonNode?)JsonValue.Create(domain)).ToArray()),
                ["error"] = error
            });
        }

        string[] endpoints =
        {
            "",
            "   ",
            "ftp://example.invalid",
            "not a url",
            "http://",
            "https://speed.example.com/file",
            "http://example.org:8080/down?bytes=10"
        };
        var speedCases = new JsonArray();
        foreach (string endpoint in endpoints)
        {
            bool ok = NetworkSpeedTestService.TryValidateEndpoint(endpoint, out Uri? uri, out string error);
            speedCases.Add(new JsonObject
            {
                ["ok"] = ok,
                ["uri"] = ok ? uri!.ToString() : string.Empty,
                ["error"] = error
            });
        }

        var bannerCases = new JsonArray();
        foreach ((string name, DefenderStatus defender, UpdateStatus update, string browser) in new[]
                 {
                     ("healthy", DefenderHealthy, UpdateHealthy, "Microsoft Edge"),
                     ("defenderOff", DefenderOff, UpdateHealthy, "Google Chrome"),
                     ("updateStopped", DefenderHealthy, UpdateStopped, "Mozilla Firefox"),
                     ("updatePending", DefenderHealthy, UpdatePending, ""),
                     ("bothUnhealthy", DefenderOff, UpdateStopped, "Not configured")
                 })
        {
            ProtectionViewModel vm = Vm(defender, update, browserName: browser);
            await vm.LoadAsync();
            bannerCases.Add(new JsonObject
            {
                ["name"] = name,
                ["bannerHealthy"] = vm.BannerHealthy,
                ["bannerTitle"] = vm.BannerTitle,
                ["bannerDetail"] = vm.BannerDetail,
                ["bannerActionText"] = vm.BannerActionText,
                ["defenderDetail"] = vm.DefenderDetail,
                ["updateDetail"] = vm.UpdateDetail,
                ["browserName"] = string.IsNullOrWhiteSpace(vm.BrowserName) ? "Not detected" : vm.BrowserName
            });
        }

        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = "protection",
            ["input"] = new JsonObject
            {
                ["hostsInputs"] = new JsonArray(hostsInputs.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray()),
                ["endpoints"] = new JsonArray(endpoints.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray()),
                ["bannerCases"] = new JsonArray("healthy", "defenderOff", "updateStopped", "updatePending", "bothUnhealthy")
            },
            ["expected"] = new JsonObject
            {
                ["hosts"] = hostsCases,
                ["speedEndpoints"] = speedCases,
                ["banners"] = bannerCases
            },
            ["source"] = "HostsBlockService.TryParseDomains, NetworkSpeedTestService.TryValidateEndpoint and ProtectionViewModel"
        };

        GoldenVectorExportIo.ExportOrCompare("protection.json", GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public async Task Protection_popups_vector_matches_committed_golden_file()
    {
        var network = new FakeNetwork();
        ProtectionViewModel quickVm = Vm(DefenderHealthy, UpdateHealthy, network: network);
        await quickVm.StartQuickScanCommand.ExecuteAsync(null);
        string startStatus = quickVm.QuickScanStatus;
        string startMessageStatus = quickVm.StatusMessage;
        int historyAfterStart = quickVm.QuickScanHistory.Count;
        for (int index = 0; index < 6; index++)
        {
            await quickVm.StartQuickScanCommand.ExecuteAsync(null);
        }
        int historyCapped = quickVm.QuickScanHistory.Count;
        quickVm.IsQuickScanRunning = true;
        await quickVm.CancelQuickScanCommand.ExecuteAsync(null);
        string cancelStatus = quickVm.QuickScanStatus;
        bool runningAfterCancel = quickVm.IsQuickScanRunning;
        int historyAfterCancel = quickVm.QuickScanHistory.Count;

        var popups = new FakePopups();
        ProtectionViewModel vm = Vm(DefenderHealthy, UpdateHealthy, popups: popups);
        await vm.LoadAsync();
        string initialSummary = vm.PopupSummary;
        string[] initialAllowed = vm.AllowedPopups.ToArray();
        await vm.ScanPopupsCommand.ExecuteAsync(null);
        var scanned = new JsonArray();
        foreach (PopupSourceInfo source in vm.PopupSources)
        {
            scanned.Add(new JsonObject
            {
                ["processName"] = source.ProcessName,
                ["windowTitle"] = source.WindowTitle,
                ["processId"] = source.ProcessId,
                ["windowCount"] = source.WindowCount,
                ["isAllowed"] = source.IsAllowed,
                ["seenCount"] = source.SeenCount,
                ["seenLabel"] = source.SeenLabel
            });
        }
        string scanSummary = vm.PopupSummary;
        bool hasResults = vm.HasPopupResults;

        PopupSourceInfo notepad = vm.PopupSources.First(source => source.ProcessName == "notepad");
        await vm.TogglePopupAllowCommand.ExecuteAsync(notepad);
        string allowSummary = vm.PopupSummary;
        bool notepadAllowed = vm.PopupSources.First(source => source.ProcessName == "notepad").IsAllowed;
        string[] allowedAfterAllow = vm.AllowedPopups.ToArray();

        await vm.RevokePopupAllowCommand.ExecuteAsync("acrobat");
        string revokeSummary = vm.PopupSummary;
        string[] allowedAfterRevoke = vm.AllowedPopups.ToArray();
        bool hasAllowed = vm.HasAllowedPopups;

        await vm.ClearPopupHistoryCommand.ExecuteAsync(null);
        string clearSummary = vm.PopupSummary;
        string clearStatus = vm.StatusMessage;
        bool hasAfterClear = vm.HasPopupResults;
        int sourceCountAfterClear = vm.PopupSources.Count;

        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = "protection-popups",
            ["input"] = new JsonObject
            {
                ["startMessage"] = network.StartMessage,
                ["cancelMessage"] = network.CancelMessage,
                ["startCalls"] = 7,
                ["seenCounts"] = new JsonArray(1, 2)
            },
            ["expected"] = new JsonObject
            {
                ["quickScan"] = new JsonObject
                {
                    ["startStatus"] = startStatus,
                    ["startMessageStatus"] = startMessageStatus,
                    ["historyAfterStart"] = historyAfterStart,
                    ["historyCapped"] = historyCapped,
                    ["cancelStatus"] = cancelStatus,
                    ["runningAfterCancel"] = runningAfterCancel,
                    ["historyAfterCancel"] = historyAfterCancel,
                    ["startCalls"] = network.StartCalls,
                    ["cancelCalls"] = network.CancelCalls
                },
                ["popups"] = new JsonObject
                {
                    ["initialSummary"] = initialSummary,
                    ["initialAllowed"] = new JsonArray(initialAllowed.Select(name => (JsonNode?)JsonValue.Create(name)).ToArray()),
                    ["scanned"] = scanned,
                    ["scanSummary"] = scanSummary,
                    ["hasResults"] = hasResults,
                    ["allowSummary"] = allowSummary,
                    ["notepadAllowed"] = notepadAllowed,
                    ["allowedAfterAllow"] = new JsonArray(allowedAfterAllow.Select(name => (JsonNode?)JsonValue.Create(name)).ToArray()),
                    ["revokeSummary"] = revokeSummary,
                    ["allowedAfterRevoke"] = new JsonArray(allowedAfterRevoke.Select(name => (JsonNode?)JsonValue.Create(name)).ToArray()),
                    ["hasAllowed"] = hasAllowed,
                    ["clearSummary"] = clearSummary,
                    ["clearStatus"] = clearStatus,
                    ["hasAfterClear"] = hasAfterClear,
                    ["sourceCountAfterClear"] = sourceCountAfterClear
                }
            },
            ["source"] = "ProtectionViewModel quick scan and popup monitor presentation"
        };

        GoldenVectorExportIo.ExportOrCompare("protection-popups.json", GoldenVectorExportIo.ArrayJson(vector));
    }
}
