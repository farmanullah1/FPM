// SPDX-License-Identifier: GPL-3.0-or-later
using System.Xml.Linq;
using PCManager.Core;
using PCManager.Core.Agents;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Agents;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V8-16: the catalog, the redacted footprint, the .wsb builder and the live page view model. The
/// tests use measured values and explicit unavailable states; no row is fabricated to make a page
/// look populated.
/// </summary>
public sealed class AgentTests
{
    [Fact]
    public void The_catalog_covers_every_agent_named_by_v8_16()
    {
        string[] names = AgentCatalog.Definitions.Select(definition => definition.Name).ToArray();

        Assert.Contains("Antigravity", names);
        Assert.Contains("Freebuff", names);
        Assert.Contains("Omnirush", names);
        Assert.Contains("Cursor", names);
        Assert.Contains("Visual Studio Code", names);
        Assert.Contains("Windsurf", names);
        Assert.Contains("Claude", names);
        Assert.Contains("ChatGPT", names);
        Assert.Contains("Ollama", names);
        Assert.Contains("LM Studio", names);
        Assert.Equal(10, names.Length);
    }

    [Fact]
    public void Startup_matching_uses_the_agent_name_or_its_measured_executable_not_a_guess()
    {
        AiAgentDefinition cursor = AgentCatalog.Find("cursor")!;

        Assert.True(AgentCatalog.MatchesStartup(cursor, new StartupApp
        {
            Name = "Cursor",
            Command = @"C:\Users\person\AppData\Local\Programs\cursor\Cursor.exe --startup",
        }));
        Assert.True(AgentCatalog.MatchesStartup(cursor, new StartupApp
        {
            Name = "Unrelated label",
            Command = @"C:\Users\person\AppData\Local\Programs\cursor\Cursor.exe",
        }));
        Assert.False(AgentCatalog.MatchesStartup(cursor, new StartupApp
        {
            Name = "Spotify",
            Command = @"C:\Users\person\AppData\Roaming\Spotify\Spotify.exe",
        }));
    }

    [Fact]
    public void Sandbox_policy_reports_home_and_a_missing_feature_honestly()
    {
        SandboxAvailability home = SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false);
        Assert.Equal(SandboxAvailabilityState.HomeEdition, home.State);
        Assert.False(home.IsAvailable);
        Assert.Contains("Windows Home", home.Reason);

        SandboxAvailability off = SandboxPolicy.Evaluate("Professional", sandboxExecutableExists: false);
        Assert.Equal(SandboxAvailabilityState.FeatureOff, off.State);
        Assert.False(off.IsAvailable);
        Assert.Contains("optional feature", off.Reason);

