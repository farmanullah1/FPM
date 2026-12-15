// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;

namespace PCManager.Core.Agents;

/// <summary>The kinds of AI software V8-16 reports. The category only changes the row label.</summary>
public enum AgentCategory
{
    Agent,
    Ide,
    DesktopAssistant,
    LocalModel
}

/// <summary>
/// A known agent/IDE and the fixed locations FPM is allowed to inspect. The catalog never reads
/// files: it only checks existence, asks Windows for a version and measures folder sizes.
/// </summary>
public sealed record AiAgentDefinition(
    string Id,
    string Name,
    AgentCategory Category,
    string[] ExecutablePaths,
    string[] ProcessNames,
    string[] DataRoots,
    string[] CacheRoots,
    string? CacheRuleId);

/// <summary>One discovered agent; every value is measured or honestly marked unavailable.</summary>
public sealed class AiAgentInfo
{
    public string Id { get; init; } = string.Empty;
    public string Name { get; init; } = string.Empty;
    public AgentCategory Category { get; init; }
    public bool IsInstalled { get; init; }
    public string ExecutablePath { get; init; } = string.Empty;
    public string VersionText { get; init; } = "Unavailable";
    public bool IsRunning { get; init; }
    public int ProcessCount { get; init; }
    public long CacheBytes { get; init; }
    public string CacheRuleId { get; init; } = string.Empty;
    public int StartupCount { get; init; }
    public int DataRootCount { get; init; }

    public string CategoryText => Category switch
    {
        AgentCategory.Ide => "AI IDE",
        AgentCategory.DesktopAssistant => "Desktop assistant",
        AgentCategory.LocalModel => "Local model",
        _ => "AI agent"
    };

    public string VersionDisplay => IsInstalled ? VersionText : "Not installed";
    public string RunningText => !IsInstalled
        ? "Not installed"
        : IsRunning
            ? ProcessCount == 1 ? "Running · 1 process" : $"Running · {ProcessCount} processes"
            : "Not running";
    public string CacheText => IsInstalled ? ByteFormatter.Format(CacheBytes) : "Unavailable";
    public string StartupText => !IsInstalled
        ? "Unavailable"
        : StartupCount == 0
            ? "No startup entry"
            : StartupCount == 1 ? "1 startup entry" : $"{StartupCount} startup entries";
    public string StatusText => IsInstalled ? RunningText : "Not installed";

    public string RunSandboxAutomationName => $"Run {Name} in Windows Sandbox";

    public string CleanCacheAutomationName => $"Open Deep cleanup filtered to the {Name} cache";

    /// <summary>Only catalog rows with a supported Deep cleanup rule can open it.</summary>
    public bool CanCleanCache => IsInstalled && !string.IsNullOrWhiteSpace(CacheRuleId) && CacheBytes > 0;
}

public sealed record AgentStartupFootprint(
    string Agent,
    string Name,
    string Kind,
    bool IsEnabled,
    string Source)
{
    public string DisplayText => $"{Agent} · {Name} · {Source} · {(IsEnabled ? "enabled" : "disabled")}";
}

public sealed class AgentFolderFootprint
{
    public string Agent { get; init; } = string.Empty;
    public string Path { get; init; } = string.Empty;
    public long Bytes { get; init; }
    public bool IsCache { get; init; }

    public string SizeText => ByteFormatter.Format(Bytes);
    public string KindText => IsCache ? "Cache folder" : "Data folder";
    public string RedactedPath => AgentCatalog.RedactPath(Path);
    public string AutomationName => $"{Agent} {KindText} {SizeText} {RedactedPath}";
}

public sealed record AgentPortFootprint(int Port, string Protocol, string ProcessName, int ProcessId)
{
    public string DisplayText => $"{Protocol} {Port} · {ProcessName} (PID {ProcessId})";
}

/// <summary>
/// The complete read-only footprint. It deliberately has no field for configuration text, tokens,
/// credentials, chats or file names; redacted Markdown is the only serialization.
/// </summary>
public sealed class AgentFootprintReport
{
    public DateTime MeasuredUtc { get; init; }
    public string Edition { get; init; } = "Unavailable";
    public IReadOnlyList<AiAgentInfo> Agents { get; init; } = Array.Empty<AiAgentInfo>();
    public IReadOnlyList<AgentStartupFootprint> StartupEntries { get; init; } =
        Array.Empty<AgentStartupFootprint>();
    public IReadOnlyList<AgentStartupFootprint> ScheduledTasks { get; init; } =
        Array.Empty<AgentStartupFootprint>();
    public IReadOnlyList<AgentFolderFootprint> Folders { get; init; } =
        Array.Empty<AgentFolderFootprint>();
    public IReadOnlyList<AgentPortFootprint> Ports { get; init; } = Array.Empty<AgentPortFootprint>();
    public IReadOnlyList<string> Notes { get; init; } = Array.Empty<string>();

    public long TotalBytes => Folders.Sum(folder => folder.Bytes);

    public string TotalText => ByteFormatter.Format(TotalBytes);

    public string MeasuredText => MeasuredUtc == default
        ? "Not measured"
        : $"Measured {MeasuredUtc.ToLocalTime():yyyy-MM-dd HH:mm}";
}

public sealed class AgentDiscoveryResult
{
    public IReadOnlyList<AiAgentInfo> Agents { get; init; } = Array.Empty<AiAgentInfo>();
    public AgentFootprintReport Footprint { get; init; } = new();
    public SandboxAvailability Sandbox { get; init; } = new();

    public int InstalledCount => Agents.Count(agent => agent.IsInstalled);
    public int RunningCount => Agents.Count(agent => agent.IsInstalled && agent.IsRunning);
    public long CacheBytes => Agents.Sum(agent => agent.CacheBytes);
}

public enum SandboxAvailabilityState
{
    Available,
    HomeEdition,
    FeatureOff,
    Unknown
}

/// <summary>The measured edition/feature decision plus the guidance the card shows verbatim.</summary>
public sealed record SandboxAvailability(
    SandboxAvailabilityState State,
    string Edition,
    bool FeatureDetected,
    string Reason,
    string Guidance)
{
    public SandboxAvailability() : this(
        SandboxAvailabilityState.Unknown,
        "Unavailable",
        false,
        "Windows Sandbox has not been measured yet.",
        "Refresh to check the edition and optional feature.")
    {
    }

    public bool IsAvailable => State == SandboxAvailabilityState.Available;
    public string StatusText => State switch
    {
        SandboxAvailabilityState.Available => "Windows Sandbox is available",
        SandboxAvailabilityState.HomeEdition => "Not available on Windows Home",
        SandboxAvailabilityState.FeatureOff => "Windows Sandbox feature is off",
        _ => "Windows Sandbox status could not be verified"
    };
}

public sealed record SandboxMappedFolder(string HostFolder, string SandboxFolder, bool ReadOnly);

public sealed record SandboxOptions(
    bool ReadOnlyFolders = true,
    bool Networking = false,
    bool Clipboard = false,
    bool VideoGpu = false,
    IReadOnlyList<SandboxMappedFolder>? Folders = null,
    string? LaunchCommand = null)
{
    public IReadOnlyList<SandboxMappedFolder> MappedFolders => Folders ?? Array.Empty<SandboxMappedFolder>();
}

public sealed record SandboxDeploymentResult(
    bool Success,
    string Message,
    string? ConfigurationPath = null,
    bool Started = false);

/// <summary>A fixed handoff from an agent row to the existing Deep cleanup window.</summary>
public sealed record AgentCacheCleanupRequest(string Application, string RuleId, string CachePath);
