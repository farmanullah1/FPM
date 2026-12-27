// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Globalization;
using System.Text.Json.Nodes;
using PCManager.Core.Agents;
using PCManager.Core.Models;

namespace PCManager.Tests;

public sealed partial class AgentGoldenVectorExporterTests
{
    private static JsonObject MatchStartup(string agentId, StartupApp startup, bool expected)
    {
        AiAgentDefinition? definition = AgentCatalog.Find(agentId);
        return new JsonObject
        {
            ["agentId"] = agentId,
            ["startupName"] = startup.Name,
            ["startupCommand"] = startup.Command,
            ["matches"] = AgentCatalog.MatchesStartup(definition!, startup),
            ["expected"] = expected
        };
    }

    private static JsonObject AgentForStartup(StartupApp startup, string expectedId)
    {
        AiAgentDefinition? definition = AgentCatalog.AgentForStartup(startup);
        return new JsonObject
        {
            ["startupName"] = startup.Name,
            ["startupCommand"] = startup.Command,
            ["agentId"] = definition?.Id ?? "",
            ["expected"] = expectedId
        };
    }

    private static JsonObject OverBudget(long cacheBytes, long budgetBytes, bool expected)
    {
        return new JsonObject
        {
            ["cacheBytes"] = cacheBytes,
            ["budgetBytes"] = budgetBytes,
            ["overBudget"] = AgentCatalog.IsOverBudget(cacheBytes, budgetBytes),
            ["expected"] = expected
        };
    }

    private static JsonObject Sandbox(string edition, bool executableExists)
    {
        SandboxAvailability availability = SandboxPolicy.Evaluate(edition, executableExists);
        return new JsonObject
        {
            ["edition"] = edition,
            ["sandboxExecutableExists"] = executableExists,
            ["state"] = availability.State.ToString(),
            ["isAvailable"] = availability.IsAvailable,
            ["statusText"] = availability.StatusText,
            ["reason"] = availability.Reason,
            ["guidance"] = availability.Guidance
        };
    }

    private static JsonObject RedactPath(string path)
    {
        return new JsonObject
        {
            ["path"] = path,
            ["redacted"] = AgentCatalog.RedactPath(path)
        };
    }

    private static JsonObject AgentInfo(string id, string name, AgentCategory category,
        bool isInstalled, string versionText, bool isRunning, int processCount,
        long cacheBytes, string? cacheRuleId, int startupCount)
    {
        AiAgentInfo info = new()
        {
            Id = id,
            Name = name,
            Category = category,
            IsInstalled = isInstalled,
            ExecutablePath = @"C:\Apps\Cursor.exe",
            VersionText = versionText,
            IsRunning = isRunning,
            ProcessCount = processCount,
            CacheBytes = cacheBytes,
            CacheRuleId = cacheRuleId ?? "",
            StartupCount = startupCount,
            DataRootCount = 1
        };

        return new JsonObject
        {
            ["id"] = id,
            ["name"] = name,
            ["category"] = category.ToString(),
            ["isInstalled"] = isInstalled,
            ["versionText"] = versionText,
            ["isRunning"] = isRunning,
            ["processCount"] = processCount,
            ["cacheBytes"] = cacheBytes,
            ["cacheRuleId"] = cacheRuleId ?? "",
            ["startupCount"] = startupCount,
            ["categoryText"] = info.CategoryText,
            ["versionDisplay"] = info.VersionDisplay,
            ["runningText"] = info.RunningText,
            ["cacheText"] = info.CacheText,
            ["startupText"] = info.StartupText,
            ["statusText"] = info.StatusText,
            ["canCleanCache"] = info.CanCleanCache
        };
    }

    private static JsonObject StartupFootprint(string agent, string name, string kind,
        bool isEnabled, string source)
    {
        AgentStartupFootprint row = new(agent, name, kind, isEnabled, source);
        return new JsonObject
        {
            ["agent"] = agent,
            ["name"] = name,
            ["kind"] = kind,
            ["isEnabled"] = isEnabled,
            ["source"] = source,
            ["displayText"] = row.DisplayText
        };
    }

    private static JsonObject FolderFootprint(string agent, string path, long bytes, bool isCache)
    {
        AgentFolderFootprint folder = new()
        {
            Agent = agent,
            Path = path,
            Bytes = bytes,
            IsCache = isCache
        };
        return new JsonObject
        {
            ["agent"] = agent,
            ["path"] = path,
            ["bytes"] = bytes,
            ["isCache"] = isCache,
            ["sizeText"] = folder.SizeText,
            ["kindText"] = folder.KindText,
            ["redactedPath"] = folder.RedactedPath,
            ["automationName"] = folder.AutomationName
        };
    }

    private static JsonObject PortFootprint(int port, string protocol, string processName, int processId)
    {
        AgentPortFootprint footprint = new(port, protocol, processName, processId);
        return new JsonObject
        {
            ["port"] = port,
            ["protocol"] = protocol,
            ["processName"] = processName,
            ["processId"] = processId,
            ["displayText"] = footprint.DisplayText
        };
    }

    private static JsonObject FootprintReport(string measuredUtc, string edition)
    {
        var report = new AgentFootprintReport
        {
            MeasuredUtc = DateTime.Parse(measuredUtc, null, DateTimeStyles.RoundtripKind),
            Edition = edition
        };

        return new JsonObject
        {
            ["measuredUtc"] = measuredUtc,
            ["edition"] = edition,
            ["totalBytes"] = report.TotalBytes,
            ["totalText"] = report.TotalText,
            ["measuredText"] = report.MeasuredText
        };
    }

    private static JsonObject DiscoveryResult(int installedCount, int runningCount, long cacheBytes)
    {
        var agents = new List<AiAgentInfo>();
        for (int i = 0; i < installedCount; i++)
        {
            agents.Add(new AiAgentInfo
            {
                Id = $"agent-{i}",
                Name = $"Agent {i}",
                Category = AgentCategory.Agent,
                IsInstalled = true,
                IsRunning = i < runningCount,
                CacheBytes = i == 0 ? cacheBytes : 0L
            });
        }

        var result = new AgentDiscoveryResult { Agents = agents };
        return new JsonObject
        {
            ["installedCount"] = result.InstalledCount,
            ["runningCount"] = result.RunningCount,
            ["cacheBytes"] = result.CacheBytes
        };
    }
}
