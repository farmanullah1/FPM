// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V9-83: the browser integration. The catalog, the two manifests and the install/remove steps are all
/// checked here with a fake registry and a temporary manifest folder, so no test writes a real key, a
/// real browser profile or the user's %LOCALAPPDATA%.
/// </summary>
public sealed class BrowserIntegrationTests : IDisposable
{
    private const string ExtensionId = "abcdefghijklmnopabcdefghijklmnop";

    private readonly string _folder = Path.Combine(
        Path.GetTempPath(), $"fpm-nmhost-{Guid.NewGuid():N}");

    private readonly string _hostFolder = Path.Combine(
        Path.GetTempPath(), $"fpm-nmhost-bin-{Guid.NewGuid():N}");

    private readonly FakeRegistry _registry = new();

    [Fact]
    public void ThereAreSixBrowsersAndEveryKeyIsUnderTheCurrentUser()
    {
        Assert.Equal(6, BrowserIntegration.Targets.Count);
        Assert.All(BrowserIntegration.Targets, target =>
        {
            Assert.StartsWith(@"HKCU\", target.RegistryKeyPath, StringComparison.Ordinal);
            Assert.EndsWith(BrowserIntegration.HostName, target.RegistryKeyPath, StringComparison.Ordinal);
        });

        Assert.Equal(5, BrowserIntegration.Targets.Count(target => target.Family == BrowserFamily.Chromium));
        Assert.Single(BrowserIntegration.Targets, target => target.Family == BrowserFamily.Firefox);
        Assert.DoesNotContain(
            BrowserIntegration.Targets,
            target => target.RegistryKeyPath.Contains("HKLM", StringComparison.OrdinalIgnoreCase));
    }

    [Theory]
    [InlineData("abcdefghijklmnopabcdefghijklmnop", true)]
    [InlineData("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", true)]
    [InlineData("pppppppppppppppppppppppppppppppp", true)]
    [InlineData("qbcdefghijklmnopabcdefghijklmnop", false)]
    [InlineData("ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP", false)]
    [InlineData("abcdefghijklmnopabcdefghijklmno", false)]
    [InlineData("abcdefghijklmnopabcdefghijklmnopq", false)]
    [InlineData("", false)]
    [InlineData(null, false)]
    public void OnlyAThirtyTwoLetterIdIsAccepted(string? id, bool expected) =>
        Assert.Equal(expected, BrowserIntegration.IsChromiumExtensionId(id));

    [Fact]
    public void TheChromiumManifestAllowsExactlyOneOrigin()
    {
        string manifest = BrowserIntegration.BuildChromiumManifest(@"C:\app\fpm-nmhost.exe", ExtensionId);

        Assert.Contains($"chrome-extension://{ExtensionId}/", manifest, StringComparison.Ordinal);
        Assert.Contains("allowed_origins", manifest, StringComparison.Ordinal);
        Assert.DoesNotContain("allowed_extensions", manifest, StringComparison.Ordinal);
        Assert.Contains("\"type\": \"stdio\"", manifest, StringComparison.Ordinal);
        Assert.Equal(ExtensionId, BrowserIntegration.ReadChromiumExtensionId(manifest));
    }

    [Fact]
    public void TheFirefoxManifestAllowsExactlyTheOneAddOn()
    {
        string manifest = BrowserIntegration.BuildFirefoxManifest(@"C:\app\fpm-nmhost.exe");

        Assert.Contains(BrowserIntegration.FirefoxExtensionId, manifest, StringComparison.Ordinal);
        Assert.Contains("allowed_extensions", manifest, StringComparison.Ordinal);
        Assert.DoesNotContain("allowed_origins", manifest, StringComparison.Ordinal);
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId(manifest));
    }

