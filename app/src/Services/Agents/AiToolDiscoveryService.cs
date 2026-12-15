// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Agents;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Agents;

/// <summary>
/// V8-16: one read-only discovery pass over the fixed catalog. Startup registrations come from the
/// existing StartupManager, versions from the executable's Win32 metadata, folder bytes from
/// enumeration, and ports from the Windows netstat table. No agent configuration is opened.
/// </summary>
public sealed class AiToolDiscoveryService : IAiToolDiscoveryService
{
    private readonly IStartupManager _startup;
    private readonly IAppLogger _logger;

    public AiToolDiscoveryService(IStartupManager startup, IAppLogger logger)
    {
        _startup = startup;
        _logger = logger;
    }

    public Task<AgentDiscoveryResult> DiscoverAsync(
        bool includeFootprint = true,
        CancellationToken cancellationToken = default) =>
        Task.Run(() => Discover(includeFootprint, cancellationToken), cancellationToken);

    public async Task<string> ExportMarkdownAsync(
        AgentFootprintReport report,
        SandboxAvailability sandbox,
        string destinationPath,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(report);
        ArgumentNullException.ThrowIfNull(sandbox);

        if (string.IsNullOrWhiteSpace(destinationPath))
        {
            throw new ArgumentException("A destination path is required.", nameof(destinationPath));
        }

        string fullPath = Path.GetFullPath(destinationPath);
        string? directory = Path.GetDirectoryName(fullPath);

        if (!string.IsNullOrWhiteSpace(directory))
        {
            Directory.CreateDirectory(directory);
        }

        await File.WriteAllTextAsync(
            fullPath,
            AgentCatalog.BuildMarkdown(report, sandbox),
            cancellationToken).ConfigureAwait(false);

        return fullPath;
    }

    private AgentDiscoveryResult Discover(bool includeFootprint, CancellationToken cancellationToken)
    {
        IReadOnlyDictionary<string, string> installed =
            ResolveInstalled(cancellationToken);

        IReadOnlyList<Process> processes = ReadProcesses();
        IReadOnlyList<StartupApp> startupApps = includeFootprint ? ReadStartup() : Array.Empty<StartupApp>();

        var agents = new List<AiAgentInfo>();
        var processNames = new Dictionary<int, string>();

        foreach (AiAgentDefinition definition in AgentCatalog.Definitions)
        {
            cancellationToken.ThrowIfCancellationRequested();

            string executable = installed.TryGetValue(definition.Id, out string? path)
                ? path
                : string.Empty;
            bool isInstalled = executable.Length > 0;

            List<Process> running = isInstalled
                ? processes.Where(process => MatchesProcess(definition, process)).ToList()
                : new List<Process>();

            foreach (Process process in running)
            {
                processNames[process.Id] = process.ProcessName;
            }

            int startupCount = startupApps.Count(app => AgentCatalog.MatchesStartup(definition, app));
            int dataRoots = definition.DataRoots.Count(Directory.Exists);
            long cacheBytes = isInstalled
                ? definition.CacheRoots.Distinct(StringComparer.OrdinalIgnoreCase)
                    .Sum(AgentInstallProbe.MeasureFolder)
                : 0;

            agents.Add(new AiAgentInfo
            {
                Id = definition.Id,
                Name = definition.Name,
                Category = definition.Category,
                IsInstalled = isInstalled,
                ExecutablePath = executable,
                VersionText = isInstalled ? AgentInstallProbe.ReadVersion(executable) : "Unavailable",
                IsRunning = running.Count > 0,
                ProcessCount = running.Count,
                CacheBytes = cacheBytes,
                CacheRuleId = definition.CacheRuleId ?? string.Empty,
                StartupCount = startupCount,
                DataRootCount = dataRoots
            });
        }

        foreach (Process process in processes)
        {
            process.Dispose();
        }

        string edition = AgentInstallProbe.ReadEdition();
        SandboxAvailability sandbox = SandboxPolicy.Evaluate(edition, AgentInstallProbe.SandboxExecutableExists());
        AgentFootprintReport report = includeFootprint
            ? BuildReport(agents, startupApps, processNames, edition)
            : new AgentFootprintReport { Edition = edition, Agents = agents };

        return new AgentDiscoveryResult
        {
            Agents = agents,
            Footprint = report,
            Sandbox = sandbox
        };
    }

    private IReadOnlyDictionary<string, string> ResolveInstalled(
        CancellationToken cancellationToken)
    {
        var installed = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

        foreach (AiAgentDefinition definition in AgentCatalog.Definitions)
        {
            cancellationToken.ThrowIfCancellationRequested();
            string? executable = AgentInstallProbe.ResolveExecutable(definition);

            if (executable is not null)
            {
                installed[definition.Id] = executable;
            }
        }

        return installed;
    }

