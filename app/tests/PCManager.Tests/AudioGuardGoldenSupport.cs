// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;

namespace PCManager.Tests;

/// <summary>Shared helpers for the Audio Guard golden vector exporters (card V10-R4-01).</summary>
internal static class AudioGuardGoldenSupport
{
    internal const string FixedTimestamp = "2026-12-18T14:02:00+00:00";

    internal static readonly DateTimeOffset FixedNow =
        new(2026, 12, 18, 14, 2, 0, TimeSpan.Zero);

    internal static readonly DateTimeOffset JournalFixedNow =
        new(2026, 12, 18, 12, 0, 0, TimeSpan.Zero);

    internal static string FormatTimestamp(DateTimeOffset value) =>
        value.ToString("yyyy-MM-dd'T'HH:mm:sszzz", CultureInfo.InvariantCulture);

    internal static string MaskJournalId(string? journalId)
    {
        if (journalId is null || journalId.Length != 32)
        {
            return journalId ?? string.Empty;
        }

        foreach (char character in journalId)
        {
            bool hex = character is >= '0' and <= '9' or >= 'a' and <= 'f' or >= 'A' and <= 'F';
            if (!hex)
            {
                return journalId;
            }
        }

        return "<generated>";
    }

    internal static JsonObject EntrySnapshot(AudioGuardJournalEntry entry) => new()
    {
        ["journalId"] = MaskJournalId(entry.JournalId),
        ["endpointId"] = entry.EndpointId,
        ["wasMuted"] = entry.WasMuted,
        ["previousVolumePercent"] = entry.PreviousVolumePercent,
        ["reason"] = entry.Reason,
        ["recordedAt"] = FormatTimestamp(entry.RecordedAt),
        ["isSession"] = entry.IsSession,
        ["targetVolumePercent"] = entry.TargetVolumePercent,
    };

    internal static JsonArray EntrySnapshots(IEnumerable<AudioGuardJournalEntry> entries)
    {
        var array = new JsonArray();
        foreach (AudioGuardJournalEntry entry in entries)
        {
            array.Add(EntrySnapshot(entry));
        }

        return array;
    }

    internal static AudioGuardJournalEntry EntryFromSpec(JsonObject spec)
    {
        float? target = spec["targetVolumePercent"] is JsonValue targetValue
            ? targetValue.GetValue<float>()
            : null;
        return new AudioGuardJournalEntry(
            RequiredString(spec, "journalId"),
            RequiredString(spec, "endpointId"),
            spec["wasMuted"]?.GetValue<bool>() ?? false,
            spec["previousVolumePercent"]?.GetValue<float>() ?? 0f,
            spec["reason"]?.GetValue<string>() ?? string.Empty,
            spec["recordedAt"] is JsonValue recordedAt
                ? DateTimeOffset.Parse(
                    recordedAt.GetValue<string>(),
                    CultureInfo.InvariantCulture,
                    DateTimeStyles.RoundtripKind)
                : FixedNow,
            spec["isSession"]?.GetValue<bool>() ?? false,
            target);
    }

    internal static JsonObject EntrySpec(
        string journalId,
        string endpointId,
        bool wasMuted,
        float previousVolumePercent,
        string reason,
        string recordedAt,
        bool isSession = false,
        float? targetVolumePercent = null)
    {
        var json = new JsonObject
        {
            ["journalId"] = journalId,
            ["endpointId"] = endpointId,
            ["wasMuted"] = wasMuted,
            ["previousVolumePercent"] = previousVolumePercent,
            ["reason"] = reason,
            ["recordedAt"] = recordedAt,
            ["isSession"] = isSession,
        };
        if (targetVolumePercent is not null)
        {
            json["targetVolumePercent"] = targetVolumePercent.Value;
        }

        return json;
    }

    internal static string RequiredString(JsonObject json, string key)
    {
        JsonNode? node = json[key];
        return node is JsonValue value && value.TryGetValue<string>(out string? text)
            ? text
            : throw new InvalidOperationException($"Missing string '{key}'.");
    }

    internal static void Emit(string fileName, string area, JsonObject expected) =>
        EmitWithSource(
            fileName, area, expected,
            "AudioGuardController, AudioGuardJournal, AudioConnectionDebouncer, " +
            "AudioGuardianProbe, VersionedList, SchemaMigrations");

