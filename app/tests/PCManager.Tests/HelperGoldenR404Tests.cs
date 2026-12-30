// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core;
using PCManager.Core.Debloat;
using PCManager.Core.Elevation;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-04: elevated helper wire protocol and hosts backup retention.</summary>
public sealed class HelperGoldenR404Tests
{
    private static readonly JsonSerializerOptions Web = new(JsonSerializerDefaults.Web);

    [Fact]
    public void Protocol_vectors_match_the_oracle()
    {
        var commands = new JsonArray();
        foreach (string name in Enum.GetNames<HelperCommand>())
        {
            commands.Add(name);
        }

        var parseCases = new JsonArray();
        AddParse(parseCases, "minimal-request", "{}");
        AddParse(parseCases, "clean-rule-request",
            "{\"command\":\"CleanRule\",\"ruleId\":\"windows.logs\",\"requestId\":\"abc123\"}");
        AddParse(parseCases, "hosts-block-request",
            "{\"command\":\"ManageHostsBlock\",\"requestId\":\"r1\",\"domains\":[\"Example.COM\",\"ads.example.net\"]}");
        AddParse(parseCases, "troubleshoot-request",
            "{\"command\":\"RunSfc\",\"requestId\":\"r2\",\"troubleshoot\":{\"action\":\"ScanNow\",\"serviceName\":\"\",\"volume\":\"\"}}");
        AddParse(parseCases, "debloat-restore-request",
            "{\"command\":\"RevertTweak\",\"tweakId\":\"win11debloat.example\",\"requestId\":\"r3\",\"targetUser\":\"default\",\"restore\":[{\"hive\":\"HKCU\",\"path\":\"Software\\\\Test\",\"name\":\"Value\",\"existed\":true,\"valueType\":\"DWord\",\"value\":1}]}");
        AddParse(parseCases, "unknown-command", "{\"command\":\"NukeEverything\"}");
        AddParse(parseCases, "lowercase-command", "{\"command\":\"cleanrule\"}");
        AddParse(parseCases, "integer-command", "{\"command\":7}");

        var requestSerializations = new JsonArray();
        AddRequest(requestSerializations, "clean-rule-request", new HelperRequest
        {
            Command = HelperCommand.CleanRule,
            RuleId = "windows.system-temp",
            RequestId = "req-1",
        });
        AddRequest(requestSerializations, "hosts-block-request", new HelperRequest
        {
            Command = HelperCommand.ManageHostsBlock,
            RequestId = "req-2",
            Domains = new List<string> { "example.com", "ads.example.net" },
        });
        AddRequest(requestSerializations, "troubleshoot-request", new HelperRequest
        {
            Command = HelperCommand.ChkdskScan,
            RequestId = "req-3",
            Troubleshoot = new TroubleshootRequest { Action = "", ServiceName = "", Volume = "C:\\" },
        });

        var responses = new JsonArray();
        AddResponse(responses, "success-response", new HelperResponse
        {
            Success = true,
            BytesFreed = 2048,
            FilesDeleted = 12,
            FilesSkipped = 3,
            Message = "2.0 KB removed from 12 file(s); 3 skipped.",
            RequestId = "req-1",
        });
        AddResponse(responses, "failure-response", new HelperResponse
        {
            Success = false,
            Message = "Unsupported helper command.",
            RequestId = "req-2",
        });
        AddResponse(responses, "debloat-response", new HelperResponse
        {
            Success = true,
            Detected = true,
            Message = "Already applied.",
            RequestId = "req-3",
            Values = new List<RegistryValueState>
            {
                new()
                {
                    Hive = "HKCU",
                    Path = "Software\\Test",
                    Name = "Value",
                    Existed = true,
                    ValueType = "DWord",
                    Value = JsonSerializer.SerializeToElement(1u),
                },
            },
        });

        Emit(
            "helper-protocol.json",
            "helper-protocol",
            new JsonObject
            {
                ["commands"] = commands,
                ["parseCases"] = parseCases,
                ["requestSerializations"] = requestSerializations,
                ["responses"] = responses,
            },
            "HelperProtocol, HelperRequest, HelperResponse, HelperCommand");
    }

