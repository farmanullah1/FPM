// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V9-83: the IDM-style switches and the single-instance hand-off line. Parsing is pure, so every
/// refusal can be checked here without a process, a pipe or a socket.
/// </summary>
public sealed class DownloadCliTests
{
    [Fact]
    public void ALineWithoutTheSwitchIsNotADownloadAndIsNotAProblem()
    {
        Assert.False(DownloadCli.TryParse(["--no-splash", "--health-check"], out var request, out var problem));

        Assert.Null(request);
        Assert.Null(problem);
    }

    [Fact]
    public void TheSwitchCarriesTheLinkFolderAndName()
    {
        string folder = Path.Combine(Path.GetTempPath(), "fpm cli", "FPM");

        Assert.True(DownloadCli.TryParse(
            ["--no-splash", "--download", "https://example.test/a.zip", "--save-to", folder, "--name", "a.zip"],
            out var request,
            out var problem));

        Assert.Null(problem);
        Assert.NotNull(request);
        Assert.Equal("https://example.test/a.zip", request!.Url);
        Assert.Equal(folder, request.Folder);
        Assert.Equal("a.zip", request.FileName);
    }

    [Fact]
    public void AShortLineKeepsOnlyTheLink()
    {
        Assert.True(DownloadCli.TryParse(["--download", "https://example.test/a.zip"], out var request, out _));

        Assert.Null(request!.Folder);
        Assert.Null(request.FileName);
    }

    [Fact]
    public void ASwitchWithNothingAfterItSaysWhatIsMissing()
    {
        Assert.False(DownloadCli.TryParse(["--download"], out var request, out var problem));

        Assert.Null(request);
        Assert.Equal("The --download switch needs a link after it.", problem);
    }

    [Fact]
    public void ASecondSwitchCannotStandInForAValue()
    {
        Assert.False(DownloadCli.TryParse(["--download", "--save-to", @"C:\dl"], out _, out var problem));

        Assert.Equal("The --download switch needs a link after it.", problem);
    }

    [Theory]
    [InlineData("not a link")]
    [InlineData("/a/b")]
    [InlineData("file:///C:/a.zip")]
    [InlineData("javascript:alert(1)")]
    [InlineData("ftp://example.test/a.zip")]
    public void OnlyAbsoluteHttpAndHttpsLinksAreAccepted(string link)
    {
        Assert.False(DownloadCli.TryValidate(link, null, null, out var request, out var problem));

        Assert.Null(request);
        Assert.NotNull(problem);
        Assert.True(
            problem!.StartsWith("That download link", StringComparison.Ordinal)
                || problem.StartsWith("Only http and https", StringComparison.Ordinal),
            problem);
    }

    [Fact]
    public void ARelativeSaveFolderIsRefused()
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a.zip", "Downloads\\FPM", null, out _, out var problem));

