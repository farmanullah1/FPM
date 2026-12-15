// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// The file <c>fpm-dl.exe</c> publishes is the only way FPM finds the engine: a wrong read here means
/// a download page that claims "not running" while the engine is up, or worse, a silent retry against
/// a pipe name that belongs to a different version.
/// </summary>
public sealed class DownloadsDiscoveryTests
{
    private const string Valid =
        """{"pipe":"\\\\.\\pipe\\fpm-downloads-abc","token":"9f2c","pid":4321,"protocol":1}""";

    [Fact]
    public void AValidEntryIsRead()
    {
        Assert.True(DownloadsDiscovery.TryParse(Valid, out DownloadsDiscovery? discovery));
        Assert.NotNull(discovery);
        Assert.Equal("\\\\.\\pipe\\fpm-downloads-abc", discovery!.Pipe);
        Assert.Equal("9f2c", discovery.Token);
        Assert.Equal(4321, discovery.ProcessId);
        Assert.Equal(1, discovery.Protocol);
        Assert.True(discovery.SpeaksSupportedProtocol);
    }

    [Fact]
    public void AnEngineFromANewerFpmIsParsedButNotAccepted()
    {
        string text = Valid.Replace("\"protocol\":1", "\"protocol\":2", StringComparison.Ordinal);

        Assert.True(DownloadsDiscovery.TryParse(text, out DownloadsDiscovery? discovery));
        Assert.False(discovery!.SpeaksSupportedProtocol);
        Assert.Equal(2, discovery.Protocol);
    }

    [Fact]
    public void APropertyFromAFutureBuildIsIgnored()
    {
        string text = Valid[..^1] + ",\"queueDepth\":3}";

        Assert.True(DownloadsDiscovery.TryParse(text, out DownloadsDiscovery? discovery));
        Assert.Equal("9f2c", discovery!.Token);
    }

    [Theory]
    [InlineData("")]
    [InlineData("   ")]
    [InlineData("not json")]
    [InlineData("[]")]
    [InlineData("\"text\"")]
    public void TextThatIsNotAnObjectIsRefused(string text)
    {
        Assert.False(DownloadsDiscovery.TryParse(text, out _));
    }

    [Theory]
    [InlineData("pipe")]
    [InlineData("token")]
    [InlineData("pid")]
    [InlineData("protocol")]
    public void AMissingPropertyIsRefused(string missing)
    {
        string text = missing switch
        {
            "pipe" => """{"token":"t","pid":1,"protocol":1}""",
            "token" => """{"pipe":"p","pid":1,"protocol":1}""",
            "pid" => """{"pipe":"p","token":"t","protocol":1}""",
            _ => """{"pipe":"p","token":"t","pid":1}""",
        };

        Assert.False(DownloadsDiscovery.TryParse(text, out _));
    }

    [Theory]
    [InlineData("""{"pipe":"p","token":"t","pid":"1","protocol":1}""")]
    [InlineData("""{"pipe":"p","token":"t","pid":1,"protocol":"1"}""")]
    [InlineData("""{"pipe":1,"token":"t","pid":1,"protocol":1}""")]
    public void APropertyOfTheWrongTypeIsRefused(string text)
    {
        Assert.False(DownloadsDiscovery.TryParse(text, out _));
    }

    [Theory]
    [InlineData("""{"pipe":"","token":"t","pid":1,"protocol":1}""")]
    [InlineData("""{"pipe":"p","token":"","pid":1,"protocol":1}""")]
    public void AnEmptyPipeOrTokenIsRefused(string text)
    {
        Assert.False(DownloadsDiscovery.TryParse(text, out _));
    }

    [Fact]
    public void TheFileIsFoundOnDiskAndAMissingOneMeansNotRunning()
    {
        string folder = Path.Combine(Path.GetTempPath(), $"fpm-discovery-{Guid.NewGuid():N}");
        Directory.CreateDirectory(folder);

        try
        {
            string path = Path.Combine(folder, "ipc.json");

            Assert.False(DownloadsDiscovery.TryLoad(path, out _), "no file means the engine is not running");

            File.WriteAllText(path, Valid);

            Assert.True(DownloadsDiscovery.TryLoad(path, out DownloadsDiscovery? discovery));
            Assert.Equal(4321, discovery!.ProcessId);
        }
        finally
        {
            Directory.Delete(folder, recursive: true);
        }
    }

    [Theory]
    [InlineData("")]
    [InlineData("   ")]
    public void AnEmptyPathIsNotRunning(string path)
    {
        Assert.False(DownloadsDiscovery.TryLoad(path, out _));
    }

    [Fact]
    public void AFileHeldOpenByAnotherProcessIsReportedAsNotRunning()
    {
        string folder = Path.Combine(Path.GetTempPath(), $"fpm-discovery-{Guid.NewGuid():N}");
        Directory.CreateDirectory(folder);
        string path = Path.Combine(folder, "ipc.json");
        File.WriteAllText(path, Valid);

        try
        {
            using var held = new FileStream(path, FileMode.Open, FileAccess.ReadWrite, FileShare.None);

            Assert.False(DownloadsDiscovery.TryLoad(path, out DownloadsDiscovery? discovery));
            Assert.Null(discovery);
        }
        finally
        {
            Directory.Delete(folder, recursive: true);
        }
    }
}