    [Fact]
    public void AManifestWithATooWideOrUnreadableOriginYieldsNoId()
    {
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId(null));
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId("not json"));
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId("{}"));
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId(
            """{"allowed_origins":["chrome-extension://abcdefghijklmnopabcdefghijklmnop/","chrome-extension://pppppppppppppppppppppppppppppppp/"]}"""));
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId(
            """{"allowed_origins":["https://example.test/"]}"""));
        Assert.Null(BrowserIntegration.ReadChromiumExtensionId(
            """{"allowed_origins":["chrome-extension://zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz/"]}"""));
    }

    [Fact]
    public void BothManifestsLiveUnderLocalAppDataNotTheRepo()
    {
        string root = @"C:\Users\fpm\AppData\Local";

        Assert.Equal(
            Path.Combine(root, "FPM", "nmhost", "com.farmanullah.fpm.downloads.chromium.json"),
            BrowserIntegration.ManifestPath(root, BrowserFamily.Chromium));
        Assert.Equal(
            Path.Combine(root, "FPM", "nmhost", "com.farmanullah.fpm.downloads.firefox.json"),
            BrowserIntegration.ManifestPath(root, BrowserFamily.Firefox));
    }

    [Fact]
    public void InstallWritesBothManifestsAndTheSixKeysThenReadsThemBack()
    {
        BrowserIntegrationService service = Service(hostPresent: true);

        BrowserIntegrationResult result = service.Install(ExtensionId);

        Assert.True(result.Succeeded, result.Message);
        Assert.Equal(8, result.Actions.Count); // 2 manifests + 6 keys, each verified
        Assert.Contains("read back and verified", result.Actions[2], StringComparison.Ordinal);
        Assert.Contains("read back and verified", result.Actions[^1], StringComparison.Ordinal);

        Assert.True(File.Exists(ChromiumManifest));
        Assert.True(File.Exists(FirefoxManifest));
        Assert.Equal(6, _registry.Values.Count);

        BrowserIntegrationStatus status = service.Read();
        Assert.True(status.AnyRegistered);
        Assert.All(status.Browsers, browser => Assert.True(browser.IsRegistered, browser.Browser));
        Assert.Equal(ExtensionId, status.ChromiumExtensionId);
    }

    [Fact]
    public void InstallWithoutTheHostBinaryWritesNothing()
    {
        BrowserIntegrationService service = Service(hostPresent: false);

        BrowserIntegrationResult result = service.Install(ExtensionId);

        Assert.False(result.Succeeded);
        Assert.StartsWith("The native messaging host is not in the application folder", result.Message, StringComparison.Ordinal);
        Assert.Empty(result.Actions);
        Assert.Empty(_registry.Values);
        Assert.False(Directory.Exists(_folder));
    }

    [Theory]
    [InlineData("")]
    [InlineData("nope")]
    [InlineData("ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP")]
    public void InstallRefusesAnIdTheBrowserWouldReject(string id)
    {
        BrowserIntegrationService service = Service(hostPresent: true);

        BrowserIntegrationResult result = service.Install(id);

        Assert.False(result.Succeeded);
        Assert.StartsWith("The Chromium extension id is 32 letters", result.Message, StringComparison.Ordinal);
        Assert.Empty(_registry.Values);
    }

    [Fact]
    public void InstallTrimsTheIdBeforeItIsWritten()
    {
        BrowserIntegrationService service = Service(hostPresent: true);

        Assert.True(service.Install($"  {ExtensionId}  ").Succeeded);
        Assert.Equal(ExtensionId, BrowserIntegration.ReadChromiumExtensionId(File.ReadAllText(ChromiumManifest)));
    }

    [Fact]
    public void RemoveDeletesEveryKeyTheInstallWroteAndTheTwoManifests()
    {
        BrowserIntegrationService service = Service(hostPresent: true);
        Assert.True(service.Install(ExtensionId).Succeeded);

        BrowserIntegrationResult removed = service.Remove();

        Assert.True(removed.Succeeded, removed.Message);
        Assert.Empty(_registry.Values);
        Assert.False(File.Exists(ChromiumManifest));
        Assert.False(File.Exists(FirefoxManifest));
        Assert.False(Directory.Exists(_folder));
        Assert.Contains("Removed 6 registry keys and 2 manifest files", removed.Message, StringComparison.Ordinal);
        Assert.False(service.Read().AnyRegistered);
    }

    [Fact]
    public void RemovingAgainSaysThereWasNothingToRemove()
    {
        BrowserIntegrationService service = Service(hostPresent: true);

        BrowserIntegrationResult result = service.Remove();

        Assert.True(result.Succeeded);
        Assert.Equal("Nothing was registered, so there was nothing to remove.", result.Message);
        Assert.Empty(result.Actions);
    }

    [Fact]
    public void AForeignValueInAKeyIsNotClaimedAsRegistered()
    {
        _registry.Values[BrowserIntegration.Targets[0].RegistryKeyPath] = @"C:\somewhere\other.json";

        BrowserIntegrationService service = Service(hostPresent: true);

        Assert.False(service.Read().Browsers[0].IsRegistered);
        Assert.False(service.Read().AnyRegistered);
    }

    [Fact]
    public void AHiveOtherThanTheCurrentUserIsRefusedBeforeAnyWrite()
    {
        var registry = new HkcuNativeMessagingRegistry();

        Assert.Throws<ArgumentException>(() =>
            registry.Write(@"HKLM\Software\Google\Chrome\NativeMessagingHosts\x", @"C:\x.json"));
    }

    public void Dispose()
    {
        if (Directory.Exists(_folder))
        {
            Directory.Delete(_folder, recursive: true);
        }

        if (Directory.Exists(_hostFolder))
        {
            Directory.Delete(_hostFolder, recursive: true);
        }
    }

    private string ChromiumManifest =>
        Path.Combine(_folder, $"{BrowserIntegration.HostName}.chromium.json");

    private string FirefoxManifest =>
        Path.Combine(_folder, $"{BrowserIntegration.HostName}.firefox.json");

    /// <summary>The service with the fake registry and this test's folder; the host path is prepared on disk.</summary>
    private BrowserIntegrationService Service(bool hostPresent)
    {
        string host = Path.Combine(_hostFolder, BrowserIntegration.HostExecutableName);

        Directory.CreateDirectory(_hostFolder);

        if (hostPresent)
        {
            // A placeholder, never executed: the install only checks that the file is there.
            File.WriteAllText(host, "not a real host");
        }

        return new BrowserIntegrationService(_registry, _folder, host);
    }

    /// <summary>A dictionary pretending to be the per-user hive.</summary>
    private sealed class FakeRegistry : INativeMessagingRegistry
    {
        public Dictionary<string, string> Values { get; } = new(StringComparer.OrdinalIgnoreCase);

        public string? Read(string keyPath) => Values.TryGetValue(keyPath, out string? value) ? value : null;

        public void Write(string keyPath, string value) => Values[keyPath] = value;

        public bool Delete(string keyPath) => Values.Remove(keyPath);
    }
}
