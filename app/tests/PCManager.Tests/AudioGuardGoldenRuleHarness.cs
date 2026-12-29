// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Core.Rules;
using PCManager.Services.Audio;

namespace PCManager.Tests;

internal static class AudioGuardGoldenRuleHarness
{
    internal sealed class Harness : IDisposable
    {
        public Harness(JsonObject setup)
        {
            Temp = new TempJournal();
            Endpoints = new FakeEndpointController();
            foreach (JsonNode? node in (setup["endpoints"] as JsonArray) ?? new JsonArray())
            {
                JsonObject endpoint = node!.AsObject();
                Endpoints.SetEndpoint(Text(endpoint, "id"), Bool(endpoint, "muted"), Float(endpoint, "volumePercent"));
            }

            Sessions = new FakeSessionController();
            foreach (JsonNode? node in (setup["sessions"] as JsonArray) ?? new JsonArray())
            {
                JsonObject session = node!.AsObject();
                Sessions.AddSession(new AudioSession(
                    Text(session, "id"), 42, Text(session, "processName"), "speaker",
                    Bool(session, "muted"), Float(session, "volumePercent"),
                    Bool(session, "activeCapture")));
            }

            Watcher = new FakeDeviceWatcher
            {
                DefaultPlaybackEndpointId = "speaker",
                Connected = setup["connected"]?.GetValue<bool>() ?? true,
            };
            Guardian = new FakeGuardianProbe();
            Clock = new FakeClock(DateTimeOffset.Parse(
                setup["clock"]?.GetValue<string>() ?? "2026-12-18T14:02:00+00:00",
                CultureInfo.InvariantCulture, DateTimeStyles.RoundtripKind));
            Power = new FakePowerWatcher { Snapshot = ReadPower(setup["power"]!.AsObject()) };
            Battery = new FakeEarphoneBatteryReader();
            if (setup["battery"] is JsonObject battery)
            {
                Battery.Reading = ReadBattery(battery);
            }

            JsonObject quietJson = (setup["quietHours"] as JsonObject) ?? new JsonObject
            {
                ["enabled"] = false, ["start"] = 22 * 60, ["end"] = 7 * 60, ["days"] = new JsonArray(),
            };
            AudioQuietHours quiet = new(
                Bool(quietJson, "enabled"),
                new TimeOnly(Int(quietJson, "start") / 60, Int(quietJson, "start") % 60),
                new TimeOnly(Int(quietJson, "end") / 60, Int(quietJson, "end") % 60),
                Days(quietJson["days"]));
            Controller = new AudioGuardController(
                Temp.Path, Endpoints, Sessions, Watcher, Guardian, clock: Clock.Read);
            Facts = new AudioGuardFactSource(
                Watcher, Sessions, Battery, Power, quiet, Clock.Read);
            Engine = new RuleEngine(RuleFileLoader.Parse(Text(setup, "rules")).Rules);
            Media = new FakeMediaKeySender();
            Notifications = new List<string>();
            JsonObject optionsJson = (setup["options"] as JsonObject) ?? new JsonObject();
            Options = new AudioRuleOptions(
                Text(optionsJson, "mode") == "per-app" ? AudioGuardMode.PerApp : AudioGuardMode.WholeSystem,
                Float(optionsJson, "safeVolumeCapPercent") is 0f ? 40f : Float(optionsJson, "safeVolumeCapPercent"),
                Bool(optionsJson, "pauseMediaOnDisconnect"),
                Bool(optionsJson, "rememberVolumePerDevice"),
                Strings(optionsJson["perAppProcessNames"]).ToHashSet(StringComparer.OrdinalIgnoreCase));
            Coordinator = new AudioRuleCoordinator(
                Engine, Controller, Power, Watcher, Endpoints, Facts, Options,
                Media, Notifications.Add, Clock.Read);
        }

        public TempJournal Temp { get; }
        public FakeEndpointController Endpoints { get; }
        public FakeSessionController Sessions { get; }
        public FakeDeviceWatcher Watcher { get; }
        public FakeGuardianProbe Guardian { get; }
        public FakeClock Clock { get; }
        public FakePowerWatcher Power { get; }
        public FakeEarphoneBatteryReader Battery { get; }
        public AudioGuardController Controller { get; }
        public AudioGuardFactSource Facts { get; }
        public RuleEngine Engine { get; }
        public FakeMediaKeySender Media { get; }
        public List<string> Notifications { get; }
        public AudioRuleOptions Options { get; }
        public AudioRuleCoordinator Coordinator { get; }

