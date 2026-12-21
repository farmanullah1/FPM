// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Emits the HostsFileContent golden vectors from the C# oracle (card V10-R0-02) and fails when
/// the committed file in <c>contracts/golden/fpm-core/hosts-file-content.json</c> differs. Set
/// <c>FPM_EXPORT_GOLDEN=1</c> to regenerate the file from the C# tests.
/// </summary>
public sealed class GoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    private const string Original =
        "# Copyright (c) 1993-2009 Microsoft Corp.\r\n" +
        "127.0.0.1 localhost\r\n" +
        "::1 localhost\r\n";

    private const string CommentAndBlankContent =
        "# BEGIN FPM\n" +
        "# a note\n" +
        "\n" +
        "0.0.0.0 one.example.com\n" +
        "0.0.0.0 two.example.com\n" +
        "# END FPM\n" +
        "0.0.0.0 outside.example.com\n";

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true,
    };

    [Fact]
    public void HostsFileContent_vectors_match_committed_golden_file()
    {
        string generated = BuildHostsFileContentVectors();
        string path = Path.Combine(
            ContractsGoldenDirectory(), "fpm-core", "hosts-file-content.json");

        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }

        Assert.True(
            File.Exists(path),
            $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        string committed = Normalize(File.ReadAllText(path));
        Assert.Equal(generated, committed);
    }

    private static string BuildHostsFileContentVectors()
    {
        string applied = HostsFileContent.ApplyBlock(
            Original, new[] { "ads.example.com", "tracker.example.net" });
        string withOldBlock = HostsFileContent.ApplyBlock(
            Original, new[] { "old.example.com" });
        string replaced = HostsFileContent.ApplyBlock(
            withOldBlock, new[] { "new.example.com" });
        string withBlock = HostsFileContent.ApplyBlock(
            Original, new[] { "ads.example.com" });
        string removed = HostsFileContent.RemoveBlock(withBlock);
        string removedOnce = HostsFileContent.RemoveBlock(Original);
        string removedTwice = HostsFileContent.RemoveBlock(removedOnce);
        const string mixedCase = "  # begin fpm  \n0.0.0.0 a.example.com\n# end fpm";
        const string plainHosts = "127.0.0.1 localhost";

        var vectors = new JsonArray
        {
            Vector(
                "apply-block-adds-markers-and-domains",
                new JsonObject
                {
                    ["operation"] = "applyBlock",
                    ["content"] = Original,
                    ["domains"] = new JsonArray { "ads.example.com", "tracker.example.net" },
                },
                new JsonObject
                {
                    ["content"] = applied,
                    ["blockedDomains"] = HostsFileContent.CountBlockedDomains(applied),
                    ["hasBlock"] = HostsFileContent.HasBlock(applied),
                },
                Source(nameof(
                    HostsFileContentTests.ApplyBlock_AddsMarkersAndDomains_AndPreservesExistingLines))),
            Vector(
                "apply-block-replaces-existing-block",
                new JsonObject
                {
                    ["operation"] = "applyBlock",
                    ["content"] = withOldBlock,
                    ["domains"] = new JsonArray { "new.example.com" },
                },
                new JsonObject
                {
                    ["content"] = replaced,
                    ["blockedDomains"] = HostsFileContent.CountBlockedDomains(replaced),
                    ["hasBlock"] = HostsFileContent.HasBlock(replaced),
                },
                Source(nameof(
                    HostsFileContentTests.ApplyBlock_ReplacesAnExistingBlockInsteadOfAppendingASecondOne))),
            Vector(
                "remove-block-leaves-every-other-line-intact",
                new JsonObject
                {
                    ["operation"] = "removeBlock",
                    ["content"] = withBlock,
                },
                new JsonObject
                {
                    ["content"] = removed,
                    ["blockedDomains"] = HostsFileContent.CountBlockedDomains(removed),
                    ["hasBlock"] = HostsFileContent.HasBlock(removed),
                },
                Source(nameof(HostsFileContentTests.RemoveBlock_LeavesEveryOtherLineIntact))),
            Vector(
                "remove-block-is-idempotent",
                new JsonObject
                {
                    ["operation"] = "removeBlock",
                    ["content"] = Original,
                },
                new JsonObject
                {
                    ["content"] = removedOnce,
                    ["secondContent"] = removedTwice,
                    ["idempotent"] = removedOnce == removedTwice,
                },
                Source(nameof(HostsFileContentTests.RemoveBlock_IsIdempotent))),
            Vector(
                "count-blocked-domains-ignores-comments-and-blank-lines",
                new JsonObject
                {
                    ["operation"] = "countBlockedDomains",
                    ["content"] = CommentAndBlankContent,
                },
                new JsonObject
                {
                    ["count"] = HostsFileContent.CountBlockedDomains(CommentAndBlankContent),
                },
                Source(nameof(
                    HostsFileContentTests.CountBlockedDomains_IgnoresCommentsAndBlankLinesInsideTheBlock))),
            Vector(
                "has-block-is-case-insensitive-true",
                new JsonObject
                {
                    ["operation"] = "hasBlock",
                    ["content"] = mixedCase,
                },
                new JsonObject
                {
                    ["result"] = HostsFileContent.HasBlock(mixedCase),
                },
                Source(nameof(HostsFileContentTests.HasBlock_IsCaseInsensitive))),
            Vector(
                "has-block-is-case-insensitive-false",
                new JsonObject
                {
                    ["operation"] = "hasBlock",
                    ["content"] = plainHosts,
                },
                new JsonObject
                {
                    ["result"] = HostsFileContent.HasBlock(plainHosts),
                },
                Source(nameof(HostsFileContentTests.HasBlock_IsCaseInsensitive))),
        };

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject Vector(
        string name, JsonObject input, JsonObject expected, string source) =>
        new()
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = source,
        };

    private static string Source(string testMethod) =>
        $"{nameof(HostsFileContentTests)}.{testMethod}";

    private static string Normalize(string text) =>
        text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string ContractsGoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden");
            }

            directory = directory.Parent;
        }

        throw new DirectoryNotFoundException(
            "Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