    internal static void EmitWithSource(
        string fileName, string area, JsonObject expected, string source)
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
            "fpm-audio");
    }

    internal static JsonObject Setup(params (string Key, object? Value)[] fields)
    {
        var setup = new JsonObject();
        foreach ((string key, object? value) in fields)
        {
            setup[key] = ToNode(value);
        }

        return setup;
    }

    internal static JsonObject EndpointValue(string id, bool muted, float volumePercent) => new()
    {
        ["id"] = id,
        ["muted"] = muted,
        ["volumePercent"] = volumePercent,
    };

    internal static JsonObject SessionValue(
        string id,
        string processName,
        bool muted,
        float volumePercent,
        bool capture = false) => new()
    {
        ["id"] = id,
        ["processName"] = processName,
        ["muted"] = muted,
        ["volumePercent"] = volumePercent,
        ["hasActiveCapture"] = capture,
    };

    internal static JsonObject ListEndpointValue(
        string id,
        string friendlyName,
        bool isPlayback = true,
        bool isBluetooth = false,
        bool isDefaultPlayback = false,
        bool isDefaultCapture = false) => new()
    {
        ["id"] = id,
        ["friendlyName"] = friendlyName,
        ["isPlayback"] = isPlayback,
        ["isBluetooth"] = isBluetooth,
        ["isDefaultPlayback"] = isDefaultPlayback,
        ["isDefaultCapture"] = isDefaultCapture,
    };

    internal static JsonObject FailureValue(string target, string id, bool fail = true) => new()
    {
        ["target"] = target,
        ["id"] = id,
        ["fail"] = fail,
    };

    internal static JsonArray Array(params JsonNode?[] items)
    {
        var array = new JsonArray();
        foreach (JsonNode? item in items)
        {
            array.Add(item);
        }

        return array;
    }

    internal static JsonObject BasicSetup(
        float speakerVolume = 70f,
        bool speakerMuted = false,
        bool guardianRunning = false,
        bool includeSpeakerEndpoint = true,
        bool includeSpeakerList = true,
        JsonArray? journalEntries = null,
        string? journalText = null)
    {
        var fields = new List<(string Key, object? Value)>
        {
            ("endpoints", includeSpeakerEndpoint
                ? Array(EndpointValue("speaker", speakerMuted, speakerVolume))
                : Array()),
            ("guardianRunning", guardianRunning),
        };
        if (includeSpeakerList)
        {
            fields.Add(("endpointList", Array(ListEndpointValue(
                "speaker", "Speakers (Test Audio)", true, false, true, false))));
        }

        if (journalEntries is not null)
        {
            fields.Add(("journalInitialEntries", journalEntries));
        }

        if (journalText is not null)
        {
            fields.Add(("journalInitialText", journalText));
        }

        return Setup(fields.ToArray());
    }

    internal static JsonObject JournalEntrySpec(
        string journalId,
        string endpointId,
        float previousVolume,
        string reason,
        bool isSession = false,
        float? target = null,
        bool wasMuted = false) =>
        EntrySpec(
            journalId,
            endpointId,
            wasMuted,
            previousVolume,
            reason,
            FixedTimestamp,
            isSession,
            target);

    internal static JsonObject ControllerCase(string name, JsonObject setup, params JsonObject[] steps) =>
        RunOrWrap(name, setup, steps);

    private static JsonObject RunOrWrap(string name, JsonObject setup, JsonObject[] steps)
    {
        JsonObject spec = Scenario(name, setup, steps);
        return AudioGuardGoldenScenarioRunner.Run(spec);
    }

    internal static void EmitControllerCases(string fileName, string area, params JsonObject[] cases)
    {
        Emit(fileName, area, new JsonObject { ["cases"] = Array(cases) });
    }

    internal static JsonObject Step(string action, params (string Key, object? Value)[] fields)
    {
        var step = new JsonObject { ["action"] = action };
        foreach ((string key, object? value) in fields)
        {
            step[key] = ToNode(value);
        }

        return step;
    }

    internal static JsonObject Scenario(
        string name,
        JsonObject setup,
        params JsonObject[] steps)
    {
        var stepsJson = new JsonArray();
        foreach (JsonObject step in steps)
        {
            stepsJson.Add(step);
        }

        return new JsonObject
        {
            ["name"] = name,
            ["setup"] = setup,
            ["steps"] = stepsJson,
        };
    }

    internal static JsonNode? ToNode(object? value) => value switch
    {
        null => null,
        JsonNode node => node.DeepClone(),
        string text => JsonValue.Create(text),
        bool flag => JsonValue.Create(flag),
        int number => JsonValue.Create(number),
        long number => JsonValue.Create(number),
        float number => JsonValue.Create(number),
        double number => JsonValue.Create(number),
        _ => throw new InvalidOperationException($"Unsupported JSON value {value.GetType().Name}."),
    };
}