        public JsonObject Snapshot(JsonArray outcomes, JsonNode? testOutcome)
        {
            static string Volume(float value) => value.ToString("0.###", CultureInfo.InvariantCulture);

            var endpoints = new JsonArray();
            foreach (string id in Endpoints.EndpointIds)
            {
                AudioEndpointState state = Endpoints.Peek(id);
                endpoints.Add($"{id}|{state.IsMuted}|{Volume(state.VolumePercent)}");
            }

            var sessions = new JsonArray();
            foreach (AudioSession session in Sessions.Sessions)
            {
                sessions.Add($"{session.Id}|{session.IsMuted}|{Volume(session.VolumePercent)}");
            }

            var entries = new JsonArray();
            foreach (AudioGuardJournalEntry entry in Controller.ActiveEntries)
            {
                string target = entry.TargetVolumePercent is { } cap ? Volume(cap) : "";
                entries.Add(
                    $"{entry.EndpointId}|{entry.IsSession}|{entry.WasMuted}|" +
                    $"{Volume(entry.PreviousVolumePercent)}|{target}|{entry.Reason}");
            }

            var memory = new JsonObject();
            foreach ((string id, float volume) in Coordinator.VolumeMemory.OrderBy(pair => pair.Key, StringComparer.Ordinal))
            {
                memory[id] = Volume(volume);
            }

            return new JsonObject
            {
                ["state"] = Controller.State.ToString(),
                ["endpoints"] = endpoints,
                ["sessions"] = sessions,
                ["activeEntries"] = entries,
                ["notifications"] = new JsonArray(Notifications.Select(text => (JsonNode)JsonValue.Create(text)!).ToArray()),
                ["mediaCalls"] = Media.Calls,
                ["volumeMemory"] = memory,
                ["outcomes"] = outcomes.DeepClone(),
                ["testOutcome"] = testOutcome?.DeepClone(),
            };
        }

        public void Dispose()
        {
            Coordinator.Dispose();
            Controller.Dispose();
            Temp.Dispose();
        }
    }

    internal static string Text(JsonObject json, string key) => json[key]!.GetValue<string>();
    internal static bool Bool(JsonObject json, string key) => json[key]?.GetValue<bool>() ?? false;
    internal static int Int(JsonObject json, string key) => json[key]?.GetValue<int>() ?? 0;
    internal static float Float(JsonObject json, string key) => json[key]?.GetValue<float>() ?? 0f;

    internal static int? NullableInt(JsonNode? node) =>
        node is JsonValue value && value.TryGetValue<int>(out int number) ? number : null;

    internal static IEnumerable<string> Strings(JsonNode? node) =>
        (node as JsonArray)?.Select(item => item!.GetValue<string>()) ?? Array.Empty<string>();

    internal static IReadOnlySet<DayOfWeek> Days(JsonNode? node) =>
        (node as JsonArray)?.Select(item => (DayOfWeek)(
            item is JsonValue value && value.TryGetValue<int>(out int number)
                ? number
                : int.Parse(item!.GetValue<string>(), CultureInfo.InvariantCulture)))
            .ToHashSet() ?? new HashSet<DayOfWeek>();

    internal static PowerSnapshot ReadPower(JsonObject json) => new(
        NullableInt(json["batteryPercent"]),
        json["charging"] is JsonValue charging ? charging.GetValue<bool>() : null,
        Bool(json, "batterySaverActive"),
        Bool(json, "lidClosed"),
        Bool(json, "sessionLocked"));

    internal static AudioBatteryReading ReadBattery(JsonObject json) => new(
        Bool(json, "available"),
        NullableInt(json["overallPercent"]),
        NullableInt(json["leftPercent"]),
        NullableInt(json["rightPercent"]),
        NullableInt(json["casePercent"]),
        json["charging"] is JsonValue charging ? charging.GetValue<bool>() : null,
        Text(json, "deviceName"),
        json["unavailableReason"]?.GetValue<string>());

    internal static string OutcomeText(RuleOutcome outcome) =>
        $"{outcome.Rule.Id}|{outcome.Status}|{outcome.Reason}";

    internal static JsonArray OutcomeArray(IEnumerable<RuleOutcome> outcomes) =>
        new(outcomes.Select(outcome => (JsonNode)JsonValue.Create(OutcomeText(outcome))!).ToArray());

    internal static JsonObject Step(string op, params (string Key, object? Value)[] fields)
    {
        var json = new JsonObject { ["op"] = op };
        foreach ((string key, object? value) in fields)
        {
            json[key] = value switch
            {
                null => null,
                JsonNode node => node.DeepClone(),
                string text => text,
                int number => number,
                float number => number,
                bool flag => flag,
                _ => JsonValue.Create(value.ToString()),
            };
        }

        return json;
    }

    internal static JsonObject EndpointSpec(string id, float volume, bool muted = false) =>
        new() { ["id"] = id, ["muted"] = muted, ["volumePercent"] = volume };

