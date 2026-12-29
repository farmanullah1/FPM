// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Services.Audio;

namespace PCManager.Tests;

internal static partial class AudioGuardGoldenScenarioRunner
{
    private static JsonObject Snapshot(Harness harness, JsonArray results)
    {
        AudioGuardController controller = harness.Controller;
        var endpoints = new JsonArray();
        foreach (string id in harness.Endpoints.EndpointIds)
        {
            AudioEndpointState state = harness.Endpoints.Peek(id);
            endpoints.Add(new JsonObject
            {
                ["id"] = state.EndpointId,
                ["isMuted"] = state.IsMuted,
                ["volumePercent"] = state.VolumePercent,
            });
        }

        var sessions = new JsonArray();
        foreach (AudioSession session in harness.Sessions.Sessions)
        {
            sessions.Add(new JsonObject
            {
                ["id"] = session.Id,
                ["processName"] = session.ProcessName,
                ["isMuted"] = session.IsMuted,
                ["volumePercent"] = session.VolumePercent,
                ["hasActiveCapture"] = session.HasActiveCapture,
            });
        }

        var journal = new AudioGuardJournal(harness.Temp.Path);
        return new JsonObject
        {
            ["stepResults"] = results,
            ["state"] = controller.State.ToString(),
            ["states"] = StringArray(harness.States.Select(state => state.ToString())),
            ["events"] = StringArray(harness.Events),
            ["warnings"] = StringArray(harness.Warnings),
            ["logs"] = StringArray(harness.Logger.Errors),
            ["activeEntries"] = AudioGuardGoldenSupport.EntrySnapshots(controller.ActiveEntries),
            ["journalEntries"] = AudioGuardGoldenSupport.EntrySnapshots(journal.Entries),
            ["isJournalBlocked"] = controller.IsJournalBlocked,
            ["hasPendingRecovery"] = controller.HasPendingRecovery,
            ["meetingGuardEnabled"] = controller.MeetingGuardEnabled,
            ["restoreOnReconnect"] = controller.RestoreOnReconnect,
            ["restoreDelaySeconds"] = controller.RestoreDelaySeconds,
            ["autoMuteOnDisconnect"] = controller.AutoMuteOnDisconnect,
            ["journalExists"] = File.Exists(harness.Temp.Path),
            ["endpoints"] = endpoints,
            ["sessions"] = sessions,
            ["sessionsStarted"] = harness.Sessions.IsStarted,
            ["calls"] = new JsonObject
            {
                ["endpoint"] = new JsonObject
                {
                    ["getState"] = harness.Endpoints.GetStateCalls.Count,
                    ["mute"] = harness.Endpoints.MuteCalls.Count,
                    ["restore"] = harness.Endpoints.RestoreCalls.Count,
                    ["setVolume"] = harness.Endpoints.SetVolumeCalls.Count,
                    ["total"] = harness.Endpoints.TotalCalls,
                },
                ["session"] = new JsonObject
                {
                    ["start"] = harness.Sessions.StartCalls,
                    ["stop"] = harness.Sessions.StopCalls,
                    ["dispose"] = harness.Sessions.DisposeCalls,
                    ["enumerate"] = harness.Sessions.EnumerateCalls,
                    ["mute"] = harness.Sessions.MuteCalls.Count,
                    ["restore"] = harness.Sessions.RestoreCalls.Count,
                    ["total"] = harness.Sessions.TotalCalls,
                },
                ["watcher"] = new JsonObject
                {
                    ["start"] = harness.Watcher.StartCalls,
                    ["stop"] = harness.Watcher.StopCalls,
                    ["dispose"] = harness.Watcher.DisposeCalls,
                    ["defaultPlayback"] = harness.Watcher.DefaultPlaybackCalls,
                },
                ["guardian"] = harness.Guardian.Calls,
            },
        };
    }

    private static JsonArray StringArray(IEnumerable<string> values)
    {
        var array = new JsonArray();
        foreach (string value in values)
        {
            array.Add(value);
        }

        return array;
    }

    private static AudioSession SessionFrom(JsonObject item) => new(
        Text(item, "id"),
        item["pid"] is JsonValue pid ? unchecked((uint)pid.GetValue<int>()) : 4242u,
        Text(item, "processName"),
        item["endpointId"]?.GetValue<string>() ?? DefaultSpeaker,
        Bool(item, "muted"),
        Float(item, "volumePercent"),
        Bool(item, "hasActiveCapture"));

    private static string? SetupDefaultPlayback(JsonObject setup)
    {
        if (!setup.ContainsKey("defaultPlaybackEndpointId"))
        {
            return DefaultSpeaker;
        }

        return setup["defaultPlaybackEndpointId"]?.GetValue<string>();
    }

    private static string Text(JsonObject json, string key) =>
        AudioGuardGoldenSupport.RequiredString(json, key);

    private static bool Bool(JsonObject json, string key) =>
        json[key]?.GetValue<bool>() ?? false;

    private static int Int(JsonObject json, string key) =>
        json[key]?.GetValue<int>() ?? 0;

    private static float Float(JsonObject json, string key) =>
        json[key]?.GetValue<float>() ?? 0f;
}
