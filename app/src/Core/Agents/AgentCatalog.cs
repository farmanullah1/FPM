// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Xml.Linq;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.Core.Agents;

/// <summary>
/// The fixed V8-16 catalog and the pure rules behind it. Nothing here touches agent files; the
/// service only checks these locations and measures sizes. No path is invented at runtime.
/// </summary>
public static class AgentCatalog
{
    public const long DefaultCacheBudgetBytes = 2L * 1024 * 1024 * 1024;

    private static readonly string LocalAppData =
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);

    private static readonly string RoamingAppData =
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);

    private static readonly string UserProfile =
        Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);

    private static readonly string ProgramFiles =
        Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);

    public static IReadOnlyList<AiAgentDefinition> Definitions { get; } = new[]
    {
        Define("antigravity", "Antigravity", AgentCategory.Ide,
            new[] { LocalAppData + @"\Programs\Antigravity\Antigravity.exe" },
            new[] { "Antigravity" },
            new[] { RoamingAppData + @"\Antigravity", UserProfile + @"\.antigravity", UserProfile + @"\.antigravity-ide" },
            new[] { RoamingAppData + @"\Antigravity" }, "ai.antigravity"),
        Define("freebuff", "Freebuff", AgentCategory.Agent,
            new[] { LocalAppData + @"\Programs\Freebuff\Freebuff.exe", LocalAppData + @"\Freebuff\Freebuff.exe" },
            new[] { "Freebuff", "freebuff" },
            new[] { RoamingAppData + @"\Freebuff", UserProfile + @"\.freebuff" },
            new[] { RoamingAppData + @"\Freebuff" }, "ai.freebuff"),
        Define("omnirush", "Omnirush", AgentCategory.Agent,
            new[] { LocalAppData + @"\Programs\Omnirush\Omnirush.exe", LocalAppData + @"\Programs\omnirush\omnirush.exe" },
            new[] { "Omnirush", "omnirush" },
            new[] { RoamingAppData + @"\Omnirush", RoamingAppData + @"\omnirush", UserProfile + @"\.omnirush" },
            Array.Empty<string>(), null),
        Define("cursor", "Cursor", AgentCategory.Ide,
            new[] { LocalAppData + @"\Programs\cursor\Cursor.exe", LocalAppData + @"\Programs\Cursor\Cursor.exe" },
            new[] { "Cursor" },
            new[] { RoamingAppData + @"\Cursor", UserProfile + @"\.cursor" },
            new[] { RoamingAppData + @"\Cursor" }, "ai.cursor"),
        Define("vscode", "Visual Studio Code", AgentCategory.Ide,
            new[] { LocalAppData + @"\Programs\Microsoft VS Code\Code.exe", ProgramFiles + @"\Microsoft VS Code\Code.exe" },
            new[] { "Code" },
            new[] { RoamingAppData + @"\Code", RoamingAppData + @"\Code - Insiders" },
            new[] { RoamingAppData + @"\Code", RoamingAppData + @"\Code - Insiders" }, "ai.vscode"),
        Define("windsurf", "Windsurf", AgentCategory.Ide,
            new[] { LocalAppData + @"\Programs\Windsurf\Windsurf.exe" },
            new[] { "Windsurf" },
            new[] { RoamingAppData + @"\Windsurf", UserProfile + @"\.windsurf" },
            new[] { RoamingAppData + @"\Windsurf" }, "ai.windsurf"),
        Define("claude", "Claude", AgentCategory.DesktopAssistant,
            new[] { LocalAppData + @"\AnthropicClaude\claude.exe", LocalAppData + @"\Programs\Claude\Claude.exe" },
            new[] { "claude", "Claude" },
            new[] { RoamingAppData + @"\Claude" },
            Array.Empty<string>(), null),
        Define("chatgpt", "ChatGPT", AgentCategory.DesktopAssistant,
            new[] { LocalAppData + @"\Programs\ChatGPT\ChatGPT.exe" },
            new[] { "ChatGPT" },
            new[] { RoamingAppData + @"\ChatGPT" },
            Array.Empty<string>(), null),
        Define("ollama", "Ollama", AgentCategory.LocalModel,
            new[] { LocalAppData + @"\Programs\Ollama\ollama app.exe", LocalAppData + @"\Programs\Ollama\ollama.exe" },
            new[] { "ollama app", "ollama" },
            new[] { UserProfile + @"\.ollama\models", LocalAppData + @"\Ollama" },
            new[] { LocalAppData + @"\Ollama" }, null),
        Define("lmstudio", "LM Studio", AgentCategory.LocalModel,
            new[] { LocalAppData + @"\Programs\LM Studio\LM Studio.exe" },
            new[] { "LM Studio" },
            new[] { UserProfile + @"\.lmstudio\models", UserProfile + @"\.cache\lm-studio\models" },
            Array.Empty<string>(), null)
    };

    private static AiAgentDefinition Define(
        string id,
        string name,
        AgentCategory category,
        string[] executables,
        string[] processes,
        string[] dataRoots,
        string[] cacheRoots,
        string? cacheRuleId) =>
        new(id, name, category, executables, processes, dataRoots, cacheRoots, cacheRuleId);

    public static AiAgentDefinition? Find(string id) => Definitions.FirstOrDefault(definition =>
        string.Equals(definition.Id, id, StringComparison.OrdinalIgnoreCase));

    /// <summary>True when a Run key, Startup folder entry or task belongs to this agent.</summary>
    public static bool MatchesStartup(AiAgentDefinition definition, StartupApp startup)
    {
        ArgumentNullException.ThrowIfNull(definition);
        ArgumentNullException.ThrowIfNull(startup);

        if (Contains(startup.Name, definition.Name))
        {
            return true;
        }

        return definition.ExecutablePaths.Any(path =>
                   startup.Command.Contains(Path.GetFileName(path), StringComparison.OrdinalIgnoreCase))
               || definition.DataRoots.Any(root =>
                   startup.Command.Contains(root, StringComparison.OrdinalIgnoreCase));
    }

    public static AiAgentDefinition? AgentForStartup(StartupApp startup) =>
        Definitions.FirstOrDefault(definition => MatchesStartup(definition, startup));

    public static bool IsOverBudget(long cacheBytes, long budgetBytes) =>
        budgetBytes > 0 && cacheBytes > budgetBytes;

    /// <summary>
    /// Two-cube card options are real .wsb settings. The builder emits only documented Sandbox
    /// features; the service still refuses to launch when Windows does not expose the feature.
    /// </summary>
    public static string BuildSandboxConfiguration(SandboxOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);

        var mapped = new XElement("MappedFolders");

        foreach (SandboxMappedFolder folder in options.MappedFolders)
        {
            mapped.Add(new XElement("MappedFolder",
                new XElement("HostFolder", folder.HostFolder),
                new XElement("SandboxFolder", folder.SandboxFolder),
                new XElement("ReadOnly", folder.ReadOnly ? "true" : "false")));
        }

        var document = new XDocument(
            new XDeclaration("1.0", "utf-8", null),
            new XElement("Configuration",
                new XElement("VGpu", options.VideoGpu ? "Enable" : "Disable"),
                new XElement("Networking", options.Networking ? "Enable" : "Disable"),
                new XElement("ClipboardRedirection", options.Clipboard ? "Enable" : "Disable"),
                mapped,
                string.IsNullOrWhiteSpace(options.LaunchCommand)
                    ? null
                    : new XElement("LogonCommand", new XElement("Command", options.LaunchCommand))));

        return document.ToString();
    }

    /// <summary>Redacts every known machine-specific prefix; only folder paths reach the report.</summary>
    public static string RedactPath(string path)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return "Unavailable";
        }

        string value = path;
        value = ReplacePrefix(value, UserProfile, "%USERPROFILE%");
        value = ReplacePrefix(value, LocalAppData, "%LOCALAPPDATA%");
        value = ReplacePrefix(value, RoamingAppData, "%APPDATA%");
        value = ReplacePrefix(value, ProgramFiles, "%PROGRAMFILES%");
        return value;
    }

    public static string BuildMarkdown(AgentFootprintReport report, SandboxAvailability sandbox)
    {
        ArgumentNullException.ThrowIfNull(report);
        ArgumentNullException.ThrowIfNull(sandbox);

        var text = new StringBuilder();
        text.AppendLine("# Agent footprint report");
        text.AppendLine();
        text.AppendLine($"- {report.MeasuredText}");
        text.AppendLine($"- Windows edition: {report.Edition}");
        text.AppendLine($"- Windows Sandbox: {sandbox.StatusText}");
        text.AppendLine($"- Measured folder footprint: {ByteFormatter.Format(report.TotalBytes)}");
        text.AppendLine();

        text.AppendLine("## Detected AI agents and IDEs");
        text.AppendLine();
        text.AppendLine("| Name | Kind | Version | Running | Cache | Startup |");
        text.AppendLine("| --- | --- | --- | --- | --- | --- |");

        foreach (AiAgentInfo agent in report.Agents)
        {
            text.AppendLine($"| {agent.Name} | {agent.CategoryText} | {agent.VersionDisplay} | " +
                            $"{agent.RunningText} | {agent.CacheText} | {agent.StartupText} |");
        }

        text.AppendLine();
        text.AppendLine("## Starts with Windows");
        text.AppendLine();
        AppendStartup(text, report.StartupEntries);

        text.AppendLine();
        text.AppendLine("## Scheduled tasks owned by agents");
        text.AppendLine();
        AppendStartup(text, report.ScheduledTasks);

        text.AppendLine();
        text.AppendLine("## Folders they write to (sizes only)");
        text.AppendLine();

        if (report.Folders.Count == 0)
        {
            text.AppendLine("No supported data or cache folder was found.");
        }

        foreach (AgentFolderFootprint folder in report.Folders)
        {
            text.AppendLine($"- {folder.Agent} · {folder.KindText} · `{folder.RedactedPath}` · {folder.SizeText}");
        }

        text.AppendLine();
        text.AppendLine("## Local listening ports owned by agent processes");
        text.AppendLine();

        if (report.Ports.Count == 0)
        {
            text.AppendLine("No listening port owned by a detected agent process was found.");
        }

        foreach (AgentPortFootprint port in report.Ports)
        {
            text.AppendLine($"- {port.Protocol} {port.Port} · {port.ProcessName} (PID {port.ProcessId})");
        }

        if (report.Notes.Count > 0)
        {
            text.AppendLine();
            text.AppendLine("## Notes");
            text.AppendLine();

            foreach (string note in report.Notes)
            {
                text.AppendLine($"- {note}");
            }
        }

        text.AppendLine();
        text.AppendLine("> Privacy: this report reads startup registrations, task names, folder sizes and ");
        text.AppendLine("> listening-port ownership. It never reads configuration files, tokens, credentials, ");
        text.AppendLine("> chat history or file contents, and it never uploads anything.");
        return text.ToString();
    }

    private static void AppendStartup(StringBuilder text, IReadOnlyList<AgentStartupFootprint> rows)
    {
        if (rows.Count == 0)
        {
            text.AppendLine("None found.");
            return;
        }

        foreach (AgentStartupFootprint row in rows)
        {
            text.AppendLine($"- {row.Agent} · {row.Name} · {row.Source} · " +
                            (row.IsEnabled ? "enabled" : "disabled"));
        }
    }

    private static bool Contains(string? value, string needle) =>
        !string.IsNullOrWhiteSpace(value)
        && value.Contains(needle, StringComparison.OrdinalIgnoreCase);

    private static string ReplacePrefix(string value, string prefix, string replacement)
    {
        if (string.IsNullOrWhiteSpace(prefix))
        {
            return value;
        }

        return value.Replace(prefix, replacement, StringComparison.OrdinalIgnoreCase);
    }
}

