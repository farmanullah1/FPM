// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Services.Audio;

namespace PCManager.Tests;

/// <summary>Runs one JSON-specified Audio Guard controller scenario against the C# oracle.</summary>
internal static partial class AudioGuardGoldenScenarioRunner
{
    private const string DefaultSpeaker = "speaker";

    private sealed class Harness : IDisposable
    {
        internal Harness(JsonObject setup)
        {
            Temp = new TempJournal();
            Endpoints = new FakeEndpointController();
            Sessions = new FakeSessionController();
            Watcher = new FakeDeviceWatcher
            {
                DefaultPlaybackEndpointId = SetupDefaultPlayback(setup),
                Connected = setup["watcherConnected"]?.GetValue<bool>() ?? false,
            };
            Guardian = new FakeGuardianProbe
            {
                Running = setup["guardianRunning"]?.GetValue<bool>() ?? false,
            };

            if (setup["endpoints"] is JsonArray endpoints)
            {
                foreach (JsonObject item in endpoints.OfType<JsonObject>())
                {
                    Endpoints.SetEndpoint(
                        Text(item, "id"),
                        Bool(item, "muted"),
                        Float(item, "volumePercent"));
                }
            }

            if (setup["endpointList"] is JsonArray list)
            {
                foreach (JsonObject item in list.OfType<JsonObject>())
                {
                    Watcher.Endpoints.Add(new AudioEndpoint(
                        Text(item, "id"),
                        item["friendlyName"]?.GetValue<string>() ?? string.Empty,
                        Bool(item, "isPlayback"),
                        Bool(item, "isBluetooth"),
                        Bool(item, "isDefaultPlayback"),
                        Bool(item, "isDefaultCapture")));
                }
            }

            if (setup["sessions"] is JsonArray sessions)
            {
                foreach (JsonObject item in sessions.OfType<JsonObject>())
                {
                    Sessions.AddSession(SessionFrom(item));
                }
            }

            if (setup["journalInitialText"] is JsonValue initialText)
            {
                Directory.CreateDirectory(Path.GetDirectoryName(Temp.Path)!);
                File.WriteAllText(Temp.Path, initialText.GetValue<string>());
            }
            else if (setup["journalInitialEntries"] is JsonArray entries)
            {
                var seed = new AudioGuardJournal(Temp.Path);
                foreach (JsonObject item in entries.OfType<JsonObject>())
                {
                    seed.TryAdd(AudioGuardGoldenSupport.EntryFromSpec(item));
                }
            }

            if (setup["failures"] is JsonArray failures)
            {
                foreach (JsonObject item in failures.OfType<JsonObject>())
                {
                    ApplyFailure(item);
                }
            }

            Controller = new AudioGuardController(
                Temp.Path,
                Endpoints,
                Sessions,
                Watcher,
                Guardian,
                logger: Logger,
                clock: () => AudioGuardGoldenSupport.FixedNow,
                meetingGuardEnabled: setup["meetingGuardEnabled"]?.GetValue<bool>() ?? false);
            if (setup["restoreOnReconnect"] is JsonValue restore)
            {
                Controller.RestoreOnReconnect = restore.GetValue<bool>();
            }

            if (setup["restoreDelaySeconds"] is JsonValue delay)
            {
                Controller.RestoreDelaySeconds = delay.GetValue<int>();
            }

            if (setup["autoMuteOnDisconnect"] is JsonValue autoMute)
            {
                Controller.AutoMuteOnDisconnect = autoMute.GetValue<bool>();
            }

            Controller.StateChanged += state => States.Add(state);
            Controller.EventRaised += message => Events.Add(message);
            Controller.WarningRaised += message => Warnings.Add(message);
        }

        internal TempJournal Temp { get; }
        internal FakeEndpointController Endpoints { get; }
        internal FakeSessionController Sessions { get; }
        internal FakeDeviceWatcher Watcher { get; }
        internal FakeGuardianProbe Guardian { get; }
        internal TestLogger Logger { get; } = new();
        internal AudioGuardController Controller { get; }
        internal List<AudioGuardState> States { get; } = new();
        internal List<string> Events { get; } = new();
        internal List<string> Warnings { get; } = new();

        public void Dispose()
        {
            Controller.Dispose();
            Temp.Dispose();
        }

