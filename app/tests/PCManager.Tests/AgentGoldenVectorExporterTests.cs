// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Text.Json.Nodes;
using PCManager.Core.Agents;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-08: emits the Agents pure logic vectors from the C# oracle
/// (`AgentCatalog`, `AgentModels`, `SandboxPolicy`) and fails on a mismatch.
/// All expected string values come from the C# oracle itself; the Rust port must match them.
/// </summary>
public sealed partial class AgentGoldenVectorExporterTests
{
    [Fact]
    public void Agents_vectors_match_committed_golden_file()
    {
        var catalog = new JsonArray();
        foreach (AiAgentDefinition definition in AgentCatalog.Definitions)
        {
            var entry = new JsonObject
            {
                ["Id"] = definition.Id,
                ["Name"] = definition.Name,
                ["Category"] = definition.Category.ToString(),
                ["CacheRuleId"] = definition.CacheRuleId ?? ""
            };
            var exePaths = new JsonArray();
            foreach (string p in definition.ExecutablePaths) exePaths.Add(AgentCatalog.RedactPath(p));
            entry["ExecutablePaths"] = exePaths;
            var procNames = new JsonArray();
            foreach (string p in definition.ProcessNames) procNames.Add(p);
            entry["ProcessNames"] = procNames;
            var dataRoots = new JsonArray();
            foreach (string p in definition.DataRoots) dataRoots.Add(AgentCatalog.RedactPath(p));
            entry["DataRoots"] = dataRoots;
            var cacheRoots = new JsonArray();
            foreach (string p in definition.CacheRoots) cacheRoots.Add(AgentCatalog.RedactPath(p));
            entry["CacheRoots"] = cacheRoots;
            catalog.Add(entry);
        }

        var matchesStartup = new JsonArray
        {
            MatchStartup("cursor", new StartupApp
            {
                Name = "Cursor",
                Command = @"C:\Users\person\AppData\Local\Programs\cursor\Cursor.exe --startup"
            }, true),
            MatchStartup("cursor", new StartupApp
            {
                Name = "Unrelated label",
                Command = @"C:\Users\person\AppData\Local\Programs\cursor\Cursor.exe"
            }, true),
            MatchStartup("cursor", new StartupApp
            {
                Name = "Spotify",
                Command = @"C:\Users\person\AppData\Roaming\Spotify\Spotify.exe"
            }, false)
        };

        var agentForStartup = new JsonArray
        {
            AgentForStartup(new StartupApp
            {
                Name = "Cursor",
                Command = @"C:\Users\person\AppData\Local\Programs\cursor\Cursor.exe"
            }, "cursor"),
            AgentForStartup(new StartupApp
            {
                Name = "Spotify",
                Command = @"C:\Users\person\AppData\Roaming\Spotify\Spotify.exe"
            }, "")
        };

        var isOverBudget = new JsonArray
        {
            OverBudget(3L * 1024 * 1024 * 1024, 2L * 1024 * 1024 * 1024, true),
            OverBudget(1L * 1024 * 1024 * 1024, 2L * 1024 * 1024 * 1024, false),
            OverBudget(2L * 1024 * 1024 * 1024, 2L * 1024 * 1024 * 1024, false),
            OverBudget(0L, 0L, false)
        };

        var sandboxPolicy = new JsonArray
        {
            Sandbox("Core", false),
            Sandbox("Professional", false),
            Sandbox("Professional", true),
            Sandbox("", false)
        };

        var buildSandboxConfiguration = new JsonArray
        {
            new JsonObject
            {
                ["options"] = new JsonObject
                {
                    ["readOnlyFolders"] = true,
                    ["networking"] = false,
                    ["clipboard"] = false,
                    ["videoGpu"] = false,
                    ["folders"] = new JsonArray
                    {
                        new JsonObject
                        {
                            ["hostFolder"] = @"C:\AgentData",
                            ["sandboxFolder"] = @"C:\Users\WDAGUtilityAccount\Desktop\Data",
                            ["readOnly"] = true
                        }
                    },
                    ["launchCommand"] = @"cmd.exe /c start """" ""C:\Users\WDAGUtilityAccount\Desktop\Agent\Agent.exe"""
                },
                ["result"] = AgentCatalog.BuildSandboxConfiguration(new SandboxOptions(
                    true,
                    false,
                    false,
                    false,
                    new[]
                    {
                        new SandboxMappedFolder(
                            @"C:\AgentData",
                            @"C:\Users\WDAGUtilityAccount\Desktop\Data",
                            true)
                    },
                    @"cmd.exe /c start """" ""C:\Users\WDAGUtilityAccount\Desktop\Agent\Agent.exe"""))
            },
            new JsonObject
            {
                ["options"] = new JsonObject
                {
                    ["readOnlyFolders"] = true,
                    ["networking"] = false,
                    ["clipboard"] = false,
                    ["videoGpu"] = false,
                    ["folders"] = new JsonArray(),
                    ["launchCommand"] = ""
                },
                ["result"] = AgentCatalog.BuildSandboxConfiguration(new SandboxOptions())
            }
        };

        var redactPath = new JsonArray
        {
            RedactPath(
                @"C:\Users\person\agent-config"),
            RedactPath(
                @"C:\Users\person\AppData\Local\Programs\cursor\cache"),
            RedactPath(
                @"C:\Program Files\Microsoft VS Code\Code.exe"),
            RedactPath("")
        };

        var aiAgentInfo = new JsonArray
        {
            AgentInfo("cursor", "Cursor", AgentCategory.Ide,
                isInstalled: true, versionText: "1.2.3", isRunning: true, processCount: 1,
                cacheBytes: 3L * 1024 * 1024 * 1024, cacheRuleId: "ai.cursor", startupCount: 1),
            AgentInfo("cursor", "Cursor", AgentCategory.Ide,
                isInstalled: false, versionText: "1.2.3", isRunning: false, processCount: 0,
                cacheBytes: 0L, cacheRuleId: "", startupCount: 0),
            AgentInfo("ollama", "Ollama", AgentCategory.LocalModel,
                isInstalled: true, versionText: "0.5.0", isRunning: true, processCount: 2,
                cacheBytes: 512L * 1024 * 1024, cacheRuleId: "", startupCount: 0)
        };

        var agentStartupFootprint = new JsonArray
        {
            StartupFootprint("Cursor", "Cursor", "Startup entry", true, "HKCU Run"),
            StartupFootprint("Spotify", "Spotify", "Task", false, "HKLM Run")
        };

        var agentFolderFootprint = new JsonArray
        {
            FolderFootprint("Cursor", @"C:\Users\person\.cursor\cache", 4096L, true),
            FolderFootprint("Cursor", @"C:\Users\person\agent-config", 8192L, false)
        };

        var agentPortFootprint = new JsonArray
        {
            PortFootprint(11434, "TCP", "ollama", 1234),
            PortFootprint(8080, "TCP", "Code", 9999)
        };

        var agentFootprintReport = new JsonArray
        {
            FootprintReport("2026-01-15T09:30:00Z", "Core"),
            FootprintReport("2026-01-15T09:30:00Z", "Professional"),
            FootprintReport("0001-01-01T00:00:00Z", "Unavailable")
        };

        var agentDiscoveryResult = new JsonArray
        {
            DiscoveryResult(1, 0, 512L * 1024 * 1024),
            DiscoveryResult(0, 0, 0L),
            DiscoveryResult(3, 2, 3L * 1024 * 1024 * 1024 + 512L * 1024 * 1024)
        };

        Emit("agents-catalog.json", "catalog", new JsonObject
        {
            ["catalog"] = catalog,
            ["matchesStartup"] = matchesStartup,
            ["agentForStartup"] = agentForStartup,
            ["isOverBudget"] = isOverBudget
        });
        Emit("agents-sandbox.json", "sandbox", new JsonObject
        {
            ["sandboxPolicy"] = sandboxPolicy,
            ["buildSandboxConfiguration"] = buildSandboxConfiguration
        });
        Emit("agents-models.json", "models", new JsonObject
        {
            ["redactPath"] = redactPath,
            ["aiAgentInfo"] = aiAgentInfo,
            ["agentStartupFootprint"] = agentStartupFootprint,
            ["agentFolderFootprint"] = agentFolderFootprint,
            ["agentPortFootprint"] = agentPortFootprint
        });
        Emit("agents-report.json", "report", new JsonObject
        {
            ["agentFootprintReport"] = agentFootprintReport,
            ["agentDiscoveryResult"] = agentDiscoveryResult
        });
    }

    private static void Emit(string fileName, string area, JsonObject expected)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = "AgentCatalog, AgentModels, SandboxPolicy"
        };
        GoldenVectorExportIo.ExportOrCompare(
            fileName,
            GoldenVectorExportIo.ArrayJson(vector));
    }
}