/// <summary>Pure Windows-edition and feature decision, kept testable without a desktop.</summary>
public static class SandboxPolicy
{
    public static SandboxAvailability Evaluate(string? edition, bool sandboxExecutableExists)
    {
        string label = string.IsNullOrWhiteSpace(edition) ? "Unavailable" : edition.Trim();

        if (string.IsNullOrWhiteSpace(edition))
        {
            return new SandboxAvailability(
                SandboxAvailabilityState.Unknown,
                label,
                sandboxExecutableExists,
                "Windows did not expose its edition, so FPM cannot verify Windows Sandbox.",
                "Open Windows Features to check whether Windows Sandbox is available on this PC.");
        }

        bool home = label.Contains("Home", StringComparison.OrdinalIgnoreCase)
                    || label.Equals("Core", StringComparison.OrdinalIgnoreCase)
                    || label.Equals("CoreSingleLanguage", StringComparison.OrdinalIgnoreCase);

        if (home)
        {
            return new SandboxAvailability(
                SandboxAvailabilityState.HomeEdition,
                label,
                false,
                "Windows Sandbox is not available on Windows Home. FPM will not pretend to deploy one.",
                "Use a disposable virtual machine for risky agent work, or move to Windows Pro, " +
                "Enterprise or Education. FPM does not enable Windows features or restart the PC.");
        }

        if (!sandboxExecutableExists)
        {
            return new SandboxAvailability(
                SandboxAvailabilityState.FeatureOff,
                label,
                false,
                "Windows Sandbox is supported by this edition, but its optional feature is off.",
                "FPM can enable the optional feature with your confirmation, or open Windows Features " +
                "for a manual tick. Either way, restart Windows before using the sandbox.");
        }

        return new SandboxAvailability(
            SandboxAvailabilityState.Available,
            label,
            true,
            "Windows Sandbox is enabled; FPM can generate a read-only .wsb and launch it.",
            "The sandbox uses a disposable Windows environment. Mapped host folders are read-only by default.");
    }
}