    private IReadOnlyList<StartupApp> ReadStartup()
    {
        try
        {
            return _startup.GetStartupApps();
        }
        catch (Exception ex)
        {
            _logger.Error("Agent footprint could not read startup registrations.", ex);
            return Array.Empty<StartupApp>();
        }
    }

    private AgentFootprintReport BuildReport(
        IReadOnlyList<AiAgentInfo> agents,
        IReadOnlyList<StartupApp> startupApps,
        IReadOnlyDictionary<int, string> processNames,
        string edition)
    {
        var startup = new List<AgentStartupFootprint>();
        var tasks = new List<AgentStartupFootprint>();

        foreach (StartupApp app in startupApps)
        {
            AiAgentDefinition? agent = AgentCatalog.AgentForStartup(app);

            if (agent is null)
            {
                continue;
            }

            var row = new AgentStartupFootprint(
                agent.Name,
                app.Name,
                app.Source == StartupSource.TaskScheduler ? "Scheduled task" : "Startup entry",
                app.IsEnabled,
                DescribeSource(app.Source));

            if (app.Source == StartupSource.TaskScheduler)
            {
                tasks.Add(row);
            }
            else
            {
                startup.Add(row);
            }
        }

        var folders = new List<AgentFolderFootprint>();

        foreach (AiAgentInfo agent in agents.Where(row => row.IsInstalled))
        {
            AiAgentDefinition? definition = AgentCatalog.Find(agent.Id);

            if (definition is null)
            {
                continue;
            }

            var measured = new Dictionary<string, long>(StringComparer.OrdinalIgnoreCase);

            foreach (string root in definition.DataRoots
                         .Concat(definition.CacheRoots)
                         .Where(Directory.Exists)
                         .Distinct(StringComparer.OrdinalIgnoreCase))
            {
                if (!measured.TryGetValue(root, out long bytes))
                {
                    bytes = AgentInstallProbe.MeasureFolder(root);
                    measured[root] = bytes;
                }

                folders.Add(new AgentFolderFootprint
                {
                    Agent = agent.Name,
                    Path = root,
                    Bytes = bytes,
                    IsCache = definition.CacheRoots.Contains(root, StringComparer.OrdinalIgnoreCase)
                });
            }
        }

        IReadOnlyList<AgentPortFootprint> ports = AgentNetworkProbe.ReadListeningPorts(processNames);
        var notes = new List<string>();

        if (agents.All(agent => !agent.IsInstalled))
        {
            notes.Add("No supported AI agent or IDE install was detected in the catalog's fixed locations.");
        }

        AiAgentInfo? omnirush = agents.FirstOrDefault(agent => agent.Id == "omnirush");

        if (omnirush is { IsInstalled: true } && omnirush.CacheRuleId.Length == 0)
        {
            notes.Add("Omnirush: no documented disposable cache folder was found, so its state folders " +
                      "are reported but never cleaned.");
        }

        if (ports.Count == 0)
        {
            notes.Add("No listening TCP port was owned by a measured agent process at this snapshot.");
        }

        notes.Add("Folder sizes come from enumeration; no file name, configuration value or chat content " +
                  "is read or exported.");

        return new AgentFootprintReport
        {
            MeasuredUtc = DateTime.UtcNow,
            Edition = edition,
            Agents = agents,
            StartupEntries = startup,
            ScheduledTasks = tasks,
            Folders = folders
                .OrderByDescending(folder => folder.Bytes)
                .ThenBy(folder => folder.Agent, StringComparer.OrdinalIgnoreCase)
                .ToList(),
            Ports = ports,
            Notes = notes
        };
    }

    private static bool MatchesProcess(AiAgentDefinition definition, Process process)
    {
        try
        {
            return definition.ProcessNames.Contains(process.ProcessName, StringComparer.OrdinalIgnoreCase);
        }
        catch
        {
            return false;
        }
    }

    private static IReadOnlyList<Process> ReadProcesses()
    {
        try
        {
            return Process.GetProcesses();
        }
        catch
        {
            return Array.Empty<Process>();
        }
    }

    private static string DescribeSource(StartupSource source) => source switch
    {
        StartupSource.RegistryCurrentUser => "HKCU Run",
        StartupSource.RegistryLocalMachine => "HKLM Run",
        StartupSource.StartupFolder => "Startup folder",
        StartupSource.TaskScheduler => "Task Scheduler",
        _ => "Windows startup"
    };
}
