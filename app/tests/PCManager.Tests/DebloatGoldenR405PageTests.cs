// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Debloat;
using PCManager.Core.Elevation;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-05: page filter, action review, impact, reports, drift and registry backup.</summary>
public sealed class DebloatGoldenR405PageTests
{
    private static readonly JsonSerializerOptions Web = new(JsonSerializerDefaults.Web);
    private static readonly DebloatCatalog Catalog = DebloatCatalogLoader.LoadEmbedded();

    [Fact]
    public void Page_vectors_match_the_oracle()
    {
        DebloatTweak tweak = Catalog.Tweaks.First(t => t.Id == "win11debloat.DisableStartRecommended");
        Emit("debloat-page.json", "debloat-page", new JsonObject
        {
            ["filter"] = new JsonObject
            {
                ["category"] = Array(DebloatPageCatalog.Filter(Catalog, "Taskbar", null).Select(t => t.Id)),
                ["search"] = Array(DebloatPageCatalog.Filter(Catalog, null, "Start").Select(t => t.Id)),
                ["no-match"] = Array(DebloatPageCatalog.Filter(Catalog, "zzzz", null).Select(t => t.Id)),
            },
            ["describeActions"] = DebloatPageCatalog.DescribeActions(tweak).Replace("\r\n", "\n", StringComparison.Ordinal),
            ["impact"] = DebloatPageCatalog.BuildImpactSummary(DebloatPlanner.Plan(Catalog,
                new[] { tweak.Id, "win11debloat.DisableWidgets", "win11debloat.DisableStartAllApps" }, 19045, false)),
            ["emptyImpact"] = DebloatPageCatalog.BuildImpactSummary(new DebloatPlan()),
            ["reports"] = new JsonArray
            {
                Report("completed", Record(true, false, "x", true, "Created", @".debloat\run-1.reg", "C:\\p", 2, "s"), 4),
                Report("rolled-back", Record(false, true, "failure text", false, "Skipped: low-risk plan", "", "C:\\p", 1, "s"), 2),
                Report("stopped", Record(false, false, "stopped text", false, "Created", "", "", 0, "s"), 1),
                Report("nothing", Record(true, false, "Nothing to apply: every selected tweak was skipped.", false, "Created", "", "", 0, "s"), 1),
            },
            ["drift"] = new JsonArray
            {
                DebloatDrift.Summarize(new[] { new DebloatDriftItem("a", "Telemetry", true) }),
                DebloatDrift.Summarize(new[] { new DebloatDriftItem("a", "Telemetry", true), new DebloatDriftItem("b", "Taskbar search", false) }),
            },
        }, "DebloatPageCatalog, DebloatRunReport, DebloatDrift");
    }

    [Fact]
    public void Journal_backup_vector_matches_the_oracle()
    {
        var created = new DateTime(2026, 12, 30, 10, 11, 12, DateTimeKind.Utc);
        var states = new List<RegistryValueState>
        {
            State("HKCU", "Software\\Test", "Str\"Name", true, "String", "hello"),
            State("HKLM", "SOFTWARE\\Test", "Dword", true, "DWord", 26),
            State("HKLM", "SOFTWARE\\Test", "Qword", true, "QWord", 4294967297ul),
            State("HKU", "Default\\Software\\Test", "Multi", true, "MultiString", new[] { "a", "b" }),
            State("HKCU", "Software\\Test", "Bin", true, "Binary", "00ff10"),
            State("HKCU", "Software\\Test", "Expand", true, "ExpandString", "%TEMP%"),
            State("HKCU", "Software\\Test", "Absent", false, "String", "skip"),
        };
        Emit("debloat-journal.json", "debloat-journal", new JsonObject
        {
            ["backup"] = DebloatRegBackup.Build(states, created).Replace("\r\n", "\n", StringComparison.Ordinal),
        }, "DebloatRegBackup, DebloatJournalStore");
    }

    private static RegistryValueState State(string hive, string path, string name, bool existed, string type, object? value) => new()
    {
        Hive = hive, Path = path, Name = name, Existed = existed, ValueType = type,
        Value = value is null ? null : JsonSerializer.SerializeToElement(value),
    };

    private static DebloatRunRecord Record(bool completed, bool rolledBack, string failure, bool reboot, string restorePoint, string backup, string user, int entries, string suffix)
    {
        var record = new DebloatRunRecord
        {
            RunId = "run-" + suffix,
            Completed = completed,
            RolledBack = rolledBack,
            FailureMessage = failure,
            RequiresReboot = reboot,
            RestorePointStatus = restorePoint,
            BackupPath = backup,
            TargetUser = user,
            StartedAtUtc = new DateTime(2026, 12, 30, 1, 2, 3, DateTimeKind.Utc),
        };

        for (int index = 0; index < entries; index++)
        {
            record.Entries.Add(new DebloatJournalEntry
            {
                TweakId = "tweak-" + index,
                Title = "Tweak " + index,
                AppliedAtUtc = new DateTime(2026, 12, 30, 1, 2, 4, DateTimeKind.Utc),
                Before = new List<RegistryValueState>
                {
                    State("HKCU", "Software\\Test", "Value", true, "DWord", index),
                },
            });
        }

        return record;
    }

    private static JsonObject Report(string name, DebloatRunRecord record, int selected)
    {
        DebloatRunReport report = DebloatRunReport.From(record, selected);
        return new JsonObject
        {
            ["name"] = name,
            ["record"] = JsonSerializer.SerializeToNode(record, Web),
            ["selected"] = selected,
            ["isFailure"] = report.IsFailure,
            ["rolledBack"] = report.RolledBack,
            ["requiresReboot"] = report.RequiresReboot,
            ["canUndo"] = report.CanUndo,
            ["headline"] = report.Headline,
            ["detail"] = report.Detail,
        };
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