    private static void Emit(
        string fileName,
        string area,
        JsonObject expected,
        string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = System.IO.Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = source,
        };
        GoldenVectorExportIo.ExportOrCompare(
            fileName,
            GoldenVectorExportIo.ArrayJson(vector),
            "fpm-helper");
    }

    private static void AddParse(JsonArray cases, string name, string input)
    {
        bool parsed;
        JsonObject normalized = new();
        try
        {
            HelperRequest? request = JsonSerializer.Deserialize<HelperRequest>(input, Web);
            parsed = request is not null;
            if (request is not null)
            {
                normalized["command"] = request.Command.ToString();
                normalized["ruleId"] = request.RuleId;
                normalized["requestId"] = request.RequestId;
                normalized["domains"] = new JsonArray(request.Domains
                    .Select(domain => (JsonNode?)JsonValue.Create(domain)).ToArray());
                normalized["tweakId"] = request.TweakId;
                normalized["targetUser"] = request.TargetUser;
                normalized["troubleshoot"] = new JsonObject
                {
                    ["action"] = request.Troubleshoot.Action,
                    ["serviceName"] = request.Troubleshoot.ServiceName,
                    ["volume"] = request.Troubleshoot.Volume,
                };
            }
        }
        catch (JsonException)
        {
            parsed = false;
        }

        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["input"] = input,
            ["expected"] = new JsonObject
            {
                ["parsed"] = parsed,
                ["request"] = parsed ? normalized : new JsonObject(),
            },
        });
    }

    private static void AddRequest(JsonArray cases, string name, HelperRequest request)
    {
        string serialized = JsonSerializer.Serialize(request, Web);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["expected"] = JsonNode.Parse(serialized),
        });
    }

    private static void AddResponse(JsonArray cases, string name, HelperResponse response)
    {
        string serialized = JsonSerializer.Serialize(response, Web);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["expected"] = JsonNode.Parse(serialized),
        });
    }

    [Fact]
    public void Hosts_backup_vectors_match_the_oracle()
    {
        string[] backups = Enumerable.Range(0, 25)
            .Select(index => $@"C:\Users\test\AppData\Local\FPM\backups\hosts-202601{index + 1:00}-120000.hosts")
            .ToArray();
        string[] mixed =
        {
            @"C:\backups\hosts-20260101-120000.hosts",
            @"C:\backups\notes.txt",
            @"C:\backups\hosts.bak",
            @"C:\backups\hosts-2026.hosts",
            @"C:\backups\hosts-20260101-120000.hosts.bak",
            @"C:\backups\hosts-20260201-120000.hosts",
        };

        var cases = new JsonArray();
        AddRetention(cases, "keeps-newest-twenty", backups, 20);
        AddRetention(cases, "keeps-all-under-limit", backups[..3], 20);
        AddRetention(cases, "ignores-unrelated-files", mixed, 1);
        AddRetention(cases, "never-keeps-nothing", backups[..2], 0);

        var names = new JsonArray();
        foreach ((string fileName, bool expected) in new[]
                 {
                     ("hosts-20260101-120000.hosts", true),
                     ("HOSTS-20260101-120000.HOSTS", true),
                     ("hosts-20260101-120000.hosts.bak", false),
                     ("hosts-2026010-120000.hosts", false),
                     ("hosts-backup.hosts", false),
                     ("", false),
                 })
        {
            names.Add(new JsonObject
            {
                ["fileName"] = fileName,
                ["expected"] = HostsBackupRetention.IsBackupName(fileName),
            });
        }

        Emit(
            "helper-hosts-backup.json",
            "helper-hosts-backup",
            new JsonObject
            {
                ["defaultKeep"] = HostsBackupRetention.DefaultKeep,
                ["searchPattern"] = HostsBackupRetention.SearchPattern,
                ["selectCases"] = cases,
                ["nameCases"] = names,
            },
            "HostsBackupRetention, HostsDomainValidator");
    }

    private static void AddRetention(JsonArray cases, string name, IReadOnlyList<string> paths, int keep)
    {
        IReadOnlyList<string> obsolete = HostsBackupRetention.SelectObsolete(paths, keep);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["paths"] = new JsonArray(paths.Select(path => (JsonNode?)JsonValue.Create(path)).ToArray()),
            ["keep"] = keep,
            ["expected"] = new JsonArray(obsolete.Select(path => (JsonNode?)JsonValue.Create(path)).ToArray()),
        });
    }
}