        internal void ApplyFailure(JsonObject item)
        {
            string target = Text(item, "target");
            string id = Text(item, "id");
            bool fail = Bool(item, "fail");
            switch (target)
            {
                case "endpointMute":
                    Toggle(Endpoints.FailMute, id, fail);
                    break;
                case "endpointRestore":
                    Toggle(Endpoints.FailRestore, id, fail);
                    break;
                case "endpointSetVolume":
                    Toggle(Endpoints.FailSetVolume, id, fail);
                    break;
                case "sessionMute":
                    Toggle(Sessions.FailMute, id, fail);
                    break;
                case "sessionRestore":
                    Toggle(Sessions.FailRestore, id, fail);
                    break;
                default:
                    throw new InvalidOperationException($"Unknown failure target {target}.");
            }
        }

        private static void Toggle(HashSet<string> set, string id, bool fail)
        {
            if (fail)
            {
                set.Add(id);
            }
            else
            {
                set.Remove(id);
            }
        }
    }

    internal static JsonObject Run(JsonObject spec)
    {
        string name = Text(spec, "name");
        var setup = spec["setup"]?.AsObject() ?? new JsonObject();
        var steps = spec["steps"]?.AsArray() ?? new JsonArray();
        using var harness = new Harness(setup);
        var results = new JsonArray();
        var stepsJson = new JsonArray();
        foreach (JsonObject step in steps.OfType<JsonObject>())
        {
            stepsJson.Add(step.DeepClone());
            results.Add(Execute(harness, step));
        }

        var result = new JsonObject
        {
            ["name"] = name,
            ["setup"] = setup.DeepClone(),
            ["steps"] = stepsJson,
            ["result"] = Snapshot(harness, results),
        };
        return result;
    }

    private static JsonNode? Execute(Harness harness, JsonObject step)
    {
        AudioGuardController controller = harness.Controller;
        string action = Text(step, "action");
        switch (action)
        {
            case "startFromSettings":
                controller.StartFromSettings(Bool(step, "enabled"));
                return null;
            case "enable":
                controller.Enable();
                return null;
            case "disable":
                controller.Disable();
                return null;
            case "recoverPending":
                controller.RecoverPending();
                return null;
            case "pause":
                controller.Pause();
                return null;
            case "resume":
                controller.Resume();
                return null;
            case "dispose":
                controller.Dispose();
                return null;
            case "muteSpeaker":
                return controller.MuteSpeaker(Text(step, "reason"), Text(step, "endpointId"));
            case "muteApp":
                return controller.MuteApp(Text(step, "processName"), Text(step, "reason"));
            case "capSpeaker":
                return controller.CapSpeaker(
                    Text(step, "reason"),
                    Text(step, "endpointId"),
                    Float(step, "capPercent"));
            case "restore":
                controller.Restore(step["journalId"]?.GetValue<string>());
                return null;
            case "raiseDisconnected":
                harness.Watcher.RaiseDisconnected(Text(step, "reason"));
                return null;
            case "raiseReconnected":
                harness.Watcher.RaiseReconnected(Text(step, "reason"));
                return null;
            case "setEndpoint":
                harness.Endpoints.SetEndpoint(
                    Text(step, "id"), Bool(step, "muted"), Float(step, "volumePercent"));
                return null;
            case "removeEndpoint":
                harness.Endpoints.RemoveEndpoint(Text(step, "id"));
                return null;
            case "setDefaultPlayback":
                harness.Watcher.DefaultPlaybackEndpointId = step["endpointId"]?.GetValue<string>();
                return null;
            case "setGuardianRunning":
                harness.Guardian.Running = Bool(step, "value");
                return null;
            case "setMeetingGuard":
                controller.MeetingGuardEnabled = Bool(step, "value");
                return null;
            case "setRestoreOnReconnect":
                controller.RestoreOnReconnect = Bool(step, "value");
                return null;
            case "setRestoreDelaySeconds":
                controller.RestoreDelaySeconds = Int(step, "value");
                return null;
            case "setAutoMuteOnDisconnect":
                controller.AutoMuteOnDisconnect = Bool(step, "value");
                return null;
            case "setSession":
                harness.Sessions.SetSession(
                    Text(step, "id"),
                    Bool(step, "muted"),
                    Float(step, "volumePercent"),
                    step["activeCapture"] is JsonValue capture ? capture.GetValue<bool>() : null);
                return null;
            case "addSession":
                harness.Sessions.AddSession(SessionFrom(step));
                return null;
            case "removeSession":
                harness.Sessions.RemoveSession(Text(step, "id"));
                return null;
            case "setFailure":
                harness.ApplyFailure(step);
                return null;
            default:
                throw new InvalidOperationException($"Unknown controller action {action}.");
        }
    }
}
