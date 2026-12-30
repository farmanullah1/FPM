// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Debloat;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-05: target resolution, restore guard and command line.</summary>
public sealed class DebloatGoldenR405UiTests
{
    private static readonly JsonSerializerOptions Web = new(JsonSerializerDefaults.Web);
    private static readonly DebloatCatalog Catalog = DebloatCatalogLoader.LoadEmbedded();
    private static readonly DebloatUserProfile[] Profiles =
    {
        new("Alice", "S-1-5-21-100-100", @"C:\Users\Alice", false) { IsCurrentUser = true },
        new("Bob", "S-1-5-21-100-200", @"C:\Users\Bob", true),
        new("Carol", "S-1-5-21-100-300", @"C:\Users\Carol", false),
        new("Bad", "not-a-sid", @"C:\Users\Bad", false),
    };

    [Fact]
    public void Target_vectors_match_the_oracle()
    {
        string profilesJson = JsonSerializer.Serialize(Profiles, Web);
        var cases = new JsonArray();
        AddTarget(cases, "empty-current", "", "S-1-5-21-100-100", 22631, @"D:\Users\Default\NTUSER.DAT");
        AddTarget(cases, "name-current", "alice", "S-1-5-21-100-100", 22631, @"D:\Users\Default\NTUSER.DAT");
        AddTarget(cases, "sid-live", "sid:S-1-5-21-100-200", "S-1-5-21-100-100", 22631, null);
        AddTarget(cases, "name-offline", "user:carol", "S-1-5-21-100-100", 22631, null);
        AddTarget(cases, "default", "DEFAULT", "S-1-5-21-100-100", 22631, @"D:\Users\Default\NTUSER.DAT");
        AddTarget(cases, "default-old-os", "default", "S-1-5-21-100-100", 10239, @"D:\Users\Default\NTUSER.DAT");
        AddTarget(cases, "unknown-profile", "nobody", "S-1-5-21-100-100", 22631, null);
        AddTarget(cases, "invalid-sid", "bad", "S-1-5-21-100-100", 22631, null);
        AddTarget(cases, "too-long", new string('x', 121), "S-1-5-21-100-100", 22631, null);
        Emit("debloat-targets.json", "debloat-targets", new JsonObject
        {
            ["profiles"] = JsonNode.Parse(profilesJson),
            ["cases"] = cases,
        }, "DebloatTargetResolver");
    }

    [Fact]
    public void Restore_guard_and_command_line_vectors_match_the_oracle()
    {
        DebloatTweak real = Catalog.Tweaks.First(t => t.Id == "win11debloat.DisableStartRecommended");
        var synthetic = new DebloatTweak
        {
            Id = "guard.tweak", Title = "Guard", Category = "System", Risk = "Low", AppliesTo = "CurrentUser",
            Actions =
            {
                new RegistrySetAction { Hive = "HKU", Path = "Default\\Software\\Test", RegistryName = "Value", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(1u) },
                new RegistrySetAction { Hive = "HKU", Path = "S-1-5-21-1\\Software\\Test", RegistryName = "Value", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(1u) },
                new RegistrySetAction { Hive = "HKCR", Path = "Software\\X", RegistryName = "Y", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(1u) },
            },
        };
        var states = new JsonArray();
        AddRestoreGuard(states, "own-target", real,
            State("HKCU", "SOFTWARE\\Policies\\Microsoft\\Windows\\Explorer", "HideRecommendedSection", true, "DWord", 0));
        AddRestoreGuard(states, "foreign-name", real,
            State("HKCU", "SOFTWARE\\Policies\\Microsoft\\Windows\\Explorer", "Other", true, "DWord", 0));
        AddRestoreGuard(states, "hku-default", synthetic,
            State("HKU", "Default\\Software\\Test", "Value", true, "DWord", 0));
        AddRestoreGuard(states, "hku-other", synthetic,
            State("HKU", "S-1-5-21-1\\Software\\Test", "Value", true, "DWord", 0));
        AddRestoreGuard(states, "hive-disallowed", synthetic,
            State("HKCR", "Software\\X", "Y", true, "DWord", 0));

        var cliCases = new JsonArray();
        AddCli(cliCases, "minimal", new[] { "--debloat", "--tweaks", " a, b ,a", "--dry-run" });
        AddCli(cliCases, "preset-user", new[] { "--debloat", "--preset", "PRIVACY", "--user", "sid:S-1-5", "--accept-risk" });
        AddCli(cliCases, "silent-no-risk", new[] { "--debloat", "--silent", "--preset", "minimal" });
        AddCli(cliCases, "missing-selection", new[] { "--debloat" });
        AddCli(cliCases, "apps-only", new[] { "--debloat", "--apps", "app.one" });
        AddCli(cliCases, "unknown-preset", new[] { "--debloat", "--preset", "everything" });
        AddCli(cliCases, "unknown-option", new[] { "--debloat", "--force" });
        AddCli(cliCases, "missing-value", new[] { "--debloat", "--tweaks" });
        Emit("debloat-restore-guard.json", "debloat-restore-guard", new JsonObject
        {
            ["restoreGuard"] = states,
        }, "DebloatRestoreGuard");
        Emit("debloat-cli.json", "debloat-cli", new JsonObject
        {
            ["isDebloatCommand"] = new JsonArray
            {
                new JsonObject { ["args"] = Array(new[] { "app.exe", "--DEBLOAT" }), ["result"] = DebloatCommandLine.IsDebloatCommand(new[] { "app.exe", "--DEBLOAT" }) },
                new JsonObject { ["args"] = Array(new[] { "app.exe", "--clean" }), ["result"] = DebloatCommandLine.IsDebloatCommand(new[] { "app.exe", "--clean" }) },
            },
            ["commandLine"] = cliCases,
        }, "DebloatCommandLine");
    }

