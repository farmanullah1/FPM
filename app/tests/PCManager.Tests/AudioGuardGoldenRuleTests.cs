// SPDX-License-Identifier: GPL-3.0-or-later
using System.Linq;
using System.Text.Json.Nodes;
using Xunit;
using static PCManager.Tests.AudioGuardGoldenRuleHarness;

namespace PCManager.Tests;

/// <summary>Card V10-R4-02: golden vectors for the Audio Guard rule coordinator.</summary>
public sealed class AudioGuardGoldenRuleTests
{
    private const string SourceText = "AudioRuleCoordinator, AudioRuleOptions, AudioGuardFactSource";

    private static void Emit(string fileName, string area, params JsonObject[] cases)
    {
        var inputs = new JsonArray(cases.Select(item => (JsonNode)item.DeepClone()).ToArray());
        var results = new JsonArray();
        foreach (JsonObject input in cases)
        {
            results.Add(RunCase(input));
        }

        AudioGuardGoldenSupport.EmitWithSource(
            fileName, area,
            new JsonObject { ["cases"] = inputs, ["results"] = results },
            SourceText);
    }

    private static JsonObject SpeakerRule(
        string name, string rules, JsonObject options, JsonObject power,
        JsonObject[] steps, JsonObject[]? sessions = null, JsonObject? battery = null,
        JsonObject? quiet = null) =>
        RuleCase(
            name, rules, options, power, new[] { "speaker" }, sessions, steps,
            battery: battery, quiet: quiet);

    [Fact]
    public void Rule_power_vectors_match_committed_golden_files()
    {
        JsonObject lower = PowerSpec(false);
        JsonObject saver = PowerSpec(true);
        Emit(
            "audio-rules-power.json", "audio-rules-power",
            SpeakerRule(
                "battery-saver-mutes-then-restores", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(), saver,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"),
                    Step("powerRaise", ("reason", "battery saver"), ("snapshot", lower)),
                }),
            SpeakerRule(
                "off-does-nothing", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(), saver,
                new[] { Step("attach"), Step("evaluateNow") }),
            SpeakerRule(
                "disabled-rule-test-now-never-acts",
                AudioGuardGoldenRuleData.SpeakerRules.Replace(
                    "\"enabled\": true,", "\"enabled\": false,", System.StringComparison.Ordinal),
                OptionsSpec(), saver,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"),
                    Step("testNow", ("ruleId", "audio.battery-saver")),
                    Step("testNow", ("ruleId", "missing.rule")),
                }),
            SpeakerRule(
                "cap-restore-skips-user-changed-volume", AudioGuardGoldenRuleData.CapRules,
                OptionsSpec(cap: 30f), saver,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"),
                    Step("setVolume", ("endpointId", "speaker"), ("volumePercent", 55f)),
                    Step("restoreAll"),
                }),
            SpeakerRule(
                "cap-restore-returns-original-volume", AudioGuardGoldenRuleData.CapRules,
                OptionsSpec(cap: 30f), saver,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"), Step("restoreAll"),
                }),
            SpeakerRule(
                "quiet-hours-rule-mutes", AudioGuardGoldenRuleData.QuietRules,
                OptionsSpec(), lower,
                new[] { Step("enable"), Step("attach"), Step("evaluateNow") },
                quiet: new JsonObject
                {
                    ["enabled"] = true, ["start"] = 22 * 60, ["end"] = 7 * 60,
                    ["days"] = new JsonArray(1, 2, 3, 4, 5),
                }));
    }

    [Fact]
    public void Rule_action_vectors_match_committed_golden_files()
    {
        JsonObject lower = PowerSpec(false);
        JsonObject saver = PowerSpec(true);
        JsonObject battery = new()
        {
            ["available"] = true, ["overallPercent"] = 12, ["leftPercent"] = null,
            ["rightPercent"] = null, ["casePercent"] = null, ["charging"] = false,
            ["deviceName"] = "Buds", ["unavailableReason"] = null,
        };
        Emit(
            "audio-rules-actions.json", "audio-rules-actions",
            SpeakerRule(
                "per-app-mode-mutes-configured-app", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(mode: "per-app", apps: new[] { "meeting.exe" }), saver,
                new[] { Step("enable"), Step("attach"), Step("evaluateNow") },
                sessions: new[] { SessionSpec("s1", "meeting.exe", 80f) }),
            SpeakerRule(
                "pause-media-on-disconnect-opt-in", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(pause: true), lower,
                new[]
                {
                    Step("enable"), Step("attach"),
                    Step("disconnect", ("reason", "Earphones disconnected")),
                }),
            SpeakerRule(
                "pause-media-on-disconnect-default-off", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(), lower,
                new[]
                {
                    Step("enable"), Step("attach"),
                    Step("disconnect", ("reason", "Earphones disconnected")),
                }),
            SpeakerRule(
                "volume-memory-remembers-and-reapplies", AudioGuardGoldenRuleData.SpeakerRules,
                OptionsSpec(remember: true), lower,
                new[]
                {
                    Step("enable"), Step("pause"), Step("attach"),
                    Step("disconnect", ("reason", "Earphones disconnected")),
                    Step("setVolume", ("endpointId", "speaker"), ("volumePercent", 25f)),
                    Step("reconnect", ("reason", "Earphones reconnected")),
                }),
            SpeakerRule(
                "low-battery-notification-once-in-cooldown",
                AudioGuardGoldenRuleData.LowBatteryRules, OptionsSpec(), lower,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"), Step("evaluateNow"),
                },
                battery: battery),
            SpeakerRule(
                "disconnect-rule-acts-on-transition",
                AudioGuardGoldenRuleData.DisconnectRules, OptionsSpec(), lower,
                new[]
                {
                    Step("enable"), Step("attach"), Step("evaluateNow"),
                    Step("disconnect", ("reason", "Earphones disconnected")),
                    Step("evaluateNow"),
                    Step("reconnect", ("reason", "Earphones reconnected")),
                }));
    }
}
