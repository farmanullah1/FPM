// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Text.Json.Nodes;
using PCManager.Core.Downloads;
using PCManager.Core.Models;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R5-01: pure Downloads view/request/discovery/browser-integration logic.</summary>
public sealed class DownloadsGoldenR501Tests
{
    [Fact]
    public void Downloads_core_vectors_match_the_oracle()
    {
        var items = new[]
        {
            new DownloadItem("1", "https://example.com/files/archive.zip", @"C:\Downloads\FPM", null, DownloadKind.Http, DownloadState.Running, 512, 2048),
            new DownloadItem("2", "https://example.com/path/with%20space.bin?v=1", @"C:\Downloads\FPM", "custom.bin", DownloadKind.Http, DownloadState.Done, 1024, 1024),
            new DownloadItem("3", "https://example.com/stream", @"C:\Downloads\FPM", null, DownloadKind.Http, DownloadState.Running, 1536, null),
            new DownloadItem("4", "https://example.com/", @"C:\Downloads\FPM", "", DownloadKind.Torrent, DownloadState.Paused, 0, 1024),
            new DownloadItem("5", "magnet:?xt=urn:btih:0123456789abcdef", @"C:\Downloads\FPM", null, DownloadKind.Torrent, DownloadState.Queued, 0, null),
        };

        var itemRows = new JsonArray();
        foreach (DownloadItem item in items)
        {
            itemRows.Add(new JsonObject
            {
                ["id"] = item.Id,
                ["url"] = item.Url,
                ["dir"] = item.Dir,
                ["name"] = item.Name,
                ["kind"] = item.Kind.ToString(),
                ["state"] = item.State.ToString(),
                ["received"] = item.Received,
                ["total"] = item.Total,
                ["displayName"] = item.DisplayName,
                ["fraction"] = item.Fraction,
                ["sizeText"] = item.SizeText,
            });
        }

        long[] byteSamples = [-1, 0, 512, 1024, 1536, 1024 * 1024, 5L * 1024 * 1024 * 1024];
        var byteRows = new JsonArray();
        foreach (long bytes in byteSamples)
        {
            byteRows.Add(new JsonObject
            {
                ["bytes"] = bytes,
                ["text"] = DownloadItem.FormatBytes(bytes),
            });
        }

        (string? Url, string? Dir)[] requestCases =
        [
            ("https://example.com/file.zip", @"C:\Downloads\FPM"),
            ("http://example.com/a", @"C:\Temp"),
            ("magnet:?xt=urn:btih:abc", @"C:\Downloads\FPM"),
            ("", @"C:\Downloads\FPM"),
            ("   ", @"C:\Downloads\FPM"),
            ("https://example.com/bad\nurl", @"C:\Downloads\FPM"),
            ("not-a-url", @"C:\Downloads\FPM"),
            ("ftp://example.com/file.zip", @"C:\Downloads\FPM"),
            ("file:///C:/secret.txt", @"C:\Downloads\FPM"),
            ("https://example.com/file.zip", ""),
            ("https://example.com/file.zip", "relative/dir"),
        ];

        var requestRows = new JsonArray();
        foreach ((string? url, string? dir) in requestCases)
        {
            requestRows.Add(new JsonObject
            {
                ["url"] = url,
                ["dir"] = dir,
                ["error"] = DownloadsRequest.Check(url, dir),
            });
        }

        string[] discoveryCases =
        [
            "{\"pipe\":\"\\\\\\\\.\\\\pipe\\\\fpm-dl-1\",\"token\":\"abc123\",\"pid\":4242,\"protocol\":1}",
            "{\"pipe\":\"\\\\\\\\.\\\\pipe\\\\fpm-dl-2\",\"token\":\"xyz\",\"pid\":7,\"protocol\":2}",
            "{\"pipe\":\"\",\"token\":\"abc\",\"pid\":1,\"protocol\":1}",
            "{\"pipe\":\"p\",\"token\":\"\",\"pid\":1,\"protocol\":1}",
            "{\"pipe\":\"p\",\"token\":\"t\",\"pid\":\"1\",\"protocol\":1}",
            "{not json",
            "",
        ];

        var discoveryRows = new JsonArray();
        foreach (string text in discoveryCases)
        {
            bool ok = DownloadsDiscovery.TryParse(text, out DownloadsDiscovery? parsed);
            discoveryRows.Add(new JsonObject
            {
                ["text"] = text,
                ["ok"] = ok,
                ["pipe"] = parsed?.Pipe,
                ["token"] = parsed?.Token,
                ["pid"] = parsed?.ProcessId,
                ["protocol"] = parsed?.Protocol,
                ["supported"] = parsed?.SpeaksSupportedProtocol ?? false,
            });
        }

        var defaultSettings = new AppSettings();
        var root = new JsonObject
        {
            ["schema"] = 1,
            ["items"] = itemRows,
            ["byteSamples"] = byteRows,
            ["requestCases"] = requestRows,
            ["discoveryCases"] = discoveryRows,
            ["supportedProtocol"] = DownloadsDiscovery.SupportedProtocol,
            ["featureGate"] = new JsonObject
            {
                ["disabledMessage"] = DownloadsFeatureGate.DisabledMessage,
                ["disabledExitCode"] = DownloadsFeatureGate.DisabledExitCode,
                ["defaultVideos"] = DownloadsFeatureGate.IsVideosEnabled(defaultSettings),
                ["defaultTorrents"] = DownloadsFeatureGate.IsTorrentsEnabled(defaultSettings),
                ["defaultLocalApi"] = DownloadsFeatureGate.IsLocalApiEnabled(defaultSettings),
                ["defaultMcp"] = DownloadsFeatureGate.IsMcpEnabled(defaultSettings),
                ["defaultAny"] = DownloadsFeatureGate.IsAnyDownloadsFeatureEnabled(defaultSettings),
            },
        };

        GoldenVectorExportIo.ExportOrCompare(
            "downloads-core.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "downloads-core",
                ["input"] = new JsonObject { ["area"] = "downloads-core" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/DownloadsGoldenR501Tests.cs",
            }),
            "fpm-dl-ui");
    }

    [Fact]
    public void Browser_integration_vectors_match_the_oracle()
    {
        var targets = new JsonArray();
        foreach (BrowserIntegrationTarget target in BrowserIntegration.Targets)
        {
            targets.Add(new JsonObject
            {
                ["browser"] = target.Browser,
                ["family"] = target.Family.ToString(),
                ["registryKeyPath"] = target.RegistryKeyPath,
            });
        }

        string validId = "abcdefghijklmnopabcdefghijklmnop";
        string[] idCases =
        [
            validId,
            "ABCDEFGHIJKLMNOPabcdefghijklmnop",
            "abcdefghijklmno",
            "abcdefghijklmnopabcdefghijklmnoq",
            "",
        ];

        var idRows = new JsonArray();
        foreach (string id in idCases)
        {
            idRows.Add(new JsonObject
            {
                ["id"] = id,
                ["valid"] = BrowserIntegration.IsChromiumExtensionId(id),
            });
        }

        string chromiumManifest = BrowserIntegration.BuildChromiumManifest(@"C:\Program Files\FPM\fpm-nmhost.exe", validId);
        string firefoxManifest = BrowserIntegration.BuildFirefoxManifest(@"C:\Program Files\FPM\fpm-nmhost.exe");

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["hostName"] = BrowserIntegration.HostName,
            ["firefoxExtensionId"] = BrowserIntegration.FirefoxExtensionId,
            ["hostExecutableName"] = BrowserIntegration.HostExecutableName,
            ["chromiumExtensionIdLength"] = BrowserIntegration.ChromiumExtensionIdLength,
            ["targets"] = targets,
            ["idCases"] = idRows,
            ["chromiumManifest"] = chromiumManifest,
            ["firefoxManifest"] = firefoxManifest,
            ["readBackValid"] = BrowserIntegration.ReadChromiumExtensionId(chromiumManifest),
            ["readBackFirefox"] = BrowserIntegration.ReadChromiumExtensionId(firefoxManifest),
            ["readBackBad"] = BrowserIntegration.ReadChromiumExtensionId("{bad"),
        };

        GoldenVectorExportIo.ExportOrCompare(
            "browser-integration.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "browser-integration",
                ["input"] = new JsonObject { ["area"] = "browser-integration" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/DownloadsGoldenR501Tests.cs",
            }),
            "fpm-dl-ui");
    }
}
