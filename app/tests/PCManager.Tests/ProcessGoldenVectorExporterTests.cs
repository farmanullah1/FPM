// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Core.Processes;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-01: emits the Process page pure logic vectors from the C# oracle (`ProcessList`,
/// `ProcessViewModel`, `ProcessRowViewModel`) and fails when the committed file differs.
/// </summary>
public sealed class ProcessGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void Process_vectors_match_committed_golden_file()
    {
        ExportOrCompare("process.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray { ListVector(), TextVector() };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject ListVector()
    {
        ProcessInfo[] rows =
        [
            Process(1, "chrome", 900, 2.5, hasWindow: true),
            Process(2, "svchost", 700, 0.4, hasWindow: false, isSystem: true),
            Process(3, "teams", 400, 5.0, hasWindow: true),
            Process(4, "OneDrive", 300, 0.1, hasWindow: false),
            Process(5, "code", 1200, 30.0, hasWindow: true),
            Process(6, "chromedriver", 100, 1.0, hasWindow: true),
            Process(7, "alpha", 400, 0.0, hasWindow: true),
            Process(8, "zzz", 50, 0.0, hasWindow: true),
            Process(9, "mmm", 25, 0.0, hasWindow: true),
            Process(10, "aaa", 25, 0.0, hasWindow: true),
            Process(11, "bbb", 10, 0.0, hasWindow: true),
            Process(12, "ccc", 5, 0.0, hasWindow: true),
            Process(13, "ddd", 1, 0.0, hasWindow: true),
        ];
        IReadOnlyList<ProcessInfo> foreground = ProcessList.Foreground(rows);
        var input = new JsonObject
        {
            ["rows"] = new JsonArray(rows.Select(row => new JsonObject
            {
                ["processId"] = row.ProcessId,
                ["name"] = row.Name,
                ["memoryBytes"] = row.MemoryBytes,
                ["cpuPercent"] = row.CpuPercent,
                ["isSystem"] = row.IsSystem,
                ["hasMainWindow"] = row.HasMainWindow
            }).ToArray()),
            ["search"] = "chrom",
            ["sort"] = new JsonObject { ["cpu"] = "CPU", ["name"] = "Name", ["memory"] = "Memory" }
        };
        var expected = new JsonObject
        {
            ["foregroundNames"] = Names(foreground),
            ["backgroundNames"] = Names(ProcessList.Background(rows)),
            ["suggestedCount"] = ProcessList.Suggested(foreground).Count,
            ["suggestedNames"] = Names(ProcessList.Suggested(foreground)),
            ["searchMemoryNames"] = Names(ProcessList.FilterAndSort(rows, "chrom", "Memory")),
            ["cpuOrderNames"] = Names(ProcessList.FilterAndSort(foreground, null, "CPU")),
            ["nameOrderNames"] = Names(ProcessList.FilterAndSort(foreground, null, "Name")),
            ["memoryOrderNames"] = Names(ProcessList.FilterAndSort(foreground, "", "Memory")),
            ["twoAppsFootprint"] = ProcessList.FootprintText(
            [
                Process(1, "a", 1024 * 1024, 0, hasWindow: true),
                Process(2, "b", 1024 * 1024, 0, hasWindow: true)
            ]),
            ["oneAppFootprint"] = ProcessList.FootprintText([Process(1, "a", 1024 * 1024, 0, hasWindow: true)]),
            ["systemWithWindowIsNotUserApp"] = ProcessList.IsUserApp(
                Process(1, "svchost", 1, 0, hasWindow: true, isSystem: true)),
            ["windowedIsNotBackground"] = ProcessList.IsBackground(
                Process(1, "chrome", 1, 0, hasWindow: true)),
            ["suggestedCountValue"] = ProcessList.SuggestedCount
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "process-list",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "ProcessPageTests.Apps_are_non_system_windowed_processes_and_background_ones_have_no_window"
        };
    }

    private static JsonObject TextVector()
    {
        ProcessInfo editor = Process(7, "editor", 1_000_000, 2.5, hasWindow: true);
        var row = new ProcessRowViewModel(editor, _ => Task.CompletedTask);

        var failService = new FakeProcessService([editor], closeExits: false);
        ProcessViewModel failVm = Create(failService);
        Wait(failVm.RefreshAsync());
        ProcessRowViewModel failRow = failVm.EndTheseApps.Single();
        Wait(failRow.EndCommand.ExecuteAsync(null));
        string stillRunningStatus = failVm.StatusMessage;
        bool needsConfirm = failVm.NeedsEndTaskConfirm;
        string endPrompt = failVm.EndPrompt;
        failVm.CancelEndTaskCommand.Execute(null);
        string cancelStatus = failVm.StatusMessage;
        bool needsConfirmAfterCancel = failVm.NeedsEndTaskConfirm;
        Wait(failVm.RefreshAsync());
        Wait(failVm.EndTheseApps.Single().EndCommand.ExecuteAsync(null));
        Wait(failVm.ConfirmEndTaskCommand.ExecuteAsync(null));
        string endedStatus = failVm.StatusMessage;

        var okService = new FakeProcessService([editor], closeExits: true);
        ProcessViewModel okVm = Create(okService);
        Wait(okVm.RefreshAsync());
        string summary = okVm.Summary;
        Wait(okVm.EndTheseApps.Single().EndCommand.ExecuteAsync(null));
        string closedStatus = okVm.StatusMessage;
        bool needsConfirmAfterClose = okVm.NeedsEndTaskConfirm;

        ProcessViewModel emptyVm = Create(new FakeProcessService([], closeExits: true));
        string initialSummary = emptyVm.Summary;

        var input = new JsonObject
        {
            ["row"] = new JsonObject
            {
                ["processId"] = editor.ProcessId,
                ["name"] = editor.Name,
                ["memoryBytes"] = editor.MemoryBytes,
                ["cpuPercent"] = editor.CpuPercent
            },
            ["closeExits"] = true,
            ["confirmEnds"] = true,
            ["tabs"] = new JsonObject
            {
                ["apps"] = ProcessViewModel.AppsTab,
                ["background"] = ProcessViewModel.BackgroundTab,
                ["memory"] = ProcessViewModel.MemoryTab
            }
        };
        var expected = new JsonObject
        {
            ["iconKey"] = row.IconKey,
            ["pidText"] = row.PidText,
            ["memoryLine"] = row.MemoryLine,
            ["cpuText"] = row.CpuText,
            ["memoryText"] = editor.MemoryText,
            ["sortOptions"] = new JsonArray("Memory", "CPU", "Name"),
            ["stillRunningStatus"] = stillRunningStatus,
            ["needsConfirm"] = needsConfirm,
            ["endPrompt"] = endPrompt,
            ["cancelStatus"] = cancelStatus,
            ["needsConfirmAfterCancel"] = needsConfirmAfterCancel,
            ["endedStatus"] = endedStatus,
            ["summary"] = summary,
            ["closedStatus"] = closedStatus,
            ["needsConfirmAfterClose"] = needsConfirmAfterClose,
            ["initialSummary"] = initialSummary
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "process-texts",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "ProcessPageTests.An_app_that_ignores_the_close_asks_once_before_the_task_ends"
        };
    }

    private static JsonArray Names(IEnumerable<ProcessInfo> processes)
    {
        var array = new JsonArray();
        foreach (ProcessInfo process in processes)
        {
            array.Add(process.Name);
        }
        return array;
    }

    private static ProcessViewModel Create(FakeProcessService service) => new(service, new TestLogger());

    private static void Wait(Task task) => task.GetAwaiter().GetResult();

    private static ProcessInfo Process(
        int id,
        string name,
        long memory,
        double cpu,
        bool hasWindow,
        bool isSystem = false) =>
        new()
        {
            ProcessId = id,
            Name = name,
            MemoryBytes = memory,
            CpuPercent = cpu,
            IsSystem = isSystem,
            HasMainWindow = hasWindow
        };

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

    private sealed class FakeProcessService(ProcessInfo[] processes, bool closeExits) : IProcessService
    {
        private bool _ended;

        public Task<IReadOnlyList<ProcessInfo>> GetProcessesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<ProcessInfo>>(_ended ? [] : processes);

        public Task<OperationResult> EndProcessAsync(int processId, CancellationToken cancellationToken = default)
        {
            _ended = true;
            return Task.FromResult(OperationResult.Ok($"{processes[0].Name} (PID {processId}) was ended."));
        }

        public Task<OperationResult> RequestCloseAsync(
            int processId,
            TimeSpan wait,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(closeExits
                ? OperationResult.Ok($"{processes[0].Name} closed itself.")
                : OperationResult.Fail($"{processes[0].Name} is still running after the close request."));

        public Task<IReadOnlyList<StartupApp>> GetStartupAppsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<StartupApp>>([]);

        public Task<OperationResult> SetStartupAppEnabledAsync(
            StartupApp app,
            bool enabled,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("unchanged"));
    }
}
