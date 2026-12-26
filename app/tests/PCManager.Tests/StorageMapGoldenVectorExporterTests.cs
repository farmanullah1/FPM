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
/// Card V10-R3-04: emits the Storage map vectors from the C# oracle (`StorageMapViewModel`) and
/// fails on a mismatch.
/// </summary>
public sealed class StorageMapGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public async Task Storage_map_vector_matches_committed_golden_file()
    {
        const string start = @"C:\Users\Admin";
        var responses = new Dictionary<string, StorageFolderItem[]>(StringComparer.OrdinalIgnoreCase)
        {
            [start] =
            [
                Folder("Downloads", start + @"\Downloads", 20_000_000, "Other", 50.0),
                Folder("Documents", start + @"\Documents", 5_000_000, "Personal", 12.5),
                Folder("Pictures", start + @"\Pictures", 1_000_000, "Other", 2.5),
                Folder("Broken", start + @"\Broken", 3_000_000, "Other", 7.5),
                Folder("Empty", start + @"\Empty", 4_000_000, "Other", 10.0)
            ],
            [start + @"\Documents"] =
            [
                Folder("Reports", start + @"\Documents\Reports", 2_000_000, "Other", 5.0)
            ],
            [start + @"\Empty"] = [],
            [@"C:\Users"] = [],
            [@"C:\"] = []
        };
        var failRoots = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { start + @"\Broken" };

        var steps = new (string Action, string? Value)[]
        {
            ("scan", null),
            ("query", "doc"),
            ("query", "zzz"),
            ("query", "  "),
            ("query", "down"),
            ("drillDown", start + @"\Documents"),
            ("goUp", null),
            ("query", "USERS"),
            ("drillDown", start + @"\Broken"),
            ("query", "anything"),
            ("goUp", null),
            ("drillDown", start + @"\Empty"),
            ("goUp", null),
            ("goUp", null),
            ("goUp", null)
        };

        var storage = new FakeStorage(responses, failRoots);
        var vm = new StorageMapViewModel(storage, new FakeLauncher(), new FakeLogger(), start);

        var stepNodes = new JsonArray();
        var snapshots = new JsonArray();
        foreach ((string action, string? value) in steps)
        {
            switch (action)
            {
                case "scan":
                    await vm.ScanAsync();
                    stepNodes.Add(new JsonObject { ["action"] = "scan" });
                    break;
                case "query":
                    vm.SearchQuery = value ?? string.Empty;
                    stepNodes.Add(new JsonObject { ["action"] = "query", ["value"] = value });
                    break;
                case "drillDown":
                    StorageFolderItem item = vm.Folders.First(folder =>
                        string.Equals(folder.FullPath, value, StringComparison.OrdinalIgnoreCase));
                    await vm.DrillDownAsync(item);
                    stepNodes.Add(new JsonObject { ["action"] = "drillDown", ["path"] = value });
                    break;
                default:
                    await vm.GoUpAsync();
                    stepNodes.Add(new JsonObject { ["action"] = "goUp" });
                    break;
            }

            snapshots.Add(new JsonObject
            {
                ["currentPath"] = vm.CurrentPath,
                ["parentPath"] = vm.ParentPath,
                ["canGoUp"] = vm.CanGoUp,
                ["query"] = vm.SearchQuery,
                ["folders"] = Names(vm.Folders),
                ["visible"] = Names(vm.VisibleFolders),
                ["summaryText"] = vm.SummaryText,
                ["statusMessage"] = vm.StatusMessage,
                ["emptyText"] = vm.EmptyText,
                ["hasFolders"] = vm.HasFolders
            });
        }

        var responseNodes = new JsonObject();
        foreach ((string root, StorageFolderItem[] items) in responses)
        {
            var array = new JsonArray();
            foreach (StorageFolderItem item in items)
            {
                array.Add(new JsonObject
                {
                    ["name"] = item.Name,
                    ["fullPath"] = item.FullPath,
                    ["bytes"] = item.Bytes,
                    ["category"] = item.Category,
                    ["percentOfDrive"] = item.PercentOfDrive
                });
            }
            responseNodes[root] = array;
        }

        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "storage-map",
            ["input"] = new JsonObject
            {
                ["startPath"] = start,
                ["responses"] = responseNodes,
                ["failRoots"] = new JsonArray(failRoots.Select(root => (JsonNode?)JsonValue.Create(root)).ToArray()),
                ["steps"] = stepNodes
            },
            ["expected"] = new JsonObject { ["snapshots"] = snapshots },
            ["source"] = "StorageMapViewModel"
        };
        ExportOrCompare("storage-map.json", ArrayJson(vector));
    }

    [Fact]
    public void Storage_map_texts_vector_matches_committed_golden_file()
    {
        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "storage-map-texts",
            ["input"] = new JsonObject(),
            ["expected"] = new JsonObject
            {
                ["initialEmptyText"] = "Choose Scan folders to measure the largest folders under this path.",
                ["initialSummaryText"] = "No folder sizes measured yet.",
                ["treemapInitial"] = "Choose Treemap to measure the current folders.",
                ["treemapMeasuring"] = "Measuring folder sizes…",
                ["treemapEmpty"] = "No measurable folders under the selected path.",
                ["treemapFailed"] = "The treemap could not be measured.",
                ["treemapUnavailable"] = "Storage intelligence is unavailable.",
                ["treemapMeasured2"] = "2 measured folder(s).",
                ["healthReading"] = "Reading physical drive health…",
                ["healthNone"] = "No physical drive health data was reported.",
                ["healthFailed"] = "Physical drive health could not be read.",
                ["healthUnavailable"] = "Drive health service is unavailable.",
                ["healthReported2"] = "2 physical drive(s) reported.",
                ["systemCategories"] = new JsonObject
                {
                    ["windows"] = "System",
                    ["recovery"] = "System",
                    ["$recycle.bin"] = "System",
                    ["system volume information"] = "System",
                    ["Program Files"] = "Apps",
                    ["Program Files (x86)"] = "Apps",
                    ["ProgramData"] = "Apps",
                    ["Users"] = "Personal",
                    ["Temp"] = "Other"
                }
            },
            ["source"] = "StorageMapViewModel"
        };
        ExportOrCompare("storage-map-texts.json", ArrayJson(vector));
    }

    private static StorageFolderItem Folder(string name, string path, long bytes, string category, double percent) =>
        new(name, path, bytes, $"{bytes} B", category, percent);

    private static JsonArray Names(IEnumerable<StorageFolderItem> items)
    {
        var array = new JsonArray();
        foreach (StorageFolderItem item in items)
        {
            array.Add(item.Name);
        }
        return array;
    }

    private static string ArrayJson(JsonObject vector)
    {
        var vectors = new JsonArray { vector };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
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

    private sealed class FakeStorage(
        Dictionary<string, StorageFolderItem[]> responses,
        HashSet<string> failRoots) : IStorageIntelligenceService
    {
        public Task<IReadOnlyList<DriveHealthInfo>> GetDrivesHealthAsync(
            CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<DriveHealthInfo>>([]);

        public Task<DismAnalysisResult> AnalyzeComponentStoreAsync(
            CancellationToken cancellationToken = default) =>
            Task.FromResult(DismAnalysisResult.Failed("not used by the storage map"));

        public Task<IReadOnlyList<StorageFolderItem>> AnalyzeStorageMapAsync(
            string driveRoot,
            int topCount = 10,
            CancellationToken cancellationToken = default)
        {
            if (failRoots.Contains(driveRoot))
            {
                return Task.FromException<IReadOnlyList<StorageFolderItem>>(
                    new InvalidOperationException("boom"));
            }
            return Task.FromResult<IReadOnlyList<StorageFolderItem>>(
                responses.TryGetValue(driveRoot, out StorageFolderItem[]? items)
                    ? items
                    : []);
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

    private sealed class FakeLogger : IAppLogger
    {
        public string LogFilePath => "test.log";

        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null)
        {
        }
    }
}