        SandboxAvailability on = SandboxPolicy.Evaluate("Professional", sandboxExecutableExists: true);
        Assert.Equal(SandboxAvailabilityState.Available, on.State);
        Assert.True(on.IsAvailable);
    }

    [Fact]
    public void The_wsb_builder_keeps_read_only_network_clipboard_and_vgpu_off_by_default()
    {
        string xml = AgentCatalog.BuildSandboxConfiguration(new SandboxOptions(
            Folders: new[] { new SandboxMappedFolder(@"C:\AgentData", @"C:\Users\WDAGUtilityAccount\Desktop\Data", true) },
            LaunchCommand: @"cmd.exe /c start """" ""C:\Users\WDAGUtilityAccount\Desktop\Agent\Agent.exe"""));

        XDocument document = XDocument.Parse(xml);
        XElement root = document.Root!;

        Assert.Equal("Disable", root.Element("Networking")?.Value);
        Assert.Equal("Disable", root.Element("ClipboardRedirection")?.Value);
        Assert.Equal("Disable", root.Element("VGpu")?.Value);
        Assert.Equal("true", root.Element("MappedFolders")?.Element("MappedFolder")?.Element("ReadOnly")?.Value);
        Assert.Contains("Agent.exe", root.Element("LogonCommand")?.Element("Command")?.Value);
    }

    [Fact]
    public void The_markdown_report_redacts_the_user_profile_and_never_carries_a_secret()
    {
        AiAgentInfo cursor = Agent("cursor", "Cursor", cacheBytes: 3L * 1024 * 1024 * 1024, cacheRule: "ai.cursor");
        var report = new AgentFootprintReport
        {
            MeasuredUtc = DateTime.UtcNow,
            Edition = "Core",
            Agents = new[] { cursor },
            Folders = new[]
            {
                new AgentFolderFootprint
                {
                    Agent = "Cursor",
                    Path = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "agent-config"),
                    Bytes = 4096,
                    IsCache = false,
                },
            },
            Notes = new[] { "No file contents were read." },
        };

        string markdown = AgentCatalog.BuildMarkdown(
            report,
            SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false));

        Assert.Contains("Agent footprint report", markdown);
        Assert.Contains("%USERPROFILE%", markdown);
        Assert.DoesNotContain(Environment.UserName, markdown);
        Assert.DoesNotContain("sk-live-secret", markdown);
        Assert.Contains("never reads configuration files, tokens", markdown);
    }

    [Fact]
    public void The_netstat_parser_reads_only_listening_tcp_rows()
    {
        const string output = """
              TCP    0.0.0.0:11434      0.0.0.0:0      LISTENING       1234
              TCP    127.0.0.1:5173     0.0.0.0:0      ESTABLISHED     5678
              TCP    [::]:8080            [::]:0         LISTENING       9999
            """;

        IReadOnlyList<(int Port, string Protocol, int ProcessId)> rows =
            AgentNetworkProbe.ParseListeningPorts(output);

        Assert.Equal(2, rows.Count);
        Assert.Contains(rows, row => row.Port == 11434 && row.ProcessId == 1234);
        Assert.Contains(rows, row => row.Port == 8080 && row.ProcessId == 9999);
        Assert.DoesNotContain(rows, row => row.Port == 5173);
    }

    [Fact]
    public async Task The_page_shows_measured_agents_and_refuses_a_home_sandbox()
    {
        AiAgentInfo cursor = Agent("cursor", "Cursor", cacheBytes: 3L * 1024 * 1024 * 1024, cacheRule: "ai.cursor");
        var discovery = new FakeDiscovery
        {
            Result = new AgentDiscoveryResult
            {
                Agents = new[] { cursor },
                Sandbox = SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false),
                Footprint = new AgentFootprintReport
                {
                    MeasuredUtc = DateTime.UtcNow,
                    Edition = "Core",
                    Agents = new[] { cursor },
                    StartupEntries = new[]
                    {
                        new AgentStartupFootprint("Cursor", "Cursor", "Startup entry", true, "HKCU Run"),
                    },
                    Folders = new[]
                    {
                        new AgentFolderFootprint { Agent = "Cursor", Path = "cache", Bytes = 1024, IsCache = true },
                    },
                    Notes = new[] { "Read-only." },
                },
            },
        };
        var settings = new AgentTestsSettings();
        var viewModel = new AgentsViewModel(
            discovery,
            new FakeSandbox(SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false)),
            settings,
            new FakeConfirmation(),
            new FakeLauncher(),
            new TestLogger());

        await viewModel.LoadAsync();

        Assert.Single(viewModel.Agents);
        Assert.True(viewModel.HasAgents);
        Assert.False(viewModel.IsEmpty);
        Assert.False(viewModel.IsSandboxAvailable);
        Assert.Equal(SandboxAvailabilityState.HomeEdition, viewModel.Sandbox.State);
        Assert.False(viewModel.CreateSandboxCommand.CanExecute(null));
        Assert.False(viewModel.RunInSandboxCommand.CanExecute(cursor));
        Assert.True(viewModel.CleanCacheCommand.CanExecute(cursor));
        Assert.True(viewModel.IsOverCacheBudget);
        Assert.Contains("above the budget", viewModel.CacheAlertText);
        Assert.Single(viewModel.StartupEntries);
        Assert.Single(viewModel.Folders);
        Assert.True(viewModel.HasFootprint);

        viewModel.CleanCacheCommand.Execute(cursor);
        Assert.Contains("Opened Deep cleanup filtered to Cursor", viewModel.StatusMessage);
    }

    [Fact]
    public async Task The_page_reports_an_empty_measurement_without_inventing_an_agent()
    {
        var viewModel = new AgentsViewModel(
            new FakeDiscovery
            {
                Result = new AgentDiscoveryResult
                {
                    Agents = Array.Empty<AiAgentInfo>(),
                    Sandbox = SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false),
                    Footprint = new AgentFootprintReport { MeasuredUtc = DateTime.UtcNow, Edition = "Core" },
                },
            },
            new FakeSandbox(SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false)),
            new AgentTestsSettings(),
            new FakeConfirmation(),
            new FakeLauncher(),
            new TestLogger());

        await viewModel.LoadAsync();

        Assert.Empty(viewModel.Agents);
        Assert.False(viewModel.HasAgents);
        Assert.True(viewModel.IsEmpty);
        Assert.Contains("No supported", viewModel.EmptyText);
        Assert.Contains("No supported", viewModel.StatusMessage);
    }

    [Fact]
    public async Task Enabling_a_missing_sandbox_feature_is_confirmed_and_uses_one_helper_command()
    {
        var sandbox = new FakeSandbox(SandboxPolicy.Evaluate("Professional", sandboxExecutableExists: false))
        {
            EnableOutcome = new ElevationOutcome(true, false, 0, 0, 0, "Windows Sandbox was enabled."),
        };
        var viewModel = new AgentsViewModel(
            new FakeDiscovery
            {
                Result = new AgentDiscoveryResult
                {
                    Agents = Array.Empty<AiAgentInfo>(),
                    Sandbox = sandbox.GetAvailability(),
                    Footprint = new AgentFootprintReport { MeasuredUtc = DateTime.UtcNow, Edition = "Professional" },
                },
            },
            sandbox,
            new AgentTestsSettings(),
            new FakeConfirmation(),
            new FakeLauncher(),
            new TestLogger());

        await viewModel.LoadAsync();

        Assert.True(viewModel.IsFeatureOff);
        Assert.True(viewModel.EnableSandboxCommand.CanExecute(null));

        await viewModel.EnableSandboxCommand.ExecuteAsync(null);

        Assert.Equal(1, sandbox.EnableCalls);
        Assert.Contains("Restart Windows", viewModel.StatusMessage);
    }

    [Fact]
    public async Task The_cache_budget_is_recommendation_only_and_persists()
    {
        AiAgentInfo cursor = Agent("cursor", "Cursor", cacheBytes: 3L * 1024 * 1024 * 1024, cacheRule: "ai.cursor");
        var settings = new AgentTestsSettings();
        var viewModel = new AgentsViewModel(
            new FakeDiscovery
            {
                Result = new AgentDiscoveryResult
                {
                    Agents = new[] { cursor },
                    Sandbox = SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false),
                    Footprint = new AgentFootprintReport { MeasuredUtc = DateTime.UtcNow, Edition = "Core" },
                },
            },
            new FakeSandbox(SandboxPolicy.Evaluate("Core", sandboxExecutableExists: false)),
            settings,
            new FakeConfirmation(),
            new FakeLauncher(),
            new TestLogger());

        await viewModel.LoadAsync();
        Assert.True(viewModel.IsOverCacheBudget);

        viewModel.SelectedCacheBudgetGb = 5;

        Assert.False(viewModel.IsOverCacheBudget);
        Assert.Equal(5L * 1024 * 1024 * 1024, settings.Current.AgentCacheBudgetBytes);
        Assert.True(settings.Saves > 0);
        Assert.Contains("Within", viewModel.CacheAlertText);
    }

    private static AiAgentInfo Agent(string id, string name, long cacheBytes, string cacheRule) => new()
    {
        Id = id,
        Name = name,
        Category = AgentCategory.Ide,
        IsInstalled = true,
        ExecutablePath = @"C:\Apps\Cursor.exe",
        VersionText = "1.2.3",
        IsRunning = true,
        ProcessCount = 1,
        CacheBytes = cacheBytes,
        CacheRuleId = cacheRule,
        StartupCount = 1,
        DataRootCount = 1,
    };

    private sealed class FakeDiscovery : IAiToolDiscoveryService
    {
        public AgentDiscoveryResult Result { get; set; } = new();

        public Task<AgentDiscoveryResult> DiscoverAsync(
            bool includeFootprint = true,
            CancellationToken cancellationToken = default) => Task.FromResult(Result);

        public Task<string> ExportMarkdownAsync(
            AgentFootprintReport report,
            SandboxAvailability sandbox,
            string destinationPath,
            CancellationToken cancellationToken = default) => Task.FromResult(destinationPath);
    }

    private sealed class FakeSandbox(SandboxAvailability availability) : ISandboxService
    {
        public int EnableCalls { get; private set; }
        public ElevationOutcome EnableOutcome { get; set; } = ElevationOutcome.Failed("not configured");

        public SandboxAvailability GetAvailability() => availability;

        public Task<ElevationOutcome> EnableFeatureAsync(CancellationToken cancellationToken = default)
        {
            EnableCalls++;
            return Task.FromResult(EnableOutcome);
        }

        public Task<SandboxDeploymentResult> CreateAndDeployAsync(
            AiAgentInfo? agent,
            SandboxOptions options,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(new SandboxDeploymentResult(false, "Windows Home cannot run Windows Sandbox."));
    }

    private sealed class AgentTestsSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();
        public bool IsFirstRun => true;
        public int Saves { get; private set; }
        public void Save() => Saves++;
    }

    private sealed class FakeConfirmation : IUserConfirmationService
    {
        public bool Confirm(string title, string message) => true;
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
}
