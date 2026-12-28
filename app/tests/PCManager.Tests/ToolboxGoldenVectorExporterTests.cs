// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading.Tasks;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Tools;
using PCManager.Services.Abstractions;
using PCManager.Services.Notifications;
using PCManager.Services.Toolbox;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-12: emits the Toolbox catalog, layout rules, offline text tools, notification
/// centre and capture-tool vectors from the C# oracle and fails on a mismatch.
/// </summary>
public sealed class ToolboxGoldenVectorExporterTests
{
    private static void Emit(string fileName, string behaviour, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = behaviour,
            ["input"] = new JsonObject { ["area"] = behaviour },
            ["expected"] = expected,
            ["source"] = "PCManager.Tests.ToolboxGoldenVectorExporterTests." + source
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Toolbox_catalog_vectors_match_committed_golden_file()
    {
        var service = new ToolboxService(new NoOpLauncher(), new NoOpLogger());
        IReadOnlyList<ToolboxTool> tools = service.GetTools();
        var items = new JsonArray();
        foreach (ToolboxTool tool in tools)
        {
            items.Add(new JsonObject
            {
                ["id"] = tool.Id,
                ["title"] = tool.Title,
                ["description"] = tool.Description,
                ["icon"] = tool.Icon3DKey,
                ["category"] = tool.Category.ToString(),
                ["launchKind"] = tool.LaunchKind.ToString(),
                ["target"] = tool.Target,
                ["requiresProvider"] = tool.RequiresProvider
            });
        }

        (string Category, string[] Hidden)[] filterCases =
        [
            ("All", []),
            ("all", []),
            ("Capture", []),
            ("Text", ["notepad", "OCR"]),
            ("", ["SCREENSHOT"]),
            ("Bogus", []),
        ];
        var filters = new JsonArray();
        foreach ((string category, string[] hidden) in filterCases)
        {
            filters.Add(new JsonObject
            {
                ["category"] = category,
                ["hidden"] = new JsonArray(hidden.Select(id => (JsonNode?)JsonValue.Create(id)).ToArray()),
                ["ids"] = new JsonArray(AiToolFilter.Filter(tools, category, hidden)
                    .Select(tool => (JsonNode?)JsonValue.Create(tool.Id)).ToArray())
            });
        }

        string[] shortcutCases =
        [
            "Ctrl+Alt+Shift+Y", "", "   ", "Ctrl+Shift+A", "ctrl+shift+a", "Alt+F4",
            "Ctrl+Shift+Escape", "F5", "A+B", "Ctrl+Shift", "Ctrl+", "ctrl+alt+k", "Win+X",
            "Ctrl+Alt+Shift+",
        ];
        var shortcuts = new JsonArray();
        foreach (string candidate in shortcutCases)
        {
            bool ok = AiShortcut.TryValidate(candidate, out string error);
            shortcuts.Add(new JsonObject
            {
                ["shortcut"] = candidate,
                ["ok"] = ok,
                ["error"] = error
            });
        }

        var catalogJson = new JsonObject
        {
            ["tools"] = items,
            ["categoryFilters"] = new JsonArray(["All", "Capture", "Text", "Convert", "System", "Web"]),
            ["filters"] = filters,
        };
        Emit("toolbox-catalog.json", "toolbox-catalog", catalogJson,
            "ToolboxService.GetTools");
        var shortcutJson = new JsonObject
        {
            ["shortcuts"] = shortcuts,
            ["defaultShortcut"] = AiShortcut.Default,
            ["pickToolStatus"] = "Pick a tool to run it.",
            ["shortcutClearedStatus"] =
                "Shortcut cleared. Capture & Act still works from its tile and the Home strip.",
            ["restoredToolsStatus"] = "All hidden tools restored.",
            ["localToolRefusal"] = "This local tool opens its own panel; launch it from AI Tools.",
        };
        Emit("toolbox-shortcuts.json", "toolbox-shortcuts", shortcutJson,
            "AiShortcut.TryValidate");
    }

    private static ToolboxLayoutEntry Entry(
        string id, string title, ToolboxLayoutKind kind, bool enabled) =>
        new() { Id = id, Title = title, Icon3DKey = "Icon", Kind = kind, Enabled = enabled };

    [Fact]
    public async Task Toolbox_layout_vectors_match_committed_golden_file()
    {
        string temp = Path.Combine(Path.GetTempPath(), "fpm-layout-golden-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(temp);
        try
        {
            string layoutPath = Path.Combine(temp, "toolbox.layout.json");
            var service = new ToolboxLayoutService(layoutPath);
            IReadOnlyList<ToolboxLayoutEntry> layout = service.Layout;
            var entries = new JsonArray();
            foreach (ToolboxLayoutEntry entry in layout)
            {
                entries.Add(new JsonObject
                {
                    ["id"] = entry.Id,
                    ["title"] = entry.Title,
                    ["icon"] = entry.Icon3DKey,
                    ["enabled"] = entry.Enabled,
                    ["kind"] = entry.Kind.ToString(),
                    ["status"] = entry.Status
                });
            }

            ToolboxLayoutEntry[] custom =
            [
                Entry("metric_ram", "RAM", ToolboxLayoutKind.Metric, false),
                Entry("metric_battery", "Battery", ToolboxLayoutKind.Metric, true),
                Entry("metric_temperature", "Temperature", ToolboxLayoutKind.Metric, true),
                Entry("metric_cpu", "CPU", ToolboxLayoutKind.Metric, true),
                Entry("metric_gpu", "GPU", ToolboxLayoutKind.Metric, false),
                Entry("action_boost", "Boost", ToolboxLayoutKind.Action, true),
                Entry("tool_screenshot", "Screenshot", ToolboxLayoutKind.Tool, false),
                Entry("tool_notepad", "Notepad", ToolboxLayoutKind.Tool, true),
            ];
            var previews = new JsonArray();
            foreach ((string name, ToolboxLayoutEntry[] set) in new[]
                     {
                         ("default", layout.ToArray()),
                         ("custom", custom),
                         ("none", custom.Select(entry => Entry(entry.Id, entry.Title, entry.Kind, false)).ToArray()),
                     })
            {
                previews.Add(new JsonObject
                {
                    ["case"] = name,
                    ["preview"] = ToolbarLayoutRules.BuildPreview(set),
                    ["lines"] = ToolbarLayoutRules.EnabledLineCount(set)
                });
            }

            ToolboxLayoutEntry cpu = Entry("metric_cpu", "CPU", ToolboxLayoutKind.Metric, true);
            ToolboxLayoutEntry gpu = Entry("metric_gpu", "GPU", ToolboxLayoutKind.Metric, true);
            ToolboxLayoutEntry ram = Entry("metric_ram", "RAM", ToolboxLayoutKind.Metric, true);
            var canEnable = new JsonArray
            {
                new JsonObject { ["case"] = "ram", ["expected"] = ToolbarLayoutRules.CanEnableMetric(custom, ram) },
                new JsonObject { ["case"] = "third_line_cpu", ["expected"] = ToolbarLayoutRules.CanEnableMetric(custom, cpu) },
                new JsonObject { ["case"] = "fourth_line_gpu", ["expected"] = ToolbarLayoutRules.CanEnableMetric(custom, gpu) },
                new JsonObject
                {
                    ["case"] = "non_metric",
                    ["expected"] = ToolbarLayoutRules.CanEnableMetric(custom, Entry("tool_x", "X", ToolboxLayoutKind.Tool, true))
                },
            };

            async Task<bool> TryImport(string name, ToolboxLayoutFile? file)
            {
                if (file is null)
                {
                    return await service.ImportAsync(Path.Combine(temp, "missing.json"));
                }
                string importPath = Path.Combine(temp, name);
                File.WriteAllText(importPath, JsonSerializer.Serialize(file));
                return await service.ImportAsync(importPath);
            }

            bool valid = await TryImport("valid.json", new ToolboxLayoutFile
            {
                Version = 1,
                Entries = layout.Reverse().Select(entry =>
                {
                    ToolboxLayoutEntry copy = service.Layout.First(item => item.Id == entry.Id);
                    return new ToolboxLayoutEntry
                    {
                        Id = copy.Id, Title = "Renamed", Icon3DKey = "Other",
                        Kind = ToolboxLayoutKind.Tool, Enabled = copy.Id == "metric_ram" ? false : copy.Enabled
                    };
                }).ToList()
            });
            ToolboxLayoutEntry? afterImport = service.Layout.FirstOrDefault(entry => entry.Id == "metric_ram");
            bool partial = await TryImport("partial.json", new ToolboxLayoutFile
            {
                Version = 1,
                Entries = new List<ToolboxLayoutEntry> { layout[0], layout[1] }
            });
            bool duplicates = await TryImport("dupes.json", new ToolboxLayoutFile
            {
                Version = 1,
                Entries = layout.Take(8).Append(layout[0]).ToList()
            });
            bool wrongVersion = await TryImport("v2.json", new ToolboxLayoutFile
            {
                Version = 2,
                Entries = layout.ToList()
            });
            bool missing = await TryImport("none.json", null);

            var imports = new JsonArray
            {
                new JsonObject
                {
                    ["case"] = "valid_reordered",
                    ["imported"] = valid,
                    ["ramEnabled"] = afterImport?.Enabled ?? true,
                    ["ramTitle"] = afterImport?.Title ?? "",
                    ["ramIcon"] = afterImport?.Icon3DKey ?? "",
                    ["ramKind"] = afterImport?.Kind.ToString() ?? ""
                },
                new JsonObject { ["case"] = "partial", ["imported"] = partial },
                new JsonObject { ["case"] = "duplicate", ["imported"] = duplicates },
                new JsonObject { ["case"] = "wrong_version", ["imported"] = wrongVersion },
                new JsonObject { ["case"] = "missing_file", ["imported"] = missing },
            };

            var expectedJson = new JsonObject
            {
                ["maximumLines"] = ToolbarLayoutRules.MaximumLines,
                ["defaultLayout"] = entries,
                ["previews"] = previews,
                ["canEnable"] = canEnable,
                ["imports"] = imports,
                ["resetStatus"] = "Toolbox layout reset to defaults.",
                ["importOkStatus"] = "Toolbox layout imported.",
                ["importUnavailableStatus"] = "Layout import unavailable: choose a valid exported layout.",
            };
            Emit("toolbox-layout.json", "toolbox-layout", expectedJson,
                "ToolboxLayoutService");
        }
        finally
        {
            Directory.Delete(temp, recursive: true);
        }
    }


    private sealed class NoOpLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null) { }
        public void OpenUri(string uri) { }
        public void OpenFolder(string path) { }
    }

    private sealed class NoOpLogger : IAppLogger
    {
        public string LogFilePath => string.Empty;
        public void Info(string message) { }
        public void Error(string message, Exception? exception = null) { }
    }
}
