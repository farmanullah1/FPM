// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core;
using PCManager.Core.Agents;
using PCManager.Core.Elevation;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Agents;

/// <summary>
/// Detects the Windows Sandbox feature, enables it through the typed elevated helper when asked,
/// then writes a documented .wsb file. Windows is never restarted; that stays a user action.
/// </summary>
public sealed class SandboxService : ISandboxService
{
    private readonly IAppLogger _logger;
    private readonly IElevationService _elevation;

    public SandboxService(IAppLogger logger, IElevationService elevation)
    {
        _logger = logger;
        _elevation = elevation;
    }

    public SandboxAvailability GetAvailability()
    {
        string edition = AgentInstallProbe.ReadEdition();
        return SandboxPolicy.Evaluate(edition, AgentInstallProbe.SandboxExecutableExists());
    }

    public Task<SandboxDeploymentResult> CreateAndDeployAsync(
        AiAgentInfo? agent,
        SandboxOptions options,
        CancellationToken cancellationToken = default) =>
        Task.Run(() => CreateAndDeploy(agent, options, cancellationToken), cancellationToken);

    public Task<ElevationOutcome> EnableFeatureAsync(CancellationToken cancellationToken = default) =>
        _elevation.RunAsync(HelperCommand.EnableSandboxFeature, cancellationToken: cancellationToken);

    private SandboxDeploymentResult CreateAndDeploy(
        AiAgentInfo? agent,
        SandboxOptions options,
        CancellationToken cancellationToken)
    {
        SandboxAvailability availability = GetAvailability();

        if (!availability.IsAvailable)
        {
            return new SandboxDeploymentResult(false, availability.Reason + " " + availability.Guidance);
        }

        if (agent is null || !agent.IsInstalled || string.IsNullOrWhiteSpace(agent.ExecutablePath))
        {
            return new SandboxDeploymentResult(
                false,
                "A supported installed agent is required before FPM can generate and deploy a sandbox.");
        }

        cancellationToken.ThrowIfCancellationRequested();

        string sandboxRoot = @"C:\Users\WDAGUtilityAccount\Desktop";
        string agentFolder = Path.Combine(sandboxRoot, "Agent");
        string executableDirectory = Path.GetDirectoryName(agent.ExecutablePath) ?? string.Empty;
        var mapped = new List<SandboxMappedFolder>();

        if (executableDirectory.Length > 0 && Directory.Exists(executableDirectory))
        {
            mapped.Add(new SandboxMappedFolder(executableDirectory, agentFolder, options.ReadOnlyFolders));
        }

        AiAgentDefinition? definition = AgentCatalog.Find(agent.Id);
        int index = 0;

        foreach (string root in definition?.DataRoots ?? Array.Empty<string>())
        {
            if (!Directory.Exists(root))
            {
                continue;
            }

            string sandboxFolder = Path.Combine(sandboxRoot, $"Data{++index}");
            mapped.Add(new SandboxMappedFolder(root, sandboxFolder, options.ReadOnlyFolders));
        }

        string launchCommand = string.Empty;

        if (executableDirectory.Length > 0)
        {
            string executableName = Path.GetFileName(agent.ExecutablePath);
            string sandboxExecutable = Path.Combine(agentFolder, executableName);
            launchCommand = $"cmd.exe /c start \"\" \"{sandboxExecutable}\"";
        }

        SandboxOptions resolved = options with
        {
            Folders = mapped,
            LaunchCommand = launchCommand
        };

        try
        {
            string directory = Path.Combine(AppInfo.DataFolder, "sandboxes");
            Directory.CreateDirectory(directory);
            string path = Path.Combine(
                directory,
                $"agent-{Sanitize(agent.Id)}-{DateTime.Now:yyyyMMdd-HHmmss}.wsb");

            File.WriteAllText(path, AgentCatalog.BuildSandboxConfiguration(resolved));
            _logger.Info($"Agent sandbox configuration written: {path} ({mapped.Count} mapped folder(s)).");

            var startInfo = new ProcessStartInfo("WindowsSandbox.exe")
            {
                UseShellExecute = true,
                Arguments = $"\"{path}\""
            };

            using Process? process = Process.Start(startInfo);

            if (process is null)
            {
                return new SandboxDeploymentResult(
                    false,
                    $"The sandbox file was written to {path}, but Windows Sandbox did not start.",
                    path);
            }

            return new SandboxDeploymentResult(
                true,
                $"Sandbox started from {Path.GetFileName(path)}. Mapped host folders are " +
                $"{(options.ReadOnlyFolders ? "read-only" : "writable")}; networking is " +
                $"{(options.Networking ? "on" : "off")}.",
                path,
                Started: true);
        }
        catch (Exception ex)
        {
            _logger.Error("Agent sandbox deployment failed.", ex);
            return new SandboxDeploymentResult(false, "Sandbox deployment failed: " + ex.Message);
        }
    }

    private static string Sanitize(string value)
    {
        char[] invalid = Path.GetInvalidFileNameChars();
        return new string(value.Select(character => invalid.Contains(character) ? '-' : character).ToArray());
    }
}
