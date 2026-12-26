// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-03: emits the Memory page pure logic vectors from the C# oracle (`MemoryViewModel`,
/// `SelectableProcessMemoryItem`, `MemoryDiagnosticsService`, `MemoryView`) and fails on mismatch.
/// </summary>
public sealed class MemoryGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void Memory_vectors_match_committed_golden_file()
    {
        ExportOrCompare("memory.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray { MetricsVector(), ReliefVector(), TextsVector() };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject MetricsVector()
    {
        ProcessMemoryItem[] items = Processes();
        var relief = new FixedRelief(items);
        var confirm = new CaptureConfirmation();
        var logger = new TestLogger();

        var healthy = new MemoryViewModel(new SequenceDiagnostics(50, 8_000_000_000, 10_000_000_000, 20_000_000_000), relief, confirm, logger);
        string initialTotal = healthy.TotalPhysicalText;
        string initialAvailable = healthy.AvailablePhysicalText;
        string initialCommit = healthy.CommitChargeText;
        string initialPressure = healthy.PressureText;
        string initialDescription = healthy.PressureDescription;
        healthy.LoadAsync().GetAwaiter().GetResult();
        string healthyTotal = healthy.TotalPhysicalText;
        string healthyAvailable = healthy.AvailablePhysicalText;
        string healthyCommit = healthy.CommitChargeText;
        string healthyPressure = healthy.PressureText;
        string healthyDescription = healthy.PressureDescription;

        var moderate = new MemoryViewModel(new SequenceDiagnostics(70, 4_000_000_000, 10_000_000_000, 20_000_000_000), relief, confirm, logger);
        moderate.LoadAsync().GetAwaiter().GetResult();
        string moderatePressure = moderate.PressureText;
        string moderateDescription = moderate.PressureDescription;

        var seventyTwo = new MemoryViewModel(new SequenceDiagnostics(72, 4_000_000_000, 10_000_000_000, 20_000_000_000), relief, confirm, logger);
        seventyTwo.LoadAsync().GetAwaiter().GetResult();
        string moderateAt72 = seventyTwo.PressureText;

        var high = new MemoryViewModel(new SequenceDiagnostics(85, 2_000_000_000, 10_000_000_000, 20_000_000_000), relief, confirm, logger);
        high.LoadAsync().GetAwaiter().GetResult();
        string highPressure = high.PressureText;
        string highDescription = high.PressureDescription;

        var rows = new JsonArray();
        foreach (SelectableProcessMemoryItem item in healthy.Processes)
        {
            rows.Add(new JsonObject
            {
                ["processName"] = item.ProcessName,
                ["processId"] = item.Id,
                ["workingSetText"] = item.FormattedWorkingSet,
                ["privateBytesText"] = item.FormattedPrivateBytes,
                ["canRelieve"] = item.CanRelieve,
                ["isProtected"] = item.IsProtected
            });
        }
        healthy.SelectAllSafeCommand.Execute(null);
        var selectedAfterSafe = new JsonArray();
        foreach (SelectableProcessMemoryItem item in healthy.Processes.Where(p => p.IsSelected))
        {
            selectedAfterSafe.Add(item.ProcessName);
        }
        healthy.DeselectAllCommand.Execute(null);
        int selectedAfterClear = healthy.Processes.Count(p => p.IsSelected);

        var input = new JsonObject
        {
            ["snapshots"] = new JsonArray
            {
                new JsonObject { ["name"] = "healthy", ["loadPercent"] = 50, ["availableBytes"] = 8_000_000_000UL, ["committedBytes"] = 10_000_000_000UL, ["commitLimitBytes"] = 20_000_000_000UL, ["totalPhysicalBytes"] = 16_000_000_000UL },
                new JsonObject { ["name"] = "moderate", ["loadPercent"] = 70, ["availableBytes"] = 4_000_000_000UL, ["committedBytes"] = 10_000_000_000UL, ["commitLimitBytes"] = 20_000_000_000UL, ["totalPhysicalBytes"] = 16_000_000_000UL },
                new JsonObject { ["name"] = "moderate72", ["loadPercent"] = 72, ["availableBytes"] = 4_000_000_000UL, ["committedBytes"] = 10_000_000_000UL, ["commitLimitBytes"] = 20_000_000_000UL, ["totalPhysicalBytes"] = 16_000_000_000UL },
                new JsonObject { ["name"] = "high", ["loadPercent"] = 85, ["availableBytes"] = 2_000_000_000UL, ["committedBytes"] = 10_000_000_000UL, ["commitLimitBytes"] = 20_000_000_000UL, ["totalPhysicalBytes"] = 16_000_000_000UL }
            },
            ["processes"] = new JsonArray(items.Select(p => new JsonObject
            {
                ["processId"] = p.ProcessId,
                ["processName"] = p.ProcessName,
                ["workingSetBytes"] = p.WorkingSetBytes,
                ["privateBytes"] = p.PrivateBytes,
                ["isProtected"] = p.IsProtected,
                ["canRelieve"] = p.CanRelieve
            }).ToArray())
        };
        var expected = new JsonObject
        {
            ["initial"] = new JsonObject
            {
                ["totalPhysicalText"] = initialTotal,
                ["availablePhysicalText"] = initialAvailable,
                ["commitChargeText"] = initialCommit,
                ["pressureText"] = initialPressure,
                ["pressureDescription"] = initialDescription
            },
            ["healthy"] = new JsonObject
            {
                ["totalPhysicalText"] = healthyTotal,
                ["availablePhysicalText"] = healthyAvailable,
                ["commitChargeText"] = healthyCommit,
                ["pressureText"] = healthyPressure,
                ["pressureDescription"] = healthyDescription,
                ["loadPercent"] = healthy.LoadPercent
            },
            ["moderate"] = new JsonObject
            {
                ["pressureText"] = moderatePressure,
                ["pressureDescription"] = moderateDescription
            },
            ["moderateAt72"] = moderateAt72,
            ["high"] = new JsonObject
            {
                ["pressureText"] = highPressure,
                ["pressureDescription"] = highDescription
            },
            ["processOrder"] = new JsonArray(healthy.Processes.Select(p => (JsonNode)p.ProcessName).ToArray()),
            ["rows"] = rows,
            ["selectedAfterSafe"] = selectedAfterSafe,
            ["selectedAfterClear"] = selectedAfterClear
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "memory-metrics",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "MemoryViewModelTests"
        };
    }

    private static JsonObject ReliefVector()
    {
        var confirm = new CaptureConfirmation();
        var diagnostics = new ReliefDiagnostics();
        var relief = new FixedRelief(Processes());
        var vm = new MemoryViewModel(diagnostics, relief, confirm, new TestLogger());
        vm.LoadAsync().GetAwaiter().GetResult();

        vm.RelieveSelectedCommand.ExecuteAsync(null).GetAwaiter().GetResult();
        string noneStatus = vm.StatusMessage;

        vm.SelectAllSafeCommand.Execute(null);
        vm.RelieveSelectedCommand.ExecuteAsync(null).GetAwaiter().GetResult();
        string confirmTitle = confirm.LastTitle;
        string confirmMessage = confirm.LastMessage;
        string reportText = vm.ReliefReportText;
        bool hasReport = vm.HasReliefReport;
        string completedStatus = vm.StatusMessage;
        int planCount = relief.LastPlan?.ProcessIdsToClose.Count ?? 0;
        bool gracefulFirst = relief.LastPlan?.GracefulCloseFirst ?? false;

        var manyItems = Enumerable.Range(1, 7)
            .Select(i => new ProcessMemoryItem(100 + i, $"App{i}", 10_000_000, 5_000_000, false, true))
            .ToArray();
        var manyConfirm = new CaptureConfirmation();
        var manyVm = new MemoryViewModel(new ReliefDiagnostics(), new FixedRelief(manyItems), manyConfirm, new TestLogger());
        manyVm.LoadAsync().GetAwaiter().GetResult();
        manyVm.SelectAllSafeCommand.Execute(null);
        manyVm.RelieveSelectedCommand.ExecuteAsync(null).GetAwaiter().GetResult();

        var shrinkConfirm = new CaptureConfirmation();
        var shrinkVm = new MemoryViewModel(new ShrinkDiagnostics(), new FixedRelief(Processes()), shrinkConfirm, new TestLogger());
        shrinkVm.LoadAsync().GetAwaiter().GetResult();
        shrinkVm.SelectAllSafeCommand.Execute(null);
        shrinkVm.RelieveSelectedCommand.ExecuteAsync(null).GetAwaiter().GetResult();

        var input = new JsonObject
        {
            ["processes"] = new JsonArray(Processes().Select(p => new JsonObject
            {
                ["processId"] = p.ProcessId,
                ["processName"] = p.ProcessName,
                ["workingSetBytes"] = p.WorkingSetBytes,
                ["privateBytes"] = p.PrivateBytes,
                ["isProtected"] = p.IsProtected,
                ["canRelieve"] = p.CanRelieve
            }).ToArray()),
            ["manyProcesses"] = new JsonArray(manyItems.Select(p => new JsonObject
            {
                ["processId"] = p.ProcessId,
                ["processName"] = p.ProcessName,
                ["workingSetBytes"] = p.WorkingSetBytes,
                ["privateBytes"] = p.PrivateBytes,
                ["isProtected"] = p.IsProtected,
                ["canRelieve"] = p.CanRelieve
            }).ToArray()),
            ["before"] = new JsonObject { ["loadPercent"] = 50, ["availableBytes"] = 8_000_000_000UL },
            ["after"] = new JsonObject { ["loadPercent"] = 46, ["availableBytes"] = 8_500_000_000UL },
            ["shrinkAfter"] = new JsonObject { ["loadPercent"] = 45, ["availableBytes"] = 7_900_000_000UL }
        };
        var expected = new JsonObject
        {
            ["noneStatus"] = noneStatus,
            ["confirmTitle"] = confirmTitle,
            ["confirmMessage"] = confirmMessage,
            ["reportText"] = reportText,
            ["hasReport"] = hasReport,
            ["completedStatus"] = completedStatus,
            ["planCount"] = planCount,
            ["gracefulFirst"] = gracefulFirst,
            ["manyConfirmMessage"] = manyConfirm.LastMessage,
            ["shrinkReportText"] = shrinkVm.ReliefReportText
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "memory-relief",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "MemoryViewModelTests.Relieve"
        };
    }

    private static JsonObject TextsVector() =>
        new()
        {
            ["schema"] = SchemaVersion,
            ["name"] = "memory-texts",
            ["input"] = new JsonObject(),
            ["expected"] = new JsonObject
            {
                ["pageTitle"] = "Memory Care",
                ["pageSubtitle"] = "Real diagnostics, memory pressure metrics, and non-destructive per-application relief.",
                ["refreshLabel"] = "Refresh",
                ["systemMemoryHeading"] = "System Memory",
                ["pressureLabel"] = "Pressure Level:",
                ["reliefHeading"] = "Applications & Memory Relief",
                ["reliefSubtitle"] = "Select user applications to close gracefully. Saves unsaved work first.",
                ["selectSafeLabel"] = "Select Safe",
                ["clearLabel"] = "Clear",
                ["closeSelectedLabel"] = "Close Selected",
                ["workingSetTooltip"] = "Working set (physical RAM used)",
                ["privateBytesTooltip"] = "Private committed bytes",
                ["protectedNote"] = "System and security processes are protected and cannot be closed.",
                ["busyStatus"] = "Closing selected applications safely...",
                ["refreshFailedStatus"] = "Failed to refresh memory diagnostics.",
                ["defaultPressureDescription"] = "Memory load is within safe operational limits.",
                ["healthyDescription"] = "Memory load is within optimal limits. No action needed.",
                ["moderateDescription"] = "Memory load is above 70%. Applications are operating normally.",
                ["highDescription"] = "System memory usage exceeds 85%. Consider closing heavy background applications."
            },
            ["source"] = "MemoryViewModel and MemoryView"
        };

    private static ProcessMemoryItem[] Processes() =>
    [
        new ProcessMemoryItem(4, "System", 500_000_000, 500_000_000, IsProtected: true, CanRelieve: false),
        new ProcessMemoryItem(200, "AppB", 300_000_000, 250_000_000, IsProtected: false, CanRelieve: true),
        new ProcessMemoryItem(100, "AppA", 200_000_000, 150_000_000, IsProtected: false, CanRelieve: true),
        new ProcessMemoryItem(300, "Bg", 100_000_000, 80_000_000, IsProtected: false, CanRelieve: false)
    ];

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string GoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden", "fpm-system");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }

    private static void ExportOrCompare(string fileName, string generated)
    {
        string directory = GoldenDirectory();
        string path = Path.Combine(directory, fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }
        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private sealed class SequenceDiagnostics(uint load, ulong available, ulong committed, ulong limit) : IMemoryDiagnosticsService
    {
        public ExtendedMemorySnapshot GetExtendedSnapshot() => new(
            TotalPhysicalBytes: 16_000_000_000,
            AvailableBytes: available,
            LoadPercent: load,
            CommittedBytes: committed,
            CommitLimitBytes: limit,
            PressureLevel: load >= 85 ? MemoryPressureLevel.High : (load >= 70 ? MemoryPressureLevel.Moderate : MemoryPressureLevel.Healthy),
            Timestamp: DateTime.UtcNow,
            TopConsumers: []);
    }

    private sealed class ReliefDiagnostics : IMemoryDiagnosticsService
    {
        private int _calls;

        public ExtendedMemorySnapshot GetExtendedSnapshot()
        {
            _calls++;
            uint load = _calls >= 3 ? 46u : 50u;
            ulong available = _calls >= 3 ? 8_500_000_000UL : 8_000_000_000UL;
            return new ExtendedMemorySnapshot(
                TotalPhysicalBytes: 16_000_000_000,
                AvailableBytes: available,
                LoadPercent: load,
                CommittedBytes: 10_000_000_000,
                CommitLimitBytes: 20_000_000_000,
                PressureLevel: MemoryPressureLevel.Healthy,
                Timestamp: DateTime.UtcNow,
                TopConsumers: []);
        }
    }

    private sealed class ShrinkDiagnostics : IMemoryDiagnosticsService
    {
        private int _calls;

        public ExtendedMemorySnapshot GetExtendedSnapshot()
        {
            _calls++;
            ulong available = _calls >= 3 ? 7_900_000_000UL : 8_000_000_000UL;
            uint load = _calls >= 3 ? 45u : 50u;
            return new ExtendedMemorySnapshot(
                TotalPhysicalBytes: 16_000_000_000,
                AvailableBytes: available,
                LoadPercent: load,
                CommittedBytes: 10_000_000_000,
                CommitLimitBytes: 20_000_000_000,
                PressureLevel: MemoryPressureLevel.Healthy,
                Timestamp: DateTime.UtcNow,
                TopConsumers: []);
        }
    }

    private sealed class FixedRelief(ProcessMemoryItem[] items) : IMemoryReliefService
    {
        public MemoryReliefPlan? LastPlan { get; private set; }

        public IReadOnlyList<ProcessMemoryItem> GetEligibleProcesses() => items;

        public Task<MemoryReliefResult> ExecuteReliefPlanAsync(
            MemoryReliefPlan plan,
            CancellationToken cancellationToken = default)
        {
            LastPlan = plan;
            return Task.FromResult(new MemoryReliefResult(
                Attempted: plan.ProcessIdsToClose.Count,
                Succeeded: plan.ProcessIdsToClose.Count,
                Failed: 0,
                EstimatedBytesFreed: 500_000_000,
                ClosedProcesses: items.Take(plan.ProcessIdsToClose.Count).Select(i => i.ProcessName).ToArray(),
                Summary: $"Closed {plan.ProcessIdsToClose.Count} applications."));
        }
    }

    private sealed class CaptureConfirmation : IUserConfirmationService
    {
        public string LastTitle { get; private set; } = string.Empty;
        public string LastMessage { get; private set; } = string.Empty;

        public bool Confirm(string title, string message)
        {
            LastTitle = title;
            LastMessage = message;
            return true;
        }
    }
}
