// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Core.Persistence;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R4-01: golden vectors for guardian names, debouncing and versioned lists.</summary>
public sealed class AudioGuardGoldenLogicTests
{
    private static readonly JsonSerializerOptions JournalJsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
        WriteIndented = true,
    };

    [Fact]
    public void Guardian_name_vectors_match_committed_golden_files()
    {
        var cases = new JsonArray();
        foreach (string name in new[]
                 {
                     "Audio Guardian", "audio-guardian.exe", "audio_guardian",
                     "AUDIOGUARDIAN.EXE", "Audio.Guardian.exe", " audio guardian ",
                     "AudioGuardian", "FPM", "", "   ", "audio guardian helper",
                     "guardian", "audio-guardian.exe.exe",
                 })
        {
            cases.Add(new JsonObject
            {
                ["name"] = name,
                ["expected"] = AudioGuardianProbe.IsGuardianName(name),
            });
        }

        AudioGuardGoldenSupport.Emit(
            "guardian-name.json",
            "guardian-name",
            new JsonObject { ["cases"] = cases });
    }

    [Fact]
    public void Debouncer_vectors_match_committed_golden_files()
    {
        JsonObject[] cases =
        {
            DebounceCase(
                "default-delay-disconnect", null,
                Op("setInitial", ("connected", true)),
                Op("report", ("connected", false)),
                Op("fireAll")),
            DebounceCase(
                "brief-flap-cancels", null,
                Op("setInitial", ("connected", true)),
                Op("report", ("connected", false)),
                Op("report", ("connected", true)),
                Op("fireAll")),
            DebounceCase(
                "reconnect-debounced-and-cancelled", 1.5,
                Op("setInitial", ("connected", false)),
                Op("report", ("connected", true)),
                Op("fireAll"),
                Op("report", ("connected", false)),
                Op("report", ("connected", true)),
                Op("fireAll")),
            DebounceCase(
                "stop-and-dispose-ignore-later-reports", null,
                Op("setInitial", ("connected", true)),
                Op("report", ("connected", false)),
                Op("stop"),
                Op("fireAll"),
                Op("report", ("connected", false)),
                Op("dispose"),
                Op("report", ("connected", false)),
                Op("fireAll")),
            DebounceCase(
                "report-before-initial-is-ignored", null,
                Op("report", ("connected", false)),
                Op("fireAll"),
                Op("setInitial", ("connected", false)),
                Op("report", ("connected", true)),
                Op("fireAll")),
            DebounceCase(
                "disconnect-then-reconnect", 3.0,
                Op("setInitial", ("connected", true)),
                Op("report", ("connected", false)),
                Op("fireAll"),
                Op("report", ("connected", true)),
                Op("fireAll")),
        };

        var array = new JsonArray();
        foreach (JsonObject item in cases)
        {
            array.Add(item);
        }

        AudioGuardGoldenSupport.Emit(
            "debouncer.json",
            "debouncer",
            new JsonObject
            {
                ["defaultDelaySeconds"] = 3,
                ["cases"] = array,
            });
    }

    [Fact]
    public void Versioned_list_vectors_match_committed_golden_files()
    {
        AudioGuardJournalEntry sample = JournalEntry("entry-1", "speaker", 70f);
        AudioGuardJournalEntry sessionEntry = JournalEntry(
            "entry-2", "session-1", 55f, session: true, target: 40f, wasMuted: true);
        AudioGuardJournalEntry legacy = JournalEntry(
            "legacy", "speaker", 70f, recordedAt: AudioGuardGoldenSupport.JournalFixedNow);
        string legacyJson = JsonSerializer.Serialize(new[] { legacy }, JournalJsonOptions);
        string envelopeJson = JsonSerializer.Serialize(
            new { schemaVersion = 1, entries = new[] { sample } }, JournalJsonOptions);

        var versions = new JsonArray();
        foreach (string json in new[]
                 {
                     "", "   ", "not json", "[1,2]", "42", "{}",
                     "{\"schemaVersion\":1}", "{\"schemaVersion\":0}",
                     "{\"schemaversion\":2}", "{\"SCHEMAVERSION\": 3}",
                     "{\"schemaVersion\":\"1\"}", "{\"schemaVersion\":1.5}",
                     "{\"schemaVersion\":1.0}", "{\"schemaVersion\":null}",
                     "{\"schemaVersion\":1,\"schemaVersion\":2}",
                     "{\"other\":1,\"schemaVersion\":4}",
                     "{\"schemaVersion\":2147483648}", "{bad",
                 })
        {
            versions.Add(new JsonObject
            {
                ["input"] = json,
                ["version"] = SchemaMigrations.ReadVersion(json),
            });
        }

        (string Name, string Json)[] readInputs =
        {
            ("blank", ""),
            ("not-json", "not json"),
            ("number-root", "42"),
            ("empty-legacy-array", "[]"),
            ("legacy-array", legacyJson),
            ("envelope-empty", "{\"schemaVersion\":1,\"entries\":[]}"),
            ("envelope-entry", envelopeJson),
            ("version-zero", envelopeJson.Replace("\"schemaVersion\": 1", "\"schemaVersion\": 0")),
            ("newer", "{\"schemaVersion\":2,\"entries\":[]}"),
            ("newer-without-entries", "{\"schemaVersion\":99}"),
            ("missing-entries", "{\"schemaVersion\":1}"),
            ("entries-not-array", "{\"schemaVersion\":1,\"entries\":{}}"),
            ("uppercase-entries-key", "{\"schemaVersion\":1,\"Entries\":[]}"),
            ("lowercase-entry-fields",
                "{\"schemaversion\":1,\"entries\":[{\"journalid\":\"lower\",\"endpointid\":\"speaker\"," +
                "\"wasmuted\":false,\"previousvolumepercent\":70,\"reason\":\"r\"," +
                "\"recordedat\":\"2026-12-18T12:00:00+00:00\"}]}"),
            ("bad-entry-type", "{\"schemaVersion\":1,\"entries\":[{\"JournalId\":123}]}"),
            ("bad-version-type-with-entries", "{\"schemaVersion\":\"bad\",\"entries\":[]}"),
            ("trailing-garbage", "{\"schemaVersion\":1,\"entries\":[]} x"),
        };

        var reads = new JsonArray();
        foreach ((string name, string json) in readInputs)
        {
            VersionedList.ReadResult<AudioGuardJournalEntry> result =
                VersionedList.Read<AudioGuardJournalEntry>(json, JournalJsonOptions);
            reads.Add(new JsonObject
            {
                ["name"] = name,
                ["json"] = json,
                ["ok"] = result.Ok,
                ["version"] = result.Version,
                ["problem"] = result.Problem,
                ["entries"] = AudioGuardGoldenSupport.EntrySnapshots(result.Entries),
            });
        }

        var writes = new JsonArray
        {
            new JsonObject
            {
                ["name"] = "empty",
                ["entries"] = new JsonArray(),
                ["json"] = VersionedList.Write(Array.Empty<AudioGuardJournalEntry>(), JournalJsonOptions),
            },
            new JsonObject
            {
                ["name"] = "endpoint",
                ["entries"] = new JsonArray { AudioGuardGoldenSupport.EntrySnapshot(sample) },
                ["json"] = VersionedList.Write(new[] { sample }, JournalJsonOptions),
            },
            new JsonObject
            {
                ["name"] = "session-cap",
                ["entries"] = new JsonArray { AudioGuardGoldenSupport.EntrySnapshot(sessionEntry) },
                ["json"] = VersionedList.Write(new[] { sessionEntry }, JournalJsonOptions),
            },
        };

        AudioGuardGoldenSupport.Emit(
            "versioned-list.json",
            "versioned-list",
            new JsonObject
            {
                ["readVersion"] = versions,
                ["reads"] = reads,
                ["writes"] = writes,
            });
    }

    private static AudioGuardJournalEntry JournalEntry(
        string journalId,
        string endpointId,
        float previousVolume,
        bool session = false,
        float? target = null,
        bool wasMuted = false,
        DateTimeOffset? recordedAt = null) =>
        new(
            journalId,
            endpointId,
            wasMuted,
            previousVolume,
            "Earphones disconnected",
            recordedAt ?? new DateTimeOffset(2026, 12, 18, 12, 0, 0, TimeSpan.Zero),
            session,
            target);

    private static JsonObject Op(string op, params (string Key, object? Value)[] fields)
    {
        var json = new JsonObject { ["op"] = op };
        foreach ((string key, object? value) in fields)
        {
            json[key] = AudioGuardGoldenSupport.ToNode(value);
        }

        return json;
    }

    private static JsonObject DebounceCase(string name, double? delaySeconds, params JsonObject[] steps)
    {
        var schedulers = new FakeDebounceScheduler();
        var debouncer = delaySeconds is null
            ? new AudioConnectionDebouncer(schedulers)
            : new AudioConnectionDebouncer(schedulers, TimeSpan.FromSeconds(delaySeconds.Value));
        var events = new List<string>();
        debouncer.Disconnected += reason => events.Add("Disconnected:" + reason);
        debouncer.Reconnected += reason => events.Add("Reconnected:" + reason);

        var stepsJson = new JsonArray();
        var snapshots = new JsonArray();
        foreach (JsonObject step in steps)
        {
            string op = AudioGuardGoldenSupport.RequiredString(step, "op");
            switch (op)
            {
                case "setInitial":
                    debouncer.SetInitial(step["connected"]!.GetValue<bool>());
                    break;
                case "report":
                    debouncer.Report(step["connected"]!.GetValue<bool>());
                    break;
                case "stop":
                    debouncer.Stop();
                    break;
                case "dispose":
                    debouncer.Dispose();
                    break;
                case "fireAll":
                    schedulers.FireAll();
                    break;
                default:
                    throw new InvalidOperationException($"Unknown debouncer op {op}.");
            }

            stepsJson.Add(step.DeepClone());
            snapshots.Add(new JsonObject
            {
                ["reportedConnected"] = debouncer.ReportedConnected,
                ["activeTimers"] = schedulers.ActiveCount,
                ["events"] = events.Count,
            });
        }

        var scheduled = new JsonArray();
        foreach ((TimeSpan delay, _) in schedulers.Scheduled)
        {
            scheduled.Add(JsonValue.Create(delay.TotalSeconds));
        }

        var resultEvents = new JsonArray();
        foreach (string message in events)
        {
            resultEvents.Add(message);
        }

        var spec = new JsonObject
        {
            ["name"] = name,
            ["delaySeconds"] = delaySeconds is null ? null : JsonValue.Create(delaySeconds.Value),
            ["steps"] = stepsJson,
            ["scheduledDelaysSeconds"] = scheduled,
            ["events"] = resultEvents,
            ["reportedConnected"] = debouncer.ReportedConnected,
            ["activeTimers"] = schedulers.ActiveCount,
            ["snapshots"] = snapshots,
        };
        debouncer.Dispose();
        return spec;
    }
}
