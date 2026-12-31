// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.IO;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R5-02: pure SidecarRestartPolicy and SidecarHandshake logic.</summary>
public sealed class DownloadsSupervisorGoldenR502Tests
{
    [Fact]
    public async Task Sidecar_supervisor_vectors_match_the_oracle()
    {
        var delays = new JsonArray();
        for (int attempt = 0; attempt <= 7; attempt++)
        {
            delays.Add(new JsonObject
            {
                ["attempt"] = attempt,
                ["seconds"] = SidecarRestartPolicy.DelayFor(attempt).TotalSeconds,
            });
        }

        var policy = new SidecarRestartPolicy();
        var nextDelays = new JsonArray();
        for (int i = 0; i < 6; i++)
        {
            TimeSpan? next = policy.NextDelay();
            nextDelays.Add(next?.TotalSeconds);
        }

        var healthyCases = new JsonArray();
        foreach (double seconds in new[] { 0.0, 59.0, 60.0, 120.0 })
        {
            healthyCases.Add(new JsonObject
            {
                ["seconds"] = seconds,
                ["healthy"] = SidecarRestartPolicy.IsHealthy(TimeSpan.FromSeconds(seconds)),
            });
        }

        (string Name, string Token, int ExpectedProtocol, string Input)[] handshakes =
        [
            ("ready", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n{\"type\":\"ready\",\"protocol\":1}\n"),
            ("empty-token", "", 1, ""),
            ("eof-before-hello", "secret", 1, ""),
            ("bad-hello-type", "secret", 1, "{\"type\":\"other\",\"protocol\":1}\n"),
            ("hello-protocol-mismatch", "secret", 1, "{\"type\":\"hello\",\"protocol\":2}\n"),
            ("eof-before-ready", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n"),
            ("error-unauthorized", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n{\"type\":\"error\",\"code\":\"unauthorized\"}\n"),
            ("error-protocol", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n{\"type\":\"error\",\"code\":\"protocol\"}\n"),
            ("error-other", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n{\"type\":\"error\",\"code\":\"internal\"}\n"),
            ("ready-protocol-mismatch", "secret", 1, "{\"type\":\"hello\",\"protocol\":1}\n{\"type\":\"ready\",\"protocol\":3}\n"),
        ];

        var handshakeRows = new JsonArray();
        foreach ((string name, string token, int expectedProtocol, string input) in handshakes)
        {
            using var reader = new StringReader(input);
            using var writer = new StringWriter();
            SidecarHandshakeResult result = await SidecarHandshake.RunAsync(
                token, expectedProtocol, reader, writer, CancellationToken.None);
            handshakeRows.Add(new JsonObject
            {
                ["name"] = name,
                ["token"] = token,
                ["expectedProtocol"] = expectedProtocol,
                ["input"] = input,
                ["state"] = result.State.ToString(),
                ["message"] = result.Message,
                ["succeeded"] = result.Succeeded,
                ["sent"] = writer.ToString(),
            });
        }

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["policy"] = new JsonObject
            {
                ["initialDelaySecs"] = SidecarRestartPolicy.InitialDelay.TotalSeconds,
                ["maximumDelaySecs"] = SidecarRestartPolicy.MaximumDelay.TotalSeconds,
                ["healthyUptimeSecs"] = SidecarRestartPolicy.HealthyUptime.TotalSeconds,
                ["maximumAttempts"] = SidecarRestartPolicy.MaximumAttempts,
                ["delays"] = delays,
                ["nextDelays"] = nextDelays,
                ["healthyCases"] = healthyCases,
            },
            ["handshakes"] = handshakeRows,
        };

        GoldenVectorExportIo.ExportOrCompare(
            "sidecar-supervisor.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "sidecar-supervisor",
                ["input"] = new JsonObject { ["area"] = "sidecar-supervisor" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/DownloadsSupervisorGoldenR502Tests.cs",
            }),
            "fpm-dl-ui");
    }
}