    private static void AddTarget(JsonArray cases, string name, string token, string currentSid, int build, string? defaultHive)
    {
        DebloatTargetResolution result = DebloatTargetResolver.Resolve(token, Profiles, currentSid, build, defaultHive);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["token"] = token,
                ["currentSid"] = currentSid, ["osBuild"] = build, ["defaultHiveFile"] = defaultHive,
            },
            ["success"] = result.Success,
            ["message"] = result.Message,
            ["target"] = result.Target is null ? null : new JsonObject
            {
                ["token"] = result.Target.Token,
                ["kind"] = result.Target.Kind.ToString(),
                ["displayName"] = result.Target.DisplayName,
                ["mountRoot"] = result.Target.MountRoot,
                ["needsLoad"] = result.Target.NeedsLoad,
                ["hiveFile"] = result.Target.HiveFile,
                ["warning"] = result.Target.Warning,
            },
        });
    }

    private static RegistryValueState State(string hive, string path, string name, bool existed, string type, object? value) => new()
    {
        Hive = hive, Path = path, Name = name, Existed = existed, ValueType = type,
        Value = value is null ? null : JsonSerializer.SerializeToElement(value),
    };

    private static void AddRestoreGuard(JsonArray cases, string name, DebloatTweak tweak, RegistryValueState state)
    {
        string? refusal = DebloatRestoreGuard.Validate(tweak, new[] { state });
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["tweak"] = JsonSerializer.SerializeToNode(tweak, Web),
                ["state"] = JsonSerializer.SerializeToNode(state, Web),
            },
            ["refusal"] = refusal,
        });
    }

    private static void AddCli(JsonArray cases, string name, string[] args)
    {
        DebloatCommandParse parsed = DebloatCommandLine.Parse(args);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["args"] = Array(args),
            ["success"] = parsed.Success,
            ["error"] = parsed.Error,
            ["options"] = parsed.Options is null ? null : new JsonObject
            {
                ["dryRun"] = parsed.Options.DryRun,
                ["silent"] = parsed.Options.Silent,
                ["acceptRisk"] = parsed.Options.AcceptRisk,
                ["preset"] = parsed.Options.Preset,
                ["tweaks"] = Array(parsed.Options.Tweaks),
                ["apps"] = Array(parsed.Options.Apps),
                ["user"] = parsed.Options.User,
            },
        });
    }

    private static JsonArray Array(IEnumerable<string> values) =>
        new(values.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray());

    private static void Emit(string fileName, string area, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = System.IO.Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = source,
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector), "fpm-debloat-win");
    }
}