        Assert.Equal("The --save-to folder must be an absolute path.", problem);
    }

    [Fact]
    public void ANameThatIsReallyAPathIsRefused()
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a.zip", null, @"sub\a.zip", out _, out var problem));

        Assert.Equal("The --name value must be a file name, not a path.", problem);
    }

    [Theory]
    [InlineData(".")]
    [InlineData("..")]
    public void ANameCannotBeADotFolder(string name)
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a.zip", null, name, out _, out var problem));

        Assert.Equal("The --name value must be a file name, not a folder.", problem);
    }

    [Fact]
    public void ANameCannotEndWithADotOrASpace()
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a.zip", null, "a.zip.", out _, out var problem));

        Assert.Equal("The --name value must not end with a space or a dot.", problem);
    }

    [Fact]
    public void AQuotationMarkIsRefusedBecauseItWouldBreakTheHandOffLine()
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a\".zip", null, null, out _, out var problem));

        Assert.Equal("A download switch contains a control character or a quotation mark.", problem);
    }

    [Fact]
    public void ANullByteIsRefusedToo()
    {
        Assert.False(DownloadCli.TryValidate(
            "https://example.test/a.zip", null, "a\0.zip", out _, out var problem));

        Assert.Equal("A download switch contains a control character or a quotation mark.", problem);
    }

    [Fact]
    public void TheHandOffLineSurvivesTheRoundTrip()
    {
        var request = new DownloadCliRequest(
            "https://example.test/a.zip", @"C:\Users\fpm\Downloads\FPM", "a.zip");

        string message = DownloadCli.BuildHandoffMessage(request);

        Assert.StartsWith($"{DownloadCli.HandoffPrefix} ", message, StringComparison.Ordinal);
        Assert.True(DownloadCli.TryParseHandoffMessage(message, out var parsed));
        Assert.Equal(request, parsed);
    }

    [Fact]
    public void TheHandOffLineKeepsAUrlWithAnAmpersandAndSpaces()
    {
        var request = new DownloadCliRequest("https://example.test/a.zip?x=1&y=2", null, "my file.zip");

        Assert.True(DownloadCli.TryParseHandoffMessage(
            DownloadCli.BuildHandoffMessage(request), out var parsed));

        Assert.Equal(request, parsed);
    }

    [Theory]
    [InlineData("SHOW")]
    [InlineData("EXIT")]
    [InlineData("DOWNLOAD")]
    [InlineData("DOWNLOAD ")]
    [InlineData("DOWNLOAD not json")]
    [InlineData("DOWNLOAD {\"url\":\"not a link\"}")]
    [InlineData("SHOW {\"url\":\"https://example.test/a.zip\"}")]
    [InlineData("")]
    [InlineData(null)]
    public void AnythingThatIsNotAValidHandOffIsRefused(string? message)
    {
        Assert.False(DownloadCli.TryParseHandoffMessage(message, out var request));

        Assert.Null(request);
    }

    [Fact]
    public void AnOversizedHandOffLinesIsRefusedBeforeItIsParsed()
    {
        string message = $"{DownloadCli.HandoffPrefix} {new string('x', DownloadCli.MaxHandoffLength)}";

        Assert.False(DownloadCli.TryParseHandoffMessage(message, out _));
    }

    [Fact]
    public void TheArgumentsReproduceTheRequestWhenParsedBack()
    {
        var request = new DownloadCliRequest(
            "https://example.test/a.zip?x=1&y=2", @"C:\Users\fpm\Downloads\FPM", "my file.zip");

        string arguments = DownloadCli.BuildArguments(request);

        Assert.Contains("\"https://example.test/a.zip?x=1&y=2\"", arguments, StringComparison.Ordinal);
        Assert.True(DownloadCli.TryParse(["--no-splash", .. Tokenize(arguments)], out var parsed, out var problem));
        Assert.Null(problem);
        Assert.Equal(request, parsed);
    }

    [Fact]
    public void AShortRequestBuildsOnlyTheSwitchItNeeds()
    {
        string arguments = DownloadCli.BuildArguments(new DownloadCliRequest("https://example.test/a.zip", null, null));

        Assert.Equal("--download \"https://example.test/a.zip\"", arguments);
    }

    /// <summary>
    /// Splits a quoted argument line the way Windows does for the values this parser emits: a
    /// quoted run is one argument, everything else splits on spaces.
    /// </summary>
    private static string[] Tokenize(string arguments)
    {
        var tokens = new List<string>();
        int index = 0;

        while (index < arguments.Length)
        {
            if (arguments[index] == ' ')
            {
                index++;
                continue;
            }

            if (arguments[index] == '"')
            {
                int end = arguments.IndexOf('"', index + 1);
                tokens.Add(arguments[(index + 1)..end]);
                index = end + 1;
                continue;
            }

            int stop = arguments.IndexOf(' ', index);
            stop = stop < 0 ? arguments.Length : stop;
            tokens.Add(arguments[index..stop]);
            index = stop;
        }

        return [.. tokens];
    }
}
