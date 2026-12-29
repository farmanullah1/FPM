// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Services.Audio;
using Xunit;
using static PCManager.Tests.AudioGuardGoldenSupport;

namespace PCManager.Tests;

/// <summary>Card V10-R4-01: golden vectors for the file-backed ownership journal.</summary>
public sealed class AudioGuardGoldenJournalTests
{
    private static readonly JsonSerializerOptions Options = new() { WriteIndented = true };

    [Fact]
    public void Journal_file_vectors_match_committed_golden_files()
    {
        string legacyJson = JsonSerializer.Serialize(
            new[]
            {
                new AudioGuardJournalEntry(
                    "entry-1",
                    "speaker",
                    false,
                    70f,
                    "Earphones disconnected",
                    new DateTimeOffset(2026, 12, 18, 12, 0, 0, TimeSpan.Zero)),
            },
            Options);

        JsonObject[] cases =
        {
            RunCase(
                "try-add-new-file", null, false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f))),
                Step("entries"),
                Step("isBlocked")),
            RunCase(
                "legacy-array-read-and-rewrite", legacyJson, false,
                Step("entries"),
                Step("tryAdd", ("entry", Entry("entry-2", "headphones", 55f))),
                Step("entries")),
            RunCase(
                "remove-named-entry", null, false,
                Step("tryAdd", ("entry", Entry("first", "speaker", 70f))),
                Step("tryAdd", ("entry", Entry("second", "headphones", 55f))),
                Step("tryRemove", ("journalId", "first")),
                Step("entries"),
                Step("tryRemove", ("journalId", "missing")),
                Step("entries")),
            RunCase(
                "remove-missing-file", null, false,
                Step("tryRemove", ("journalId", "missing")),
                Step("entries"),
                Step("isBlocked")),
            RunCase(
                "write-failure-parent-is-file", null, true,
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f))),
                Step("entries"),
                Step("isBlocked")),
        };

        EmitCases("journal-file.json", "journal-file", cases);
    }

    [Fact]
    public void Journal_blocked_vectors_match_committed_golden_files()
    {
        JsonObject[] cases =
        {
            RunCase(
                "newer-file-blocked", "{\"schemaVersion\":99,\"entries\":[]}", false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f))),
                Step("tryRemove", ("journalId", "entry-1")),
                Step("entries"),
                Step("isBlocked")),
            RunCase(
                "malformed-not-json", "not json", false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f)))),
            RunCase(
                "malformed-empty", "", false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f)))),
            RunCase(
                "malformed-missing-entries", "{\"schemaVersion\":1}", false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryRemove", ("journalId", "missing"))),
            RunCase(
                "malformed-number-root", "42", false,
                Step("entries"),
                Step("isBlocked"),
                Step("tryAdd", ("entry", Entry("entry-1", "speaker", 70f)))),
        };

        EmitCases("journal-file-blocked.json", "journal-file-blocked", cases);
    }

    private static void EmitCases(string fileName, string area, JsonObject[] cases)
    {
        var array = new JsonArray();
        foreach (JsonObject item in cases)
        {
            array.Add(item);
        }

        AudioGuardGoldenSupport.Emit(
            fileName,
            area,
            new JsonObject { ["cases"] = array });
    }

    private static JsonObject Entry(
        string journalId,
        string endpointId,
        float volume,
        bool isSession = false,
        float? target = null) =>
        AudioGuardGoldenSupport.EntrySpec(
            journalId,
            endpointId,
            wasMuted: false,
            volume,
            "Earphones disconnected",
            AudioGuardGoldenSupport.FixedTimestamp,
            isSession,
            target);

    private static JsonObject RunCase(
        string name,
        string? initialText,
        bool parentIsFile,
        params JsonObject[] steps)
    {
        using var temp = new TempJournal();
        string path = temp.Path;
        if (parentIsFile)
        {
            string blocker = Path.Combine(temp.Directory, "blocker");
            File.WriteAllText(blocker, "not a directory");
            path = Path.Combine(blocker, "journal.json");
        }
        else if (initialText is not null)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllText(path, initialText);
        }

        var logger = new TestLogger();
        var journal = new AudioGuardJournal(path, logger);
        var results = new JsonArray();
        var stepsJson = new JsonArray();
        foreach (JsonObject step in steps)
        {
            stepsJson.Add(step.DeepClone());
            string op = AudioGuardGoldenSupport.RequiredString(step, "action");
            switch (op)
            {
                case "entries":
                    results.Add(AudioGuardGoldenSupport.EntrySnapshots(journal.Entries));
                    break;
                case "isBlocked":
                    results.Add(journal.IsBlocked);
                    break;
                case "tryAdd":
                    AudioGuardJournalEntry entry =
                        AudioGuardGoldenSupport.EntryFromSpec(step["entry"]!.AsObject());
                    results.Add(journal.TryAdd(entry));
                    break;
                case "tryRemove":
                    results.Add(journal.TryRemove(
                        AudioGuardGoldenSupport.RequiredString(step, "journalId")));
                    break;
                default:
                    throw new InvalidOperationException($"Unknown journal op {op}.");
            }
        }

        var logs = new JsonArray();
        foreach (string message in logger.Errors)
        {
            logs.Add(message);
        }

        string? directory = Path.GetDirectoryName(path);
        int tempFiles = directory is not null && Directory.Exists(directory)
            ? Directory.GetFiles(directory, "*.tmp").Length
            : 0;
        bool fileExists = File.Exists(path);

        return new JsonObject
        {
            ["name"] = name,
            ["initialText"] = initialText,
            ["parentIsFile"] = parentIsFile,
            ["steps"] = stepsJson,
            ["results"] = results,
            ["logs"] = logs,
            ["blocked"] = journal.IsBlocked,
            ["fileExists"] = fileExists,
            ["finalFileText"] = fileExists ? File.ReadAllText(path) : null,
            ["finalEntries"] = AudioGuardGoldenSupport.EntrySnapshots(journal.Entries),
            ["tempFilesLeft"] = tempFiles,
        };
    }
}