    internal static JsonObject SessionSpec(string id, string process, float volume, bool capture = false) =>
        new()
        {
            ["id"] = id, ["processName"] = process, ["muted"] = false,
            ["volumePercent"] = volume, ["activeCapture"] = capture,
        };

    internal static JsonObject PowerSpec(bool saver, int? percent = 80, bool? charging = false) => new()
    {
        ["batteryPercent"] = percent, ["charging"] = charging,
        ["batterySaverActive"] = saver, ["lidClosed"] = false, ["sessionLocked"] = false,
    };

    internal static JsonObject OptionsSpec(
        string mode = "whole-system",
        float cap = 40f,
        bool pause = false,
        bool remember = false,
        string[]? apps = null) => new()
    {
        ["mode"] = mode,
        ["safeVolumeCapPercent"] = cap,
        ["pauseMediaOnDisconnect"] = pause,
        ["rememberVolumePerDevice"] = remember,
        ["perAppProcessNames"] = new JsonArray((apps ?? Array.Empty<string>())
            .Select(app => (JsonNode)JsonValue.Create(app)!).ToArray()),
    };

    internal static JsonObject RuleCase(
        string name,
        string rules,
        JsonObject options,
        JsonObject power,
        string[] endpoints,
        JsonObject[]? sessions,
        JsonObject[] steps,
        bool connected = true,
        JsonObject? battery = null,
        JsonObject? quiet = null)
    {
        var endpointArray = new JsonArray();
        foreach (string endpoint in endpoints)
        {
            endpointArray.Add(endpoint == "speaker" ? EndpointSpec("speaker", 70f) : null);
        }

        var setup = new JsonObject
        {
            ["rules"] = rules,
            ["options"] = options.DeepClone(),
            ["power"] = power.DeepClone(),
            ["endpoints"] = endpointArray,
        };
        var sessionArray = new JsonArray((sessions ?? Array.Empty<JsonObject>())
            .Select(session => (JsonNode)session.DeepClone()).ToArray());
        if (sessionArray.Count > 0)
        {
            setup["sessions"] = sessionArray;
        }

        if (!connected)
        {
            setup["connected"] = false;
        }

        if (battery is not null)
        {
            setup["battery"] = battery.DeepClone();
        }

        if (quiet is not null)
        {
            setup["quietHours"] = quiet.DeepClone();
        }

        return new JsonObject
        {
            ["name"] = name,
            ["setup"] = setup,
            ["steps"] = new JsonArray(steps.Select(step => (JsonNode)step.DeepClone()).ToArray()),
        };
    }

    internal static JsonObject RunCase(JsonObject input)
    {
        JsonObject setup = input["setup"]!.AsObject();
        var steps = new JsonArray();
        using var harness = new Harness(setup);
        foreach (JsonNode? node in input["steps"]!.AsArray())
        {
            JsonObject step = node!.AsObject();
            var outcomes = new JsonArray();
            JsonNode? testOutcome = null;
            switch (Text(step, "op"))
            {
                case "enable":
                    harness.Controller.Enable();
                    break;
                case "pause":
                    harness.Controller.Pause();
                    break;
                case "attach":
                    harness.Coordinator.Attach();
                    break;
                case "detach":
                    harness.Coordinator.Detach();
                    break;
                case "evaluateNow":
                    outcomes = OutcomeArray(harness.Coordinator.EvaluateNow());
                    break;
                case "testNow":
                    RuleOutcome? tested = harness.Coordinator.TestNow(Text(step, "ruleId"));
                    testOutcome = tested is null ? null : JsonValue.Create(OutcomeText(tested));
                    break;
                case "powerRaise":
                    harness.Power.Raise(
                        Text(step, "reason"),
                        step["snapshot"] is JsonObject snapshot ? ReadPower(snapshot) : null);
                    break;
                case "disconnect":
                    harness.Watcher.Connected = false;
                    harness.Watcher.RaiseDisconnected(Text(step, "reason"));
                    break;
                case "reconnect":
                    harness.Watcher.Connected = true;
                    harness.Watcher.RaiseReconnected(Text(step, "reason"));
                    break;
                case "setVolume":
                    harness.Endpoints.SetVolume(Text(step, "endpointId"), Float(step, "volumePercent"));
                    break;
                case "restoreAll":
                    harness.Controller.Restore();
                    break;
                default:
                    throw new InvalidOperationException($"Unknown step {Text(step, "op")}.");
            }

            steps.Add(JsonValue.Create(harness.Snapshot(outcomes, testOutcome).ToJsonString())!);
        }

        return new JsonObject { ["name"] = Text(input, "name"), ["steps"] = steps };
    }
}
