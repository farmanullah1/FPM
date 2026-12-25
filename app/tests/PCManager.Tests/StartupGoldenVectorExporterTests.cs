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
/// Card V10-R3-02: emits the Startup page pure logic vectors from the C# oracle
/// (`StartupPageViewModel`, `StartupAppViewModel`) and fails on a mismatch.
/// </summary>
public sealed class StartupGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void Startup_vectors_match_committed_golden_file()
    {
        ExportOrCompare("startup.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray { RowsVector(), PageVector() };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static StartupApp App(
        string id,
        string name,
        StartupSource source,
        bool enabled,
        bool system = false) =>
        new()
        {
            Id = id,
            Name = name,
            Command = "C:\\Tools\\" + name + ".exe",
            IsEnabled = enabled,
            Source = source,
            IsSystem = system,
            Scope = source == StartupSource.RegistryCurrentUser ? "HKCU" : "HKLM",
            Location = "Location",
            EntryName = name
        };

    private static JsonArray StartupAppsInput()
    {
        return new JsonArray
        {
            Row("run:HKCU:One", "One", "RegistryCurrentUser", true, false),
            Row("run:HKLM:Two", "Two", "RegistryLocalMachine", false, false),
            Row("folder:HKCU:Three", "Three", "StartupFolder", true, false),
            Row("task:\\:Task", "Task", "TaskScheduler", true, true),
            Row("folder:HKLM:Four", "Four", "StartupFolder", false, false)
        };
    }

    private static JsonObject Row(string id, string name, string source, bool enabled, bool system) =>
        new()
        {
            ["id"] = id,
            ["name"] = name,
            ["source"] = source,
            ["isEnabled"] = enabled,
            ["isSystem"] = system
        };

    private static StartupApp[] Apps()
    {
        var sources = new Dictionary<string, StartupSource>
        {
            ["RegistryCurrentUser"] = StartupSource.RegistryCurrentUser,
            ["RegistryLocalMachine"] = StartupSource.RegistryLocalMachine,
            ["TaskScheduler"] = StartupSource.TaskScheduler,
            ["StartupFolder"] = StartupSource.StartupFolder
        };
        string[] ids = ["run:HKCU:One", "run:HKLM:Two", "folder:HKCU:Three", "task:\\:Task", "folder:HKLM:Four"];
        string[] names = ["One", "Two", "Three", "Task", "Four"];
        string[] sourceNames = ["RegistryCurrentUser", "RegistryLocalMachine", "StartupFolder", "TaskScheduler", "StartupFolder"];
        bool[] enabled = [true, false, true, true, false];
        bool[] system = [false, false, false, true, false];
        return Enumerable.Range(0, ids.Length)
            .Select(i => App(ids[i], names[i], sources[sourceNames[i]], enabled[i], system[i]))
            .ToArray();
    }

    private static JsonObject RowsVector()
    {
        StartupApp[] apps = Apps();
        var rows = new JsonArray();
        foreach (StartupApp app in apps)
        {
            var row = new StartupAppViewModel(app, new FakeProcessService(), _ => { });
            rows.Add(new JsonObject
            {
                ["sourceText"] = row.SourceText,
                ["publisherText"] = row.PublisherText,
                ["signatureText"] = row.SignatureText,
                ["impactText"] = row.ImpactText,
                ["canToggle"] = row.CanToggle
            });
        }
        var expected = new JsonObject
        {
            ["rows"] = rows,
            ["toggleEnabledMessage"] = "One will start with Windows.",
            ["toggleDisabledMessage"] = "Two will not start with Windows.",
            ["undoText"] = "Undo: One",
            ["undoDoneStatus"] = "Undid the change to One.",
            ["baselineStatus"] = "New baseline set. Entries added after this point are marked New.",
            ["approvedEven"] = true,
            ["approvedOdd"] = false,
            ["approvedMissing"] = true,
            ["folderEnabledName"] = "MyApp",
            ["folderEnabledIsEnabled"] = true,
            ["folderDisabledName"] = "MyApp",
            ["folderDisabledIsEnabled"] = false,
            ["folderIgnored"] = false
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "startup-rows",
            ["input"] = new JsonObject { ["apps"] = StartupAppsInput() },
            ["expected"] = expected,
            ["source"] = "StartupGoldenVectorExporterTests.RowsVector"
        };
    }

    private static JsonObject PageVector()
    {
        StartupApp[] apps = Apps();
        var service = new FakeProcessService(apps);
        var bootReader = new FixedBootReader();
        var settings = new FakeSettings();
        var launcher = new FakeLauncher();
        var logger = new TestLogger();
        var bootVm = new BootTimeViewModel(bootReader, logger);
        var page = new StartupPageViewModel(service, settings, launcher, logger, bootVm);
        string initialHeader = page.HeaderText;
        page.RefreshAsync().GetAwaiter().GetResult();

        // FilterApps vectors use string baseline ids through the real static filter.
        var viewModels = apps.Select(app => new StartupAppViewModel(app, service, _ => { })).ToArray();
        string[] baseline = ["run:HKCU:One"];
        var baselineSet = baseline.ToHashSet(StringComparer.Ordinal);
        var baselineIdsJson = new JsonArray();
        foreach (string id in settings.Current.StartupBaselineIds)
        {
            baselineIdsJson.Add(id);
        }

        var input = new JsonObject
        {
            ["apps"] = StartupAppsInput(),
            ["baselineIds"] = new JsonArray("run:HKCU:One"),
            ["bootSamples"] = new JsonArray
            {
                new JsonObject { ["timestamp"] = "2026-11-29 08:00", ["bootMilliseconds"] = 25_000 }
            }
        };
        var expected = new JsonObject
        {
            ["filters"] = new JsonArray("All", "Enabled", "Disabled", "New"),
            ["allNames"] = Names(StartupPageViewModel.FilterApps(viewModels, "All", baselineSet)),
            ["enabledNames"] = Names(StartupPageViewModel.FilterApps(viewModels, "Enabled", baselineSet)),
            ["disabledNames"] = Names(StartupPageViewModel.FilterApps(viewModels, "Disabled", baselineSet)),
            ["newNames"] = Names(StartupPageViewModel.FilterApps(viewModels, "New", baselineSet)),
            ["newWithoutBaselineCount"] = StartupPageViewModel.FilterApps(viewModels, "New", null).Count,
            ["headerText"] = page.HeaderText,
            ["initialHeaderText"] = initialHeader,
            ["enabledCount"] = page.EnabledCount,
            ["totalCount"] = page.TotalCount,
            ["baselineIds"] = baselineIdsJson
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "startup-page",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "StartupGoldenVectorExporterTests.PageVector"
        };
    }

    private static JsonArray Names(IEnumerable<StartupAppViewModel> rows)
    {
        var array = new JsonArray();
        foreach (StartupAppViewModel row in rows)
        {
            array.Add(row.Name);
        }
        return array;
    }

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

    private sealed class FixedBootReader : IBootTimeReader
    {
        public BootTimeReadResult ReadRecent(int maximum) =>
            new([new BootPerformanceSample(new DateTime(2026, 11, 29, 8, 0, 0), 25_000)], null);
    }

    private sealed class FakeSettings : ISettingsService
    {
        public PCManager.Core.Models.AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public void Save()
        {
        }
    }

    private sealed class FakeLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null)
        {
        }

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path)
        {
        }
    }

    private sealed class FakeProcessService(StartupApp[]? apps = null) : IProcessService
    {
        private readonly StartupApp[] _apps = apps ?? [];

        public Task<IReadOnlyList<ProcessInfo>> GetProcessesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<ProcessInfo>>([]);

        public Task<OperationResult> EndProcessAsync(int processId, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Fail("not used"));

        public Task<IReadOnlyList<StartupApp>> GetStartupAppsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<StartupApp>>(_apps);

        public Task<OperationResult> SetStartupAppEnabledAsync(
            StartupApp app,
            bool enabled,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("unchanged"));
    }
}
