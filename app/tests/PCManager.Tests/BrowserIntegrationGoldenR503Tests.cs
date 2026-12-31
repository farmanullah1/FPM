// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vector for V10-R5-03: BrowserIntegrationService install/read/remove with a fake registry.</summary>
public sealed class BrowserIntegrationGoldenR503Tests
{
    private sealed class FakeRegistry : INativeMessagingRegistry
    {
        public Dictionary<string, string> Values { get; } = new(StringComparer.OrdinalIgnoreCase);

        public string? Read(string keyPath) =>
            Values.TryGetValue(keyPath, out string? value) ? value : null;

        public void Write(string keyPath, string value) => Values[keyPath] = value;

        public bool Delete(string keyPath) => Values.Remove(keyPath);
    }

    [Fact]
    public void Browser_integration_service_vectors_match_the_oracle()
    {
        string temp = Path.Combine(Path.GetTempPath(), "fpm-bi-r503-" + Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(temp);
            string hostPath = Path.Combine(temp, "fpm-nmhost.exe");
            string manifestFolder = Path.Combine(temp, "nmhost");
            var registry = new FakeRegistry();
            var service = new BrowserIntegrationService(registry, manifestFolder, hostPath);

            BrowserIntegrationResult missingHost = service.Install("abcdefghijklmnopabcdefghijklmnop");

            File.WriteAllText(hostPath, "");
            BrowserIntegrationResult badId = service.Install("not-a-valid-id");
            BrowserIntegrationResult installed = service.Install("abcdefghijklmnopabcdefghijklmnop");
            BrowserIntegrationStatus afterInstall = service.Read();
            BrowserIntegrationResult removed = service.Remove();
            BrowserIntegrationResult removedAgain = service.Remove();

            var root = new JsonObject
            {
                ["schema"] = 1,
                ["missingHost"] = new JsonObject
                {
                    ["succeeded"] = missingHost.Succeeded,
                    ["message"] = missingHost.Message,
                },
                ["badId"] = new JsonObject
                {
                    ["succeeded"] = badId.Succeeded,
                    ["message"] = badId.Message,
                },
                ["installed"] = new JsonObject
                {
                    ["succeeded"] = installed.Succeeded,
                    ["message"] = installed.Message,
                    ["anyRegistered"] = afterInstall.AnyRegistered,
                    ["extensionId"] = afterInstall.ChromiumExtensionId,
                    ["count"] = afterInstall.Browsers.Count,
                },
                ["removed"] = new JsonObject
                {
                    ["succeeded"] = removed.Succeeded,
                    ["message"] = removed.Message,
                },
                ["removedAgain"] = new JsonObject
                {
                    ["succeeded"] = removedAgain.Succeeded,
                    ["message"] = removedAgain.Message,
                },
            };

            GoldenVectorExportIo.ExportOrCompare(
                "browser-integration-service.json",
                GoldenVectorExportIo.ArrayJson(new JsonObject
                {
                    ["schema"] = 1,
                    ["name"] = "browser-integration-service",
                    ["input"] = new JsonObject { ["area"] = "browser-integration-service" },
                    ["expected"] = root,
                    ["source"] = "app/tests/PCManager.Tests/BrowserIntegrationGoldenR503Tests.cs",
                }),
                "fpm-dl-ui");
        }
        finally
        {
            if (Directory.Exists(temp))
            {
                Directory.Delete(temp, recursive: true);
            }
        }
    }
}
